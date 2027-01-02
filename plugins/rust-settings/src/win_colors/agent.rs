//! `rust-settings --colori`: no window; keeps the chosen title bar and border colours on every window, new ones too.
use super::model::{Part, Reach};
use super::*;
use windows_sys::Win32::Foundation::{CloseHandle, ERROR_ALREADY_EXISTS, GetLastError};
use windows_sys::Win32::Graphics::Dwm::DwmSetWindowAttribute;
use windows_sys::Win32::System::Threading::{CreateEventW, CreateMutexW, EVENT_MODIFY_STATE, OpenEventW, OpenMutexW, SetEvent, WaitForSingleObject};
use windows_sys::core::BOOL;

pub(crate) const ARG: &str = "--colori";
const MUTEX: &str = "WinRustColors";
const STOP: &str = "WinRustColorsStop";
const SYNCHRONIZE: u32 = 0x0010_0000;
const DEFAULT: u32 = 0xFFFF_FFFF;

struct Job {
    /// [active, inactive] × [caption, text, border]; None: not chosen
    colours: [[Option<u32>; 3]; 2],
    front: HWND,
    reset: bool,
}

unsafe extern "system" fn paint(h: HWND, data: LPARAM) -> BOOL {
    unsafe {
        let job = &*(data as *const Job);
        if IsWindowVisible(h) == 0 || (GetWindowLongW(h, GWL_STYLE) as u32 & WS_CAPTION) != WS_CAPTION {
            return 1;
        }
        let set = &job.colours[usize::from(h != job.front)];
        // DWMWA_CAPTION_COLOR, DWMWA_TEXT_COLOR, DWMWA_BORDER_COLOR
        for (i, (attribute, colour)) in [35u32, 36, 34].into_iter().zip(set).enumerate() {
            if job.colours[0][i].is_none() && job.colours[1][i].is_none() {
                continue; // never chosen: left to whoever else colours it
            }
            let v = if job.reset { DEFAULT } else { colour.unwrap_or(DEFAULT) };
            DwmSetWindowAttribute(h, attribute, (&raw const v).cast(), 4);
        }
        1
    }
}

pub(crate) fn run() {
    let colors = apply::active();
    if !colors.has(Reach::Title) {
        return;
    }
    let c = |p| colors.get(p);
    let mut job = Job {
        colours: [
            [c(Part::TitleActive), c(Part::TitleTextActive), c(Part::BorderActive)],
            [c(Part::TitleInactive), c(Part::TitleTextInactive), c(Part::BorderInactive)],
        ],
        front: null_mut(),
        reset: false,
    };
    unsafe {
        let mutex = CreateMutexW(null(), 0, wide(MUTEX).as_ptr());
        if mutex.is_null() || GetLastError() == ERROR_ALREADY_EXISTS {
            return; // one copy per session
        }
        let stop = CreateEventW(null(), 1, 0, wide(STOP).as_ptr());
        if stop.is_null() {
            return;
        }
        loop {
            job.front = GetForegroundWindow();
            job.reset = WaitForSingleObject(stop, 250) == 0;
            EnumWindows(Some(paint), &raw const job as LPARAM);
            if job.reset {
                break;
            }
        }
        CloseHandle(stop);
        CloseHandle(mutex);
    }
}

/// Asks the running copy to give the windows their colours back and end, and waits for it.
pub(super) fn stop() {
    unsafe {
        let event = OpenEventW(EVENT_MODIFY_STATE, 0, wide(STOP).as_ptr());
        if event.is_null() {
            return;
        }
        SetEvent(event);
        CloseHandle(event);
        for _ in 0..40 {
            let m = OpenMutexW(SYNCHRONIZE, 0, wide(MUTEX).as_ptr());
            if m.is_null() {
                break;
            }
            CloseHandle(m);
            std::thread::sleep(std::time::Duration::from_millis(50));
        }
    }
}
