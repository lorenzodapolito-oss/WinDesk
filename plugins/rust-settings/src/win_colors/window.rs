//! The window: the preview on the left, the selected part and the actions on the right.
use super::*;

const CLOSE: i32 = 2; // Esc (IDCANCEL)
const PART: i32 = 200;
const SWATCH: i32 = 201;
const HEX: i32 = 202;
const KEEP: i32 = 203;
const THEME: i32 = 204;
const EXPLAIN: i32 = 205;
const STATUS: i32 = 206;
const APPLY: i32 = 207;
const RESTORE: i32 = 208;
const EXPLORER: i32 = 209;
const SAVE: i32 = 210;
const OPEN: i32 = 211;
const SWITCH: i32 = 220; // .. 222, in the order of SWITCHES
const SWITCHES: [&str; 3] = ["AppsUseLightTheme", "SystemUsesLightTheme", "EnableTransparency"];
const PREVIEW: (i32, i32) = (12, 12);

struct State {
    colors: Colors,
    selected: Part,
    /// the names and colours "Start from a theme" offers
    themes: Vec<(String, Colors)>,
    dpi: i32,
    font: HFONT,
    /// true while the code writes the hex field itself
    writing: bool,
}

thread_local!(static STATE: RefCell<Option<State>> = const { RefCell::new(None) });

fn title() -> &'static str {
    t!("Цвета окон Windows", "Windows window colours", it: "Colori delle finestre di Windows", tw: "Windows 視窗色彩")
}

/// The built-in WinRust themes, then the user's.
fn theme_list() -> Vec<(String, Colors)> {
    let mut v: Vec<(String, Colors)> = ALL.iter().zip(PALS.iter()).map(|(s, p)| (s.title().to_string(), Colors::from_theme(p))).collect();
    for t in st::themes() {
        let base = &PALS[ALL.iter().position(|&s| s == t.style).unwrap_or(0)];
        let own = [base.bg, base.line, base.hover, base.active, base.accent, base.text, base.dim];
        let c: [u32; 7] = std::array::from_fn(|i| if t.colors[i] == u32::MAX { own[i] } else { t.colors[i] });
        let pal = winrust_common::style::Pal { bg: c[0], line: c[1], hover: c[2], active: c[3], accent: c[4], text: c[5], dim: c[6] };
        v.push((t.name, Colors::from_theme(&pal)));
    }
    v
}

fn read<T>(f: impl FnOnce(&State) -> T) -> Option<T> {
    STATE.with_borrow(|s| s.as_ref().map(f))
}

fn change(f: impl FnOnce(&mut State)) {
    STATE.with_borrow_mut(|s| if let Some(s) = s { f(s) });
}

unsafe fn say(hwnd: HWND, text: &str) {
    unsafe { SetWindowTextW(GetDlgItem(hwnd, STATUS), wide(text).as_ptr()) };
}

/// Puts the state into the controls and redraws. `hex_too` is false while the user types in the hex field.
unsafe fn show(hwnd: HWND, hex_too: bool) {
    let Some((part, colour, chosen, dpi)) = read(|s| (s.selected, s.colors.shown(s.selected), s.colors.get(s.selected).is_some(), s.dpi)) else { return };
    unsafe {
        SendMessageW(GetDlgItem(hwnd, PART), CB_SETCURSEL, part as usize, 0);
        SetWindowTextW(GetDlgItem(hwnd, EXPLAIN), wide(part.reach().explain()).as_ptr());
        if hex_too {
            change(|s| s.writing = true);
            SetWindowTextW(GetDlgItem(hwnd, HEX), wide(&model::hex(colour)).as_ptr());
            change(|s| s.writing = false);
        }
        EnableWindow(GetDlgItem(hwnd, KEEP), chosen as i32);
        InvalidateRect(GetDlgItem(hwnd, SWATCH), null(), 1);
        let r = RECT { left: sc(dpi, PREVIEW.0), top: sc(dpi, PREVIEW.1), right: sc(dpi, PREVIEW.0 + scene::W), bottom: sc(dpi, PREVIEW.1 + scene::H) };
        InvalidateRect(hwnd, &r, 0);
    }
}

unsafe fn pick(hwnd: HWND) {
    let Some((part, start)) = read(|s| (s.selected, s.colors.shown(s.selected))) else { return };
    if let Some(c) = sys::pick_color(hwnd, start) {
        change(|s| s.colors.set(part, Some(c)));
        unsafe { show(hwnd, true) };
    }
}

