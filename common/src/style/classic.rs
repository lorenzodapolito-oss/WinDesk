//! What Windows 7 adds on top of a flat fill: Aero glass.
use super::{Style, style};
use windows_sys::Win32::Foundation::RECT;
use windows_sys::Win32::Graphics::{Gdi::*, GdiPlus::*};

/// Call right after filling `r` with colour `c`; `rad` > 0 means a button, card or field rather than a plain area.
/// Does nothing in the other styles. Win7's gloss needs GDI+ started by the program.
///
/// # Safety
/// `dc` must be a valid device context for the whole call.
pub unsafe fn finish(dc: HDC, r: RECT, c: u32, rad: i32) {
    let s = style();
    if s != Style::Win7 {
        return;
    }
    let _ = c;
    let RECT { left: l, top: t, right, bottom: b } = r;
    let (w, h) = (right - l, b - t);
    unsafe {
        let px = (GetDeviceCaps(dc, LOGPIXELSX as _) / 96).max(1);
        if rad > 0 && rad < w.min(h) && w >= 12 * px && h >= 12 * px && h <= 56 * px {
            // glass: a lighter upper half and a thin bright rim; large panels stay plain
            let mut g: *mut GpGraphics = std::ptr::null_mut();
            if GdipCreateFromHDC(dc, &mut g) != 0 || g.is_null() {
                return;
            }
            let white = |a: u32| a << 24 | 0x00FF_FFFF;
            let e = (rad / 2).clamp(px, w / 3);
            let mut br: *mut GpSolidFill = std::ptr::null_mut();
            GdipCreateSolidFill(white(36), &mut br);
            GdipFillRectangleI(g, br as *mut GpBrush, l + px, t + px, w - 2 * px, h / 2 - px);
            GdipSetSolidFillColor(br, white(70));
            for (x, y, cw, ch) in [(l + e, t, w - 2 * e, px), (l + e, b - px, w - 2 * e, px), (l, t + e, px, h - 2 * e), (right - px, t + e, px, h - 2 * e)] {
                GdipFillRectangleI(g, br as *mut GpBrush, x, y, cw, ch);
            }
            GdipDeleteBrush(br as *mut GpBrush);
            GdipDeleteGraphics(g);
        }
    }
}
