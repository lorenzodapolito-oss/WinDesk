//! The theme editor: a window of its own, opened from Personalization. Pick a main colour, touch up single colours,
//! name the theme and save it; every WinRust program, the file manager too, can then wear it.
use super::*;
use std::cell::RefCell;
use windows_sys::Win32::UI::Controls::DRAWITEMSTRUCT;
use winrust_common::style::{self as st, Theme};

mod draft;
mod paint;
use draft::{Draft, clean};

const SAVE: i32 = 1; // Enter
const CLOSE: i32 = 2; // Esc (IDCANCEL)
const DELETE: i32 = 3;
const PICK: i32 = 100;
const NAME: i32 = 101;
const ACCENT: i32 = 102;
const LIGHT: i32 = 103;
const SWATCH: i32 = 110; // .. 116, in the order of `Pal`

struct Editor {
    draft: Draft,
    themes: Vec<Theme>,
    dpi: i32,
    font: HFONT,
}

thread_local!(static EDITOR: RefCell<Option<Editor>> = const { RefCell::new(None) });

fn sc(dpi: i32, v: i32) -> i32 {
    v * dpi / 96
}

fn title() -> &'static str {
    t!("Редактор тем", "Theme editor", it: "Editor dei temi", tw: "佈景主題編輯器")
}

/// Opens the editor over `owner` and returns when it is closed.
pub(super) unsafe fn open(owner: HWND) {
    unsafe {
        let dpi = APP.with_borrow(|a| a.dpi);
        let class = wide("WinRustThemeEditor");
        let instance = GetModuleHandleW(null());
        let mut wc: WNDCLASSW = std::mem::zeroed();
        wc.lpfnWndProc = Some(proc);
        wc.hInstance = instance;
        wc.lpszClassName = class.as_ptr();
        wc.hCursor = LoadCursorW(null_mut(), IDC_ARROW);
        wc.hbrBackground = (COLOR_BTNFACE + 1) as usize as HBRUSH;
        RegisterClassW(&wc); // a second time it only fails
        let style = WS_POPUP | WS_CAPTION | WS_SYSMENU;
        let mut r = RECT { left: 0, top: 0, right: sc(dpi, 520), bottom: sc(dpi, 504) };
        AdjustWindowRectEx(&mut r, style, 0, 0);
        let mut at: RECT = std::mem::zeroed();
        GetWindowRect(owner, &mut at);
        let (w, h) = (r.right - r.left, r.bottom - r.top);
        let (x, y) = ((at.left + at.right - w) / 2, (at.top + at.bottom - h) / 2);
        let font = CreateFontW(-sc(dpi, 13), 0, 0, 0, FW_NORMAL as i32, 0, 0, 0, DEFAULT_CHARSET as u32, 0, 0, CLEARTYPE_QUALITY as u32, 0, wide(st::ui_face()).as_ptr());
        let accent = st::pal().accent;
        EDITOR.set(Some(Editor { draft: Draft::new(accent, st::bar_opacity()), themes: st::themes(), dpi, font }));
        let hwnd = CreateWindowExW(0, class.as_ptr(), wide(title()).as_ptr(), style, x.max(0), y.max(0), w, h, owner, null_mut(), instance, null());
        if !hwnd.is_null() {
            controls(hwnd, dpi, font);
            EnableWindow(owner, 0);
            ShowWindow(hwnd, SW_SHOW);
            let mut m: MSG = std::mem::zeroed();
            while IsWindow(hwnd) != 0 {
                if !winrust_common::msg::next(&mut m) {
                    PostQuitMessage(m.wParam as i32); // the program is ending: let the main loop see it
                    DestroyWindow(hwnd);
                    break;
                }
                if IsDialogMessageW(hwnd, &m) == 0 {
                    TranslateMessage(&m);
                    DispatchMessageW(&m);
                }
            }
            EnableWindow(owner, 1);
            SetForegroundWindow(owner);
        }
        DeleteObject(font as _);
        EDITOR.set(None);
    }
}