unsafe fn report(hwnd: HWND, result: Result<(), String>, ok: &str) {
    let text = result.map_or_else(|e| tf!("Ошибка: {}", "Error: {}", it: "Errore: {}", tw: "錯誤：{}", e), |()| ok.to_string());
    unsafe { say(hwnd, &text) };
}

// no borrow of STATE is held across a call that opens a dialog or sends messages
unsafe fn command(hwnd: HWND, id: i32, code: u32) {
    unsafe {
        match id {
            CLOSE => {
                DestroyWindow(hwnd);
            }
            PART if code == CBN_SELCHANGE => {
                let at = SendMessageW(GetDlgItem(hwnd, PART), CB_GETCURSEL, 0, 0);
                if let Some(&p) = usize::try_from(at).ok().and_then(|i| Part::ALL.get(i)) {
                    change(|s| s.selected = p);
                    show(hwnd, true);
                }
            }
            SWATCH => pick(hwnd),
            HEX if code == EN_CHANGE && read(|s| !s.writing) == Some(true) => {
                let mut buf = [0u16; 16];
                let n = GetWindowTextW(GetDlgItem(hwnd, HEX), buf.as_mut_ptr(), buf.len() as i32);
                if let Some(c) = model::parse_hex(&String::from_utf16_lossy(&buf[..n.max(0) as usize])) {
                    change(|s| s.colors.set(s.selected, Some(c)));
                    show(hwnd, false);
                }
            }
            KEEP => {
                change(|s| s.colors.set(s.selected, None));
                show(hwnd, true);
            }
            THEME if code == CBN_SELCHANGE => {
                let at = SendMessageW(GetDlgItem(hwnd, THEME), CB_GETCURSEL, 0, 0);
                let picked = read(|s| usize::try_from(at).ok().and_then(|i| s.themes.get(i)).map(|t| t.1.clone())).flatten();
                if let Some(c) = picked {
                    change(|s| s.colors = c);
                    show(hwnd, true);
                    say(hwnd, t!("Тема загружена: нажмите «Применить».", "Theme loaded: press \"Apply to Windows\".", it: "Tema caricato: premi «Applica a Windows».", tw: "已載入佈景主題：請按「套用到 Windows」。"));
                }
            }
            APPLY => {
                if let Some(c) = read(|s| s.colors.clone()) {
                    report(hwnd, apply::apply(&c), t!("Цвета применены.", "Colours applied.", it: "Colori applicati.", tw: "已套用色彩。"));
                }
            }
            RESTORE => {
                let result = apply::restore();
                if result.is_ok() {
                    change(|s| s.colors = Colors::default());
                    show(hwnd, true);
                }
                report(hwnd, result, t!("Прежние цвета возвращены.", "The colours from before are back.", it: "Rimessi i colori che c'erano prima.", tw: "已還原原本的色彩。"));
            }
            EXPLORER => {
                let result = std::process::Command::new("cmd").args(["/c", "taskkill /f /im explorer.exe & start explorer.exe"]).spawn().map(|_| ()).map_err(|e| e.to_string());
                report(hwnd, result, t!("Проводник перезапущен.", "Explorer restarted.", it: "Esplora file riavviato.", tw: "檔案總管已重新啟動。"));
            }
            SAVE => {
                if let Some(result) = read(|s| s.colors.clone()).and_then(|c| files::save(hwnd, &c)) {
                    report(hwnd, result, t!("Файл сохранён.", "File saved.", it: "File salvato.", tw: "檔案已儲存。"));
                }
            }
            OPEN => match files::load(hwnd) {
                Some(Ok(c)) => {
                    change(|s| s.colors = c);
                    show(hwnd, true);
                    say(hwnd, t!("Файл открыт: нажмите «Применить».", "File opened: press \"Apply to Windows\".", it: "File aperto: premi «Applica a Windows».", tw: "已開啟檔案：請按「套用到 Windows」。"));
                }
                Some(Err(e)) => report(hwnd, Err(e), ""),
                None => {}
            },
            _ if (SWITCH..SWITCH + 3).contains(&id) => {
                let on = SendMessageW(GetDlgItem(hwnd, id), BM_GETCHECK, 0, 0) == 1;
                let result = apply::set_switch(SWITCHES[(id - SWITCH) as usize], on);
                report(hwnd, result, t!("Настройка изменена.", "Setting changed.", it: "Impostazione cambiata.", tw: "設定已變更。"));
            }
            _ => {}
        }
    }
}

