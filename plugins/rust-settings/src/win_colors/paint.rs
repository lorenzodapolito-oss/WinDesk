//! Draws the preview, through a memory bitmap so a colour change does not flicker.
use super::model::{Colors, Part};
use super::scene::{H, Kind, W, shapes};
use super::*;

unsafe fn fill(dc: HDC, r: RECT, colour: u32) {
    unsafe {
        let brush = CreateSolidBrush(colour);
        FillRect(dc, &r, brush);
        DeleteObject(brush as _);
    }
}

unsafe fn frame(dc: HDC, r: RECT, thick: i32, colour: u32) {
    unsafe {
        fill(dc, RECT { left: r.left - thick, top: r.top - thick, right: r.right + thick, bottom: r.top }, colour);
        fill(dc, RECT { left: r.left - thick, top: r.bottom, right: r.right + thick, bottom: r.bottom + thick }, colour);
        fill(dc, RECT { left: r.left - thick, top: r.top, right: r.left, bottom: r.bottom }, colour);
        fill(dc, RECT { left: r.right, top: r.top, right: r.right + thick, bottom: r.bottom }, colour);
    }
}

/// The preview at `origin`, with the parts of `selected` outlined.
pub(super) unsafe fn preview(target: HDC, origin: (i32, i32), dpi: i32, font: HFONT, colors: &Colors, selected: Part) {
    unsafe {
        let (w, h) = (sc(dpi, W), sc(dpi, H));
        let dc = CreateCompatibleDC(target);
        let bitmap = CreateCompatibleBitmap(target, w, h);
        let old_bitmap = SelectObject(dc, bitmap as _);
        let old_font = SelectObject(dc, font as _);
        SetBkMode(dc, TRANSPARENT as _);
        let rect = |at: [i32; 4]| RECT { left: sc(dpi, at[0]), top: sc(dpi, at[1]), right: sc(dpi, at[0] + at[2]), bottom: sc(dpi, at[1] + at[3]) };
        let all = shapes();
        for s in &all {
            let colour = colors.shown(s.part);
            match s.kind {
                Kind::Fill => fill(dc, rect(s.at), colour),
                Kind::Frame => frame(dc, rect(s.at), sc(dpi, 4), colour),
                Kind::Text(text) => {
                    SetTextColor(dc, colour);
                    let mut r = rect(s.at);
                    DrawTextW(dc, wide(text).as_ptr(), -1, &mut r, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX | DT_NOCLIP);
                }
            }
        }
        for s in all.iter().filter(|s| s.part == selected) {
            let grow = if s.kind == Kind::Frame { sc(dpi, 4) } else { 0 };
            let r = rect(s.at);
            let r = RECT { left: r.left - grow, top: r.top - grow, right: r.right + grow, bottom: r.bottom + grow };
            frame(dc, r, sc(dpi, 2).max(1), rgb(255, 40, 160));
        }
        BitBlt(target, origin.0, origin.1, w, h, dc, 0, 0, SRCCOPY);
        SelectObject(dc, old_font);
        SelectObject(dc, old_bitmap);
        DeleteObject(bitmap as _);
        DeleteDC(dc);
    }
}

/// The owner-drawn button that shows the selected part's colour.
pub(super) unsafe fn swatch(item: &DRAWITEMSTRUCT, colour: u32) {
    unsafe {
        fill(item.hDC, item.rcItem, colour);
        FrameRect(item.hDC, &item.rcItem, GetStockObject(GRAY_BRUSH) as HBRUSH);
        if item.itemState & ODS_FOCUS != 0 {
            let mut r = item.rcItem;
            InflateRect(&mut r, -3, -3);
            DrawFocusRect(item.hDC, &r);
        }
    }
}
