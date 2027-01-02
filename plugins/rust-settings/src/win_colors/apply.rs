//! Writes the colours into Windows and puts back what was there before. Only HKCU values and SetSysColors.
use super::model::{Colors, Part, Reach, accent_palette};
use super::*;
use std::path::PathBuf;
use windows_sys::Win32::System::Registry::*;

const DWM: &str = r"Software\Microsoft\Windows\DWM";
const ACCENT: &str = r"Software\Microsoft\Windows\CurrentVersion\Explorer\Accent";
pub(super) const PERSONALIZE: &str = r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize";
const CLASSIC: &str = r"Control Panel\Colors";
const RUN: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
const RUN_NAME: &str = "WinRustColors";

/// A classic part: its GetSysColor index and its value name under Control Panel\Colors.
fn classic(p: Part) -> Option<(i32, &'static str)> {
    use Part::*;
    Some(match p {
        Scrollbar => (0, "Scrollbar"),
        Desktop => (1, "Background"),
        Menu => (4, "Menu"),
        Window => (5, "Window"),
        MenuText => (7, "MenuText"),
        WindowText => (8, "WindowText"),
        Highlight => (13, "Hilight"),
        HighlightText => (14, "HilightText"),
        Button => (15, "ButtonFace"),
        GrayText => (17, "GrayText"),
        ButtonText => (18, "ButtonText"),
        TooltipText => (23, "InfoText"),
        Tooltip => (24, "InfoWindow"),
        Link => (26, "HotTrackingColor"),
        MenuBar => (30, "MenuBar"),
        _ => return None,
    })
}

/// A file in %APPDATA%\WinRust\colors.
pub(super) fn file(name: &str) -> PathBuf {
    PathBuf::from(std::env::var_os("APPDATA").unwrap_or_default()).join(r"WinRust\colors").join(name)
}

fn write(name: &str, text: &str) -> Result<(), String> {
    let f = file(name);
    let dir = f.parent().map(std::fs::create_dir_all).unwrap_or(Ok(()));
    dir.and_then(|()| std::fs::write(&f, text)).map_err(|e| format!("{}: {e}", f.display()))
}

/// The colours last applied.
pub(crate) fn active() -> Colors {
    std::fs::read_to_string(file("active.txt")).ok().and_then(|t| Colors::parse(&t)).unwrap_or_default()
}

fn reg_read(key: &str, name: &str) -> Option<(u32, Vec<u8>)> {
    let (k, n) = (wide(key), wide(name));
    let (mut kind, mut len) = (0u32, 0u32);
    let flags = RRF_RT_ANY | RRF_NOEXPAND;
    unsafe {
        if RegGetValueW(HKEY_CURRENT_USER, k.as_ptr(), n.as_ptr(), flags, &mut kind, null_mut(), &mut len) != 0 {
            return None;
        }
        let mut data = vec![0u8; len as usize];
        if RegGetValueW(HKEY_CURRENT_USER, k.as_ptr(), n.as_ptr(), flags, &mut kind, data.as_mut_ptr().cast(), &mut len) != 0 {
            return None;
        }
        data.truncate(len as usize);
        Some((kind, data))
    }
}

fn reg_write(key: &str, name: &str, kind: u32, data: &[u8]) -> Result<(), String> {
    let (k, n) = (wide(key), wide(name));
    let e = unsafe { RegSetKeyValueW(HKEY_CURRENT_USER, k.as_ptr(), n.as_ptr(), kind, data.as_ptr().cast(), data.len() as u32) };
    if e == 0 { Ok(()) } else { Err(format!("{key}\\{name}: {e}")) }
}

fn reg_delete(key: &str, name: &str) {
    unsafe { RegDeleteKeyValueW(HKEY_CURRENT_USER, wide(key).as_ptr(), wide(name).as_ptr()) };
}

fn utf16_bytes(s: &str) -> Vec<u8> {
    wide(s).iter().flat_map(|u| u.to_le_bytes()).collect()
}

/// What was there before the first change: registry values (None: there was none) and system colours.
#[derive(Default, PartialEq, Debug)]
pub(super) struct Before {
    pub(super) registry: Vec<(String, String, Option<(u32, Vec<u8>)>)>,
    pub(super) system: Vec<(i32, u32)>,
}

impl Before {
    pub(super) fn text(&self) -> String {
        let mut s = String::new();
        for (key, name, old) in &self.registry {
            let old = match old {
                Some((kind, data)) => format!("{kind}\t{}", data.iter().map(|b| format!("{b:02x}")).collect::<String>()),
                None => "-".into(),
            };
            s += &format!("R\t{key}\t{name}\t{old}\n");
        }
        for (index, colour) in &self.system {
            s += &format!("S\t{index}\t{colour}\n");
        }
        s
    }

    /// An error for any line it cannot read: restoring from half a file would lose the other half.
    pub(super) fn parse(text: &str) -> Option<Before> {
        let mut out = Before::default();
        for line in text.lines().filter(|l| !l.is_empty()) {
            match line.split('\t').collect::<Vec<_>>()[..] {
                ["R", key, name, "-"] => out.registry.push((key.into(), name.into(), None)),
                ["R", key, name, kind, hex] => {
                    let data = (0..hex.len()).step_by(2).map(|i| u8::from_str_radix(hex.get(i..i + 2)?, 16).ok()).collect::<Option<Vec<u8>>>()?;
                    out.registry.push((key.into(), name.into(), Some((kind.parse().ok()?, data))));
                }
                ["S", index, colour] => out.system.push((index.parse().ok()?, colour.parse().ok()?)),
                _ => return None,
            }
        }
        Some(out)
    }
}