unsafe fn controls(hwnd: HWND, dpi: i32, font: HFONT) {
    let add = |class: &str, text: &str, style: u32, id: i32, x: i32, y: i32, w: i32, h: i32| unsafe {
        let c = CreateWindowExW(0, wide(class).as_ptr(), wide(text).as_ptr(), WS_CHILD | WS_VISIBLE | style, sc(dpi, x), sc(dpi, y), sc(dpi, w), sc(dpi, h), hwnd, id as usize as HMENU, GetModuleHandleW(null()), null());
        SendMessageW(c, WM_SETFONT, font as usize, 1);
        c
    };
    let button = WS_TABSTOP | BS_PUSHBUTTON as u32;
    let drawn = WS_TABSTOP | BS_OWNERDRAW as u32;
    add("STATIC", t!("Тема", "Theme", it: "Tema", tw: "佈景主題"), 0, -1, 16, 20, 130, 20);
    let list = add("COMBOBOX", "", WS_TABSTOP | WS_VSCROLL | CBS_DROPDOWNLIST as u32, PICK, 150, 16, 354, 260);
    add("STATIC", t!("Название", "Name", it: "Nome", tw: "名稱"), 0, -1, 16, 56, 130, 20);
    add("EDIT", "", WS_TABSTOP | WS_BORDER | ES_AUTOHSCROLL as u32, NAME, 150, 52, 354, 24);
    add("STATIC", t!("Основной цвет", "Main color", it: "Colore principale", tw: "主要色彩"), 0, -1, 16, 94, 130, 20);
    add("BUTTON", t!("Выбрать…", "Choose…", it: "Scegli…", tw: "選擇…"), drawn, ACCENT, 150, 88, 160, 30);
    add("BUTTON", t!("Светлая тема", "Light theme", it: "Tema chiaro", tw: "淺色佈景主題"), WS_TABSTOP | BS_AUTOCHECKBOX as u32, LIGHT, 330, 92, 174, 22);
    add("STATIC", t!("Отдельные цвета (нажмите, чтобы изменить)", "Single colors (click to change)", it: "Singoli colori (clicca per cambiarli)", tw: "個別色彩（按一下即可變更）"), 0, -1, 16, 132, 488, 20);
    for (i, name) in paint::color_names().into_iter().enumerate() {
        let i = i as i32;
        add("BUTTON", name, drawn, SWATCH + i, 16 + (i % 4) * 124, 154 + (i / 4) * 46, 116, 40);
    }
    add("BUTTON", t!("Удалить", "Delete", it: "Elimina", tw: "刪除"), button, DELETE, 16, 456, 110, 32);
    add("BUTTON", t!("Закрыть", "Close", it: "Chiudi", tw: "關閉"), button, CLOSE, 246, 456, 100, 32);
    add("BUTTON", t!("Сохранить и применить", "Save and apply", it: "Salva e applica", tw: "儲存並套用"), WS_TABSTOP | BS_DEFPUSHBUTTON as u32, SAVE, 354, 456, 150, 32);
    unsafe {
        fill_list(list);
        show(hwnd, None);
    }
}

/// "New theme" and the saved ones.
unsafe fn fill_list(list: HWND) {
    let names: Vec<String> = EDITOR.with_borrow(|e| e.iter().flat_map(|e| e.themes.iter().map(|t| t.name.clone())).collect());
    unsafe {
        SendMessageW(list, CB_RESETCONTENT, 0, 0);
        SendMessageW(list, CB_ADDSTRING, 0, wide(t!("— Новая тема —", "— New theme —", it: "— Nuovo tema —", tw: "— 新增佈景主題 —")).as_ptr() as LPARAM);
        for name in names {
            SendMessageW(list, CB_ADDSTRING, 0, wide(&name).as_ptr() as LPARAM);
        }
    }
}

/// Puts the draft into the controls; `name` also fills the name field and the list.
unsafe fn show(hwnd: HWND, name: Option<&str>) {
    let Some((from, light, at, count)) = EDITOR.with_borrow(|e| e.as_ref().map(|e| {
        let at = e.themes.iter().position(|t| Some(&t.name) == e.draft.from.as_ref()).map_or(0, |i| i + 1);
        (e.draft.from.clone(), e.draft.light(), at, e.themes.len())
    })) else { return };
    unsafe {
        let text = from.clone().or_else(|| name.map(String::from)).unwrap_or_else(|| {
            format!("{} {}", t!("Моя тема", "My theme", it: "Il mio tema", tw: "我的佈景主題"), count + 1)
        });
        SetWindowTextW(GetDlgItem(hwnd, NAME), wide(&text).as_ptr());
        SendMessageW(GetDlgItem(hwnd, PICK), CB_SETCURSEL, at, 0);
        SendMessageW(GetDlgItem(hwnd, LIGHT), BM_SETCHECK, light as usize, 0);
        EnableWindow(GetDlgItem(hwnd, DELETE), from.is_some() as i32);
        InvalidateRect(hwnd, null(), 1);
    }
}

unsafe fn name_of(hwnd: HWND) -> String {
    let mut buf = [0u16; 80];
    let n = unsafe { GetWindowTextW(GetDlgItem(hwnd, NAME), buf.as_mut_ptr(), buf.len() as i32) };
    clean(&String::from_utf16_lossy(&buf[..n.max(0) as usize]))
}

unsafe fn ask(hwnd: HWND, text: &str) -> bool {
    unsafe { MessageBoxW(hwnd, wide(text).as_ptr(), wide(title()).as_ptr(), MB_YESNO | MB_ICONQUESTION | MB_DEFBUTTON2) == IDYES }
}

unsafe fn warn_denied(hwnd: HWND) {
    let text = t!("Не удалось сохранить: обновите и перезапустите панель задач WinRust.", "Could not save: update and restart the WinRust taskbar.", it: "Impossibile salvare: aggiorna e riavvia la barra delle applicazioni WinRust.", tw: "無法儲存：請更新並重新啟動 WinRust 工作列。");
    unsafe { MessageBoxW(hwnd, wide(text).as_ptr(), wide(title()).as_ptr(), MB_OK | MB_ICONWARNING) };
}

