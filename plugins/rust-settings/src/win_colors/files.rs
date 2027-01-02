//! The colours to and from a file, through Windows' dialogs.
use super::model::Colors;
use super::*;
use windows_sys::Win32::UI::Controls::Dialogs::{GetOpenFileNameW, GetSaveFileNameW, OFN_FILEMUSTEXIST, OFN_NOCHANGEDIR, OFN_OVERWRITEPROMPT, OPENFILENAMEW};

/// The path picked, None when cancelled.
fn ask(owner: HWND, save: bool) -> Option<std::path::PathBuf> {
    let mut path = [0u16; 520];
    let filter: Vec<u16> = "WinRust colors (*.colors)\0*.colors\0\0".encode_utf16().collect();
    let extension = wide("colors");
    let mut o: OPENFILENAMEW = unsafe { std::mem::zeroed() };
    o.lStructSize = size_of::<OPENFILENAMEW>() as u32;
    o.hwndOwner = owner;
    o.lpstrFilter = filter.as_ptr();
    o.lpstrFile = path.as_mut_ptr();
    o.nMaxFile = path.len() as u32;
    o.lpstrDefExt = extension.as_ptr();
    o.Flags = OFN_NOCHANGEDIR | if save { OFN_OVERWRITEPROMPT } else { OFN_FILEMUSTEXIST };
    let ok = unsafe { if save { GetSaveFileNameW(&mut o) } else { GetOpenFileNameW(&mut o) } } != 0;
    ok.then(|| std::path::PathBuf::from(String::from_utf16_lossy(&path[..path.iter().position(|&c| c == 0).unwrap_or(0)])))
}

/// None: cancelled.
pub(super) fn save(owner: HWND, colors: &Colors) -> Option<Result<(), String>> {
    let path = ask(owner, true)?;
    Some(std::fs::write(&path, colors.text()).map_err(|e| e.to_string()))
}

pub(super) fn load(owner: HWND) -> Option<Result<Colors, String>> {
    let path = ask(owner, false)?;
    Some(std::fs::read_to_string(&path).map_err(|e| e.to_string()).and_then(|t| Colors::parse(&t).ok_or_else(|| path.display().to_string())))
}
