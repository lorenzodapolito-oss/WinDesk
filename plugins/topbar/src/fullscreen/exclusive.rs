//! Whether a game owns a screen exclusively, and Windows `SHQueryUserNotificationState` classification.

/// d3dkmthk.h `D3DKMTCheckExclusiveOwnership`: TRUE while any device owns a video present source exclusively. No arguments;
/// any process may ask. Looked up when first needed, not linked: the GNU (mingw) import library binds it to a gdi32.dll that
/// newer Windows builds do not export it from, and a missing import stops the exe before main ("entry point not found").
#[allow(non_snake_case)]
fn D3DKMTCheckExclusiveOwnership() -> u8 {
    use windows_sys::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryExW, LOAD_LIBRARY_SEARCH_SYSTEM32};
    type Check = unsafe extern "system" fn() -> u8;
    static CHECK: std::sync::OnceLock<Option<Check>> = std::sync::OnceLock::new();
    let f = CHECK.get_or_init(|| unsafe {
        for dll in ["gdi32.dll", "gdi32full.dll", "api-ms-win-dx-d3dkmt-l1-1-0.dll", "ext-ms-win-gdi-dxgkrnl-l1-1-0.dll"] {
            let name: Vec<u16> = dll.encode_utf16().chain(Some(0)).collect();
            let lib = LoadLibraryExW(name.as_ptr(), std::ptr::null_mut(), LOAD_LIBRARY_SEARCH_SYSTEM32);
            if lib.is_null() {
                continue;
            }
            if let Some(p) = GetProcAddress(lib, c"D3DKMTCheckExclusiveOwnership".as_ptr().cast()) {
                return Some(std::mem::transmute::<unsafe extern "system" fn() -> isize, Check>(p));
            }
        }
        None
    });
    f.map_or(0, |f| unsafe { f() })
}

pub(crate) fn quns_is_fullscreen(state: i32) -> bool {
    matches!(state, 2..=4) // QUNS_BUSY, QUNS_RUNNING_D3D_FULL_SCREEN, QUNS_PRESENTATION_MODE
}

/// Exclusive Direct3D fullscreen or presentation mode only — borderless windowed games report `QUNS_BUSY` (2).
pub(crate) fn quns_is_exclusive_fullscreen(state: i32) -> bool {
    matches!(state, 3 | 4) // QUNS_RUNNING_D3D_FULL_SCREEN, QUNS_PRESENTATION_MODE
}

/// True when Windows reports a fullscreen game, video, or presentation via `SHQueryUserNotificationState`.
pub(crate) unsafe fn quns_fullscreen() -> bool {
    let mut q = 0;
    windows_sys::Win32::UI::Shell::SHQueryUserNotificationState(&mut q) >= 0 && quns_is_fullscreen(q)
}

/// True when Windows reports exclusive Direct3D fullscreen or presentation mode via `SHQueryUserNotificationState`.
pub(crate) unsafe fn quns_exclusive_fullscreen() -> bool {
    let mut q = 0;
    windows_sys::Win32::UI::Shell::SHQueryUserNotificationState(&mut q) >= 0 && quns_is_exclusive_fullscreen(q)
}

/// `quns`: Windows' notification state, if it gave one; `kernel`: the graphics kernel says a screen is owned.
pub(super) fn owns_the_screen(quns: Option<i32>, kernel: bool) -> bool {
    kernel || quns == Some(3) // QUNS_RUNNING_D3D_FULL_SCREEN
}

/// A game owns a screen exclusively: not a borderless window, and not a game under "fullscreen optimizations", which
/// Windows composes like one. A window raised over such a game makes it lose full screen and minimize (#723), so what
/// is only shown, not needed, stays away. Two answers that do not depend on each other, and either is enough: Windows'
/// notification state and the graphics kernel's own.
pub(crate) unsafe fn exclusive_fullscreen() -> bool {
    let mut q = 0;
    let quns = (windows_sys::Win32::UI::Shell::SHQueryUserNotificationState(&mut q) >= 0).then_some(q);
    owns_the_screen(quns, D3DKMTCheckExclusiveOwnership() != 0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_game_owns_the_screen_when_either_answer_says_so() {
        assert!(owns_the_screen(Some(3), false)); // Windows: a Direct3D app in exclusive full screen
        assert!(owns_the_screen(Some(5), true) && owns_the_screen(None, true)); // the graphics kernel
        // a fullscreen window, a presentation, nothing at all: none of them owns it
        for quns in [None, Some(1), Some(2), Some(4), Some(5), Some(6), Some(7)] {
            assert!(!owns_the_screen(quns, false), "{quns:?}");
        }
    }
}