fn before() -> Result<Before, String> {
    let f = file("before.txt");
    match std::fs::read_to_string(&f) {
        Ok(s) => Before::parse(&s).ok_or_else(|| f.display().to_string()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Before::default()),
        Err(e) => Err(format!("{}: {e}", f.display())),
    }
}

/// A registry write, after keeping what was there.
fn keep_and_set(b: &mut Before, key: &str, name: &str, kind: u32, data: &[u8]) -> Result<(), String> {
    if !b.registry.iter().any(|(k, n, _)| k == key && n == name) {
        b.registry.push((key.into(), name.into(), reg_read(key, name)));
        write("before.txt", &b.text())?;
    }
    reg_write(key, name, kind, data)
}

fn dword(b: &mut Before, key: &str, name: &str, v: u32) -> Result<(), String> {
    keep_and_set(b, key, name, REG_DWORD, &v.to_le_bytes())
}

fn broadcast() {
    let what = wide("ImmersiveColorSet");
    unsafe { SendMessageTimeoutW(HWND_BROADCAST, WM_SETTINGCHANGE, 0, what.as_ptr() as LPARAM, SMTO_ABORTIFHUNG, 200, null_mut()) };
}

fn set_system(colours: &[(i32, u32)]) -> Result<(), String> {
    if colours.is_empty() {
        return Ok(());
    }
    let (index, value): (Vec<i32>, Vec<u32>) = colours.iter().copied().unzip();
    let ok = unsafe { SetSysColors(index.len() as i32, index.as_ptr(), value.as_ptr()) };
    if ok == 0 { Err("SetSysColors".into()) } else { Ok(()) }
}

pub(super) fn apply(c: &Colors) -> Result<(), String> {
    let mut b = before()?;
    let mut system = Vec::new();
    for &p in Part::ALL {
        let (Some(colour), Some((index, name))) = (c.get(p), classic(p)) else { continue };
        if !b.system.iter().any(|(i, _)| *i == index) {
            b.system.push((index, unsafe { GetSysColor(index) }));
        }
        let text = format!("{} {} {}", colour & 0xFF, (colour >> 8) & 0xFF, (colour >> 16) & 0xFF);
        keep_and_set(&mut b, CLASSIC, name, REG_SZ, &utf16_bytes(&text))?;
        system.push((index, colour));
    }
    write("before.txt", &b.text())?;
    set_system(&system)?;

    if c.has(Reach::Shell) {
        let accent = c.shown(Part::Accent);
        let abgr = 0xFF00_0000 | accent;
        dword(&mut b, DWM, "AccentColor", abgr)?;
        keep_and_set(&mut b, ACCENT, "AccentPalette", REG_BINARY, &accent_palette(accent, c.get(Part::Taskbar)))?;
        dword(&mut b, ACCENT, "AccentColorMenu", abgr)?;
        dword(&mut b, ACCENT, "StartColorMenu", 0xFF00_0000 | c.get(Part::Taskbar).unwrap_or(accent))?;
        if c.get(Part::Taskbar).is_some() {
            dword(&mut b, PERSONALIZE, "ColorPrevalence", 1)?;
        }
    }

    write("active.txt", &c.text())?;
    agent::stop();
    if c.has(Reach::Title) {
        let exe = std::env::current_exe().map_err(|e| e.to_string())?;
        reg_write(RUN, RUN_NAME, REG_SZ, &utf16_bytes(&format!("\"{}\" {}", exe.display(), agent::ARG)))?;
        std::process::Command::new(exe).arg(agent::ARG).spawn().map_err(|e| e.to_string())?;
    } else {
        reg_delete(RUN, RUN_NAME);
    }
    broadcast();
    Ok(())
}

pub(super) fn restore() -> Result<(), String> {
    agent::stop();
    reg_delete(RUN, RUN_NAME);
    let b = before()?;
    for (key, name, old) in &b.registry {
        match old {
            Some((kind, data)) => reg_write(key, name, *kind, data)?,
            None => reg_delete(key, name),
        }
    }
    set_system(&b.system)?;
    for f in ["before.txt", "active.txt"] {
        let _ = std::fs::remove_file(file(f));
    }
    broadcast();
    Ok(())
}

/// A Personalize switch: on unless Windows says 0.
pub(super) fn switch(name: &str) -> bool {
    reg_read(PERSONALIZE, name).is_none_or(|(_, d)| d.first() != Some(&0))
}

pub(super) fn set_switch(name: &str, on: bool) -> Result<(), String> {
    dword(&mut before()?, PERSONALIZE, name, u32::from(on))?;
    broadcast();
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_backup_round_trips_and_a_broken_one_is_refused() {
        let b = Before { registry: vec![(CLASSIC.into(), "Window".into(), Some((1, vec![0, 255]))), (DWM.into(), "AccentColor".into(), None)], system: vec![(5, 0x00FF_FFFF)] };
        assert_eq!(Before::parse(&b.text()), Some(b));
        assert_eq!(Before::parse("R\tonly\n"), None);
    }
}