unsafe fn controls(hwnd: HWND, dpi: i32, font: HFONT) {
    let add = |class: &str, text: &str, style: u32, id: i32, x: i32, y: i32, w: i32, h: i32| unsafe {
        let c = CreateWindowExW(0, wide(class).as_ptr(), wide(text).as_ptr(), WS_CHILD | WS_VISIBLE | style, sc(dpi, x), sc(dpi, y), sc(dpi, w), sc(dpi, h), hwnd, id as usize as HMENU, GetModuleHandleW(null()), null());
        SendMessageW(c, WM_SETFONT, font as usize, 1);
        c
    };
    let button = WS_TABSTOP | BS_PUSHBUTTON as u32;
    let combo = WS_TABSTOP | WS_VSCROLL | CBS_DROPDOWNLIST as u32;
    add("STATIC", t!("Нажмите на часть окна, чтобы выбрать цвет.", "Click a part of the picture to choose its colour.", it: "Clicca una parte dell'immagine per sceglierne il colore.", tw: "按一下圖中的部分即可選擇色彩。"), 0, -1, 724, 12, 320, 36);
    let parts = add("COMBOBOX", "", combo, PART, 724, 52, 320, 320);
    add("BUTTON", "", WS_TABSTOP | BS_OWNERDRAW as u32, SWATCH, 724, 86, 190, 34);
    add("EDIT", "", WS_TABSTOP | WS_BORDER | ES_AUTOHSCROLL as u32, HEX, 924, 90, 120, 26);
    add("STATIC", "", 0, EXPLAIN, 724, 128, 320, 76);
    add("BUTTON", t!("Не менять эту часть", "Do not change this part", it: "Non cambiare questa parte", tw: "不變更此部分"), button, KEEP, 724, 208, 320, 28);
    add("STATIC", t!("Взять цвета из темы", "Start from a theme", it: "Parti da un tema", tw: "從佈景主題開始"), 0, -1, 724, 252, 320, 18);
    let themes = add("COMBOBOX", "", combo, THEME, 724, 272, 320, 320);
    for (i, label) in [
        t!("Приложения в светлой теме", "Apps in light theme", it: "App in tema chiaro", tw: "應用程式使用淺色"),
        t!("Панель задач в светлой теме", "Taskbar in light theme", it: "Barra e Start in tema chiaro", tw: "工作列使用淺色"),
        t!("Прозрачность", "Transparency", it: "Trasparenza", tw: "透明效果"),
    ].into_iter().enumerate() {
        let c = add("BUTTON", label, WS_TABSTOP | BS_AUTOCHECKBOX as u32, SWITCH + i as i32, 724, 310 + i as i32 * 24, 320, 22);
        unsafe { SendMessageW(c, BM_SETCHECK, apply::switch(SWITCHES[i]) as usize, 0) };
    }
    add("BUTTON", t!("Применить к Windows", "Apply to Windows", it: "Applica a Windows", tw: "套用到 Windows"), WS_TABSTOP | BS_DEFPUSHBUTTON as u32, APPLY, 724, 392, 320, 36);
    add("BUTTON", t!("Вернуть прежние", "Restore previous", it: "Ripristina i colori di prima", tw: "還原原本色彩"), button, RESTORE, 724, 434, 320, 28);
    add("BUTTON", t!("Сохранить…", "Save…", it: "Salva su file…", tw: "儲存…"), button, SAVE, 724, 468, 156, 28);
    add("BUTTON", t!("Открыть…", "Open…", it: "Apri file…", tw: "開啟…"), button, OPEN, 888, 468, 156, 28);
    add("BUTTON", t!("Перезапустить проводник", "Restart Explorer", it: "Riavvia Esplora file", tw: "重新啟動檔案總管"), button, EXPLORER, 724, 502, 210, 30);
    add("BUTTON", t!("Закрыть", "Close", it: "Chiudi", tw: "關閉"), button, CLOSE, 942, 502, 102, 30);
    add("STATIC", "", 0, STATUS, 12, 540, 1032, 20);
    unsafe {
        for &p in Part::ALL {
            SendMessageW(parts, CB_ADDSTRING, 0, wide(p.label()).as_ptr() as LPARAM);
        }
        for name in read(|s| s.themes.iter().map(|t| t.0.clone()).collect::<Vec<_>>()).unwrap_or_default() {
            SendMessageW(themes, CB_ADDSTRING, 0, wide(&name).as_ptr() as LPARAM);
        }
        show(hwnd, true);
    }
}

