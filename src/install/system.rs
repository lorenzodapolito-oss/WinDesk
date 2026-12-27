//! Part of what WinRust changes (Image File Execution Options, service start types, Windows' own scheduled tasks) refuses
//! even an elevated administrator: "Access denied". Uninstall then runs once more as SYSTEM, through a one-off scheduled task
//! that starts this same exe with `--system-job`. Nothing stays behind: the task and the result file are removed.
use super::*;
use crate::task::{Task, When};
use std::time::{Duration, Instant};

const JOB_TASK: &str = "WinRust-undo";
const JOB_TIMEOUT: Duration = Duration::from_secs(240);

/// Is this the SYSTEM account? Its user name is the computer name plus `$`.
pub(crate) fn system_account(user: &str) -> bool {
    user.ends_with('$')
}

pub(crate) fn is_system() -> bool {
    std::env::var("USERNAME").is_ok_and(|u| system_account(&u))
}

/// What `--system-job` may run: only the two removals.
#[derive(Debug, PartialEq)]
pub(crate) enum Job {
    Rollback,
    Uninstall(String),
}

pub(crate) fn parse_job(words: &[&str]) -> Option<Job> {
    match words {
        ["rollback"] => Some(Job::Rollback),
        ["uninstall", name] if !name.is_empty() && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '-') => Some(Job::Uninstall((*name).to_string())),
        _ => None,
    }
}

/// The result file: first line `OK` or `ERR`, then the message.
fn encode(r: &Result<String, String>) -> String {
    match r {
        Ok(m) => format!("OK\n{m}"),
        Err(e) => format!("ERR\n{e}"),
    }
}

fn decode(s: &str) -> Result<String, String> {
    match s.split_once('\n') {
        Some(("OK", m)) => Ok(m.trim_end().to_string()),
        Some(("ERR", e)) => Err(e.trim_end().to_string()),
        _ => Err(s.trim().to_string()),
    }
}

/// Runs `job` as SYSTEM and waits for what it reports.
pub(crate) fn as_system(job: &[&str]) -> Result<String, String> {
    if parse_job(job).is_none() {
        return Err(format!("job not allowed: {}", job.join(" ")));
    }
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let dir = program_data().join("plugin-launcher");
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let result = dir.join(format!("undo-{}.txt", std::process::id()));
    let _ = fs::remove_file(&result);
    let args = format!("--system-job \"{}\" {}", result.display(), job.join(" "));
    let task = Task { name: JOB_TASK, exe: &exe, args: &args, user: None, highest: true, when: When::OnDemand };
    let _ = crate::task::delete(JOB_TASK);
    task.register()?;
    let started = crate::task::run(JOB_TASK);
    let out = match started {
        Err(e) => Err(e),
        Ok(()) => {
            let t0 = Instant::now();
            loop {
                if let Ok(s) = fs::read_to_string(&result) {
                    break decode(&s);
                }
                if t0.elapsed() > JOB_TIMEOUT {
                    break Err(t!("SYSTEM не ответил вовремя", "SYSTEM did not answer in time", it: "SYSTEM non ha risposto in tempo", tw: "SYSTEM 未在時間內回應").to_string());
                }
                std::thread::sleep(Duration::from_millis(400));
            }
        }
    };
    let _ = crate::task::stop(JOB_TASK);
    let _ = crate::task::delete(JOB_TASK);
    let _ = fs::remove_file(&result);
    out
}

/// `--system-job <result file> <job>`: runs the removal in this process (which is SYSTEM) and writes the result file.
pub(crate) fn system_job(file: &str, words: &[&str], plugin_index: impl Fn(&str) -> Option<usize>) -> i32 {
    let r = match parse_job(words) {
        Some(Job::Rollback) => rollback_direct(),
        Some(Job::Uninstall(name)) => match plugin_index(&name) {
            Some(i) => uninstall_plugin_direct(i),
            None => Err(format!("unknown plugin: {name}")),
        },
        None => Err("job not allowed".to_string()),
    };
    // written whole under another name, then renamed: the waiting side never reads half of it
    let tmp = format!("{file}.tmp");
    let ok = fs::write(&tmp, encode(&r)).and_then(|_| fs::rename(&tmp, file)).is_ok();
    i32::from(r.is_err() || !ok)
}

/// Tries `direct`; if that fails and this is not SYSTEM, once more as SYSTEM.
pub(crate) fn with_system_retry(job: &[&str], direct: impl FnOnce() -> Result<String, String>) -> Result<String, String> {
    match direct() {
        Err(first) if !is_system() => {
            log(&format!("{}: {first}", t!("повтор от имени SYSTEM", "retrying as SYSTEM", it: "nuovo tentativo come SYSTEM", tw: "以 SYSTEM 身分重試")));
            as_system(job).map_err(|second| format!("{first} | SYSTEM: {second}"))
        }
        other => other,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn system_is_the_computer_account() {
        assert!(system_account("RYZENSERVER$"));
        assert!(!system_account("Admin"));
        assert!(!system_account(""));
    }

    #[test]
    fn only_the_two_removals_are_jobs() {
        assert_eq!(parse_job(&["rollback"]), Some(Job::Rollback));
        assert_eq!(parse_job(&["uninstall", "rust-explorer"]), Some(Job::Uninstall("rust-explorer".into())));
        assert_eq!(parse_job(&["uninstall", "a b"]), None);
        assert_eq!(parse_job(&["uninstall", ""]), None);
        assert_eq!(parse_job(&["uninstall"]), None);
        assert_eq!(parse_job(&["install", "topbar"]), None);
        assert_eq!(parse_job(&["rollback", "x"]), None);
    }

    #[test]
    fn the_result_file_round_trips() {
        assert_eq!(decode(&encode(&Ok("fatto".into()))), Ok("fatto".into()));
        assert_eq!(decode(&encode(&Err("no\nsì".into()))), Err("no\nsì".into()));
        assert_eq!(decode("garbage"), Err("garbage".into()));
    }
}
