//! A style of its own for one program (#1426): rust-explorer can be light while the bar stays dark. The program keeps the
//! choice and hands it over here; the others never call this and go on with the shared style.
use super::{ALL, Style, Theme};
use std::{io, path::PathBuf, sync::{Mutex, atomic::{AtomicU8, Ordering::Relaxed}}};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum OwnStyle {
    /// No style of its own: the shared one, with the user's colours.
    Bar,
    Fixed(Style),
}

impl OwnStyle {
    pub fn name(self) -> &'static str {
        match self {
            OwnStyle::Bar => "bar",
            OwnStyle::Fixed(s) => s.name(),
        }
    }
    /// Unknown or empty text (no file, a hand edit) is the shared style.
    pub fn parse(s: &str) -> OwnStyle {
        let s = s.trim();
        ALL.into_iter().find(|v| v.name().eq_ignore_ascii_case(s)).map_or(OwnStyle::Bar, OwnStyle::Fixed)
    }
}

/// %APPDATA%\WinRust\tools-style.txt: the look of Notepad and the other wintools, picked in rust-settings (#2698).
fn tools_file() -> Option<PathBuf> {
    std::env::var_os("APPDATA").filter(|a| !a.is_empty()).map(|a| PathBuf::from(a).join(r"WinRust\tools-style.txt"))
}

/// The saved look of the tools, the shared one until the user picks another.
pub fn tools_style() -> OwnStyle {
    OwnStyle::parse(&tools_file().and_then(|f| std::fs::read_to_string(f).ok()).unwrap_or_default())
}

/// Saves the look of the tools; telling the open ones (`broadcast`) is up to the caller.
pub fn try_set_tools_style(own: OwnStyle) -> io::Result<()> {
    let file = tools_file().ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "APPDATA"))?;
    super::write_atomic_bytes(&file, own.name().as_bytes())
}

static SHOWN: AtomicU8 = AtomicU8::new(u8::MAX); // index into ALL; MAX = the shared style
static COLORS: Mutex<Option<[u32; 7]>> = Mutex::new(None); // of a saved theme this program shows

/// This process's own style, None while it shows the shared one.
pub(super) fn active() -> Option<Style> {
    ALL.get(SHOWN.load(Relaxed) as usize).copied()
}

/// The colours that come with the own style, None when it has the built-in ones.
pub(super) fn colors() -> Option<[u32; 7]> {
    *COLORS.lock().unwrap()
}

fn show(style: Option<Style>, colors: Option<[u32; 7]>) {
    let preview = std::env::var_os("WINRUST_STYLE").is_some(); // the preview override goes first
    let index = style.filter(|_| !preview).and_then(|s| ALL.iter().position(|&v| v == s));
    *COLORS.lock().unwrap() = index.and(colors).filter(|c| c.iter().any(|&v| v != u32::MAX));
    SHOWN.store(index.map_or(u8::MAX, |i| i as u8), Relaxed);
}

/// Gives this process a style of its own; repainting is up to the caller.
pub fn set_own_style(own: OwnStyle) {
    show(match own { OwnStyle::Bar => None, OwnStyle::Fixed(s) => Some(s) }, None);
}

/// The same with one of the user's saved themes: its style and its colours.
pub fn set_own_theme(theme: &Theme) {
    show(Some(theme.style), Some(theme.colors));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_round_trip_and_junk_is_the_shared_style() {
        for own in ALL.into_iter().map(OwnStyle::Fixed).chain([OwnStyle::Bar]) {
            assert_eq!(OwnStyle::parse(own.name()), own);
        }
        assert_eq!(OwnStyle::parse("AMBER"), OwnStyle::Fixed(Style::Amber));
        assert_eq!(OwnStyle::parse("windows"), OwnStyle::Bar);
        assert_eq!(OwnStyle::parse(""), OwnStyle::Bar);
        assert_eq!(OwnStyle::parse("neon"), OwnStyle::Bar);
    }
}