unsafe extern "system" fn proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    unsafe {
        match msg {
            WM_COMMAND => {
                command(hwnd, (wp & 0xFFFF) as i32, (wp >> 16) as u32);
                0
            }
            WM_LBUTTONUP => {
                let Some(dpi) = read(|s| s.dpi) else { return 0 };
                let (x, y) = ((lp & 0xFFFF) as i16 as i32, (lp >> 16) as i16 as i32);
                let (x, y) = (x * 96 / dpi - PREVIEW.0, y * 96 / dpi - PREVIEW.1);
                let inside = (0..scene::W).contains(&x) && (0..scene::H).contains(&y);
                if let Some(p) = inside.then(|| scene::part_at(&scene::shapes(), x, y)).flatten() {
                    change(|s| s.selected = p);
                    show(hwnd, true);
                    pick(hwnd);
                }
                0
            }
            WM_DRAWITEM => {
                let item = &*(lp as *const DRAWITEMSTRUCT);
                if let Some(c) = read(|s| s.colors.shown(s.selected)) {
                    paint::swatch(item, c);
                }
                1
            }
            WM_PAINT => {
                let mut ps: PAINTSTRUCT = std::mem::zeroed();
                let dc = BeginPaint(hwnd, &mut ps);
                if let Some((colors, selected, dpi, font)) = read(|s| (s.colors.clone(), s.selected, s.dpi, s.font)) {
                    paint::preview(dc, (sc(dpi, PREVIEW.0), sc(dpi, PREVIEW.1)), dpi, font, &colors, selected);
                }
                EndPaint(hwnd, &ps);
                0
            }
            _ => DefWindowProcW(hwnd, msg, wp, lp),
        }
    }
}

/// Opens the window over `owner` and returns when it is closed.
pub(in super::super) unsafe fn open(owner: HWND) {
    unsafe {
        let dpi = APP.with_borrow(|a| a.dpi);
        let class = wide("WinRustWindowColors");
        let instance = GetModuleHandleW(null());
        let mut wc: WNDCLASSW = std::mem::zeroed();
        wc.lpfnWndProc = Some(proc);
        wc.hInstance = instance;
        wc.lpszClassName = class.as_ptr();
        wc.hCursor = LoadCursorW(null_mut(), IDC_ARROW);
        wc.hbrBackground = (COLOR_BTNFACE + 1) as usize as HBRUSH;
        RegisterClassW(&wc); // a second time it only fails
        let style = WS_POPUP | WS_CAPTION | WS_SYSMENU | WS_CLIPCHILDREN;
        let mut r = RECT { left: 0, top: 0, right: sc(dpi, 1056), bottom: sc(dpi, 564) };
        AdjustWindowRectEx(&mut r, style, 0, 0);
        let mut at: RECT = std::mem::zeroed();
        GetWindowRect(owner, &mut at);
        let (w, h) = (r.right - r.left, r.bottom - r.top);
        let (x, y) = ((at.left + at.right - w) / 2, (at.top + at.bottom - h) / 2);
        let font = CreateFontW(-sc(dpi, 13), 0, 0, 0, FW_NORMAL as i32, 0, 0, 0, DEFAULT_CHARSET as u32, 0, 0, CLEARTYPE_QUALITY as u32, 0, wide(st::ui_face()).as_ptr());
        STATE.set(Some(State { colors: apply::active(), selected: Part::TitleActive, themes: theme_list(), dpi, font, writing: false }));
        let hwnd = CreateWindowExW(0, class.as_ptr(), wide(title()).as_ptr(), style, x.max(0), y.max(0), w, h, owner, null_mut(), instance, null());
        if !hwnd.is_null() {
            controls(hwnd, dpi, font);
            EnableWindow(owner, 0);
            ShowWindow(hwnd, SW_SHOW);
            let mut m: MSG = std::mem::zeroed();
            while IsWindow(hwnd) != 0 {
                if !winrust_common::msg::next(&mut m) {
                    PostQuitMessage(m.wParam as i32);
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
        STATE.set(None);
    }
}