// no borrow of EDITOR or APP is held across a call that opens a dialog or sends messages
unsafe fn command(hwnd: HWND, id: i32, code: u32) {
    let Some(draft) = EDITOR.with_borrow(|e| e.as_ref().map(|e| e.draft.clone())) else { return };
    let set = |d: Draft| EDITOR.with_borrow_mut(|e| if let Some(e) = e { e.draft = d });
    let mut next = draft.clone();
    unsafe {
        match id {
            CLOSE => {
                DestroyWindow(hwnd);
            }
            PICK if code == CBN_SELCHANGE => {
                let at = SendMessageW(GetDlgItem(hwnd, PICK), CB_GETCURSEL, 0, 0);
                let saved = EDITOR.with_borrow(|e| e.as_ref().and_then(|e| e.themes.get(usize::try_from(at).ok()?.checked_sub(1)?).cloned()));
                set(saved.map_or_else(|| Draft::new(draft.colors[4], st::bar_opacity()), |t| Draft::of(&t)));
                show(hwnd, None);
            }
            ACCENT => {
                if let Some(c) = sys::pick_color(hwnd, draft.colors[4]) {
                    next.recolor(c, draft.light());
                    set(next);
                    InvalidateRect(hwnd, null(), 1);
                }
            }
            LIGHT => {
                let light = SendMessageW(GetDlgItem(hwnd, LIGHT), BM_GETCHECK, 0, 0) == 1;
                next.recolor(draft.colors[4], light);
                set(next);
                InvalidateRect(hwnd, null(), 1);
            }
            _ if (SWATCH..SWATCH + 7).contains(&id) => {
                let i = (id - SWATCH) as usize;
                if let Some(c) = sys::pick_color(hwnd, draft.colors[i]) {
                    next.colors[i] = c;
                    set(next);
                    show(hwnd, Some(&name_of(hwnd))); // the background decides dark or light
                }
            }
            SAVE => {
                let name = name_of(hwnd);
                if name.is_empty() {
                    SetFocus(GetDlgItem(hwnd, NAME));
                    return;
                }
                let taken = draft.from.as_deref() != Some(name.as_str()) && st::themes().iter().any(|t| t.name == name);
                if taken && !ask(hwnd, &tf!("Заменить тему «{}»?", "Replace the theme \"{}\"?", it: "Sostituire il tema \"{}\"?", tw: "要取代佈景主題「{}」嗎？", name)) {
                    return;
                }
                if draft::save(draft.from.as_deref(), draft.theme(&name)) {
                    DestroyWindow(hwnd);
                } else {
                    warn_denied(hwnd);
                }
            }
            DELETE => {
                let Some(name) = draft.from.clone() else { return };
                if !ask(hwnd, &tf!("Удалить тему «{}»?", "Delete the theme \"{}\"?", it: "Eliminare il tema \"{}\"?", tw: "要刪除佈景主題「{}」嗎？", name)) {
                    return;
                }
                if !draft::delete(&name) {
                    warn_denied(hwnd);
                    return;
                }
                EDITOR.with_borrow_mut(|e| if let Some(e) = e {
                    e.themes = st::themes();
                    e.draft = Draft::new(e.draft.colors[4], e.draft.opacity);
                });
                fill_list(GetDlgItem(hwnd, PICK));
                show(hwnd, None);
            }
            _ => {}
        }
    }
}

unsafe extern "system" fn proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    unsafe {
        match msg {
            WM_COMMAND => {
                command(hwnd, (wp & 0xFFFF) as i32, (wp >> 16) as u32);
                0
            }
            WM_DRAWITEM => {
                let item = &*(lp as *const DRAWITEMSTRUCT);
                if let Some((d, font)) = EDITOR.with_borrow(|e| e.as_ref().map(|e| (e.draft.clone(), e.font))) {
                    let id = item.CtlID as i32;
                    let i = if id == ACCENT { 4 } else { (id - SWATCH).clamp(0, 6) as usize };
                    paint::swatch(item, d.colors[i], font);
                }
                1
            }
            WM_PAINT => {
                let mut ps: PAINTSTRUCT = std::mem::zeroed();
                let dc = BeginPaint(hwnd, &mut ps);
                if let Some((d, dpi, font)) = EDITOR.with_borrow(|e| e.as_ref().map(|e| (e.draft.clone(), e.dpi, e.font))) {
                    paint::preview(dc, RECT { left: sc(dpi, 16), top: sc(dpi, 256), right: sc(dpi, 504), bottom: sc(dpi, 440) }, &d.colors, dpi, font);
                }
                EndPaint(hwnd, &ps);
                0
            }
            _ => DefWindowProcW(hwnd, msg, wp, lp),
        }
    }
}
