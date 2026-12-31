//! The colour buttons and the preview of the theme editor.
use super::*;
use winrust_common::style::is_light_colour;

pub(super) fn color_names() -> [&'static str; 7] {
    [
        t!("Фон", "Background", it: "Sfondo", tw: "背景"),
        t!("Линии", "Lines", it: "Linee", tw: "線條"),
        t!("Наведение", "Hover", it: "Al passaggio", tw: "滑鼠停留時"),
        t!("Выбранное", "Selected", it: "Selezionato", tw: "選取"),
        t!("Акцент", "Accent", it: "Principale", tw: "強調色"),
        t!("Текст", "Text", it: "Testo", tw: "文字"),
        t!("Подписи", "Captions", it: "Testo secondario", tw: "次要文字"),
    ]
}

unsafe fn fill(dc: HDC, r: RECT, c: u32) {
    unsafe {
        let brush = CreateSolidBrush(c);
        FillRect(dc, &r, brush);
        DeleteObject(brush as _);
    }
}

unsafe fn text(dc: HDC, s: &str, mut r: RECT, c: u32, format: u32) {
    unsafe {
        SetBkMode(dc, TRANSPARENT as i32);
        SetTextColor(dc, c);
        DrawTextW(dc, wide(s).as_ptr(), -1, &mut r, format | DT_SINGLELINE | DT_VCENTER | DT_END_ELLIPSIS | DT_NOPREFIX);
    }
}

/// A button filled with its colour, its own label on it; focus shows as an inner ring.
pub(super) unsafe fn swatch(item: &DRAWITEMSTRUCT, color: u32, font: HFONT) {
    let (dc, r) = (item.hDC, item.rcItem);
    let ink = if is_light_colour(color) { rgb(0, 0, 0) } else { rgb(255, 255, 255) };
    let mut label = [0u16; 48];
    unsafe {
        let n = GetWindowTextW(item.hwndItem, label.as_mut_ptr(), label.len() as i32);
        fill(dc, r, rgb(128, 128, 128));
        fill(dc, RECT { left: r.left + 1, top: r.top + 1, right: r.right - 1, bottom: r.bottom - 1 }, color);
        let old = SelectObject(dc, font as _);
        text(dc, &String::from_utf16_lossy(&label[..n.max(0) as usize]), r, ink, DT_CENTER);
        SelectObject(dc, old);
        if GetFocus() == item.hwndItem {
            let inner = RECT { left: r.left + 4, top: r.top + 4, right: r.right - 4, bottom: r.bottom - 4 };
            DrawFocusRect(dc, &inner);
        }
    }
}

/// A small file manager and bar in the draft's colours.
pub(super) unsafe fn preview(dc: HDC, r: RECT, c: &[u32; 7], dpi: i32, font: HFONT) {
    let [bg, line, hover, active, accent, ink, dim] = *c;
    let p = |v: i32| sc(dpi, v);
    let at = |x: i32, y: i32, w: i32, h: i32| RECT { left: r.left + p(x), top: r.top + p(y), right: r.left + p(x + w), bottom: r.top + p(y + h) };
    unsafe {
        let old = SelectObject(dc, font as _);
        fill(dc, r, bg);
        fill(dc, at(130, 0, 1, 148), line);
        fill(dc, at(8, 10, 114, 26), active);
        text(dc, t!("Этот компьютер", "This PC", it: "Questo PC", tw: "本機"), at(16, 10, 106, 26), ink, DT_LEFT);
        text(dc, t!("Загрузки", "Downloads", it: "Download", tw: "下載"), at(16, 40, 106, 26), ink, DT_LEFT);
        fill(dc, at(138, 10, 342, 28), hover);
        text(dc, t!("Документы", "Documents", it: "Documenti", tw: "文件"), at(148, 10, 200, 28), ink, DT_LEFT);
        text(dc, "12 KB", at(380, 10, 90, 28), dim, DT_RIGHT);
        text(dc, t!("Фото.png", "Photo.png", it: "Foto.png", tw: "照片.png"), at(148, 44, 200, 28), ink, DT_LEFT);
        text(dc, "2,4 MB", at(380, 44, 90, 28), dim, DT_RIGHT);
        fill(dc, at(138, 40, 342, 1), line);
        fill(dc, at(364, 100, 106, 30), accent);
        text(dc, t!("Открыть", "Open", it: "Apri", tw: "開啟"), at(364, 100, 106, 30), if is_light_colour(accent) { rgb(0, 0, 0) } else { rgb(255, 255, 255) }, DT_CENTER);
        fill(dc, at(0, 148, 488, 1), line);
        fill(dc, at(0, 149, 488, 35), active);
        for k in 0..5 {
            fill(dc, at(180 + k * 30, 156, 20, 20), if k == 0 { accent } else { hover });
        }
        fill(dc, at(183, 179, 14, 3), accent);
        text(dc, "07:30", at(400, 149, 76, 35), ink, DT_RIGHT);
        SelectObject(dc, old);
    }
}
