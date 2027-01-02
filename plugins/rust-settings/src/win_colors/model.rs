//! The parts of a Windows window that can be coloured, and a set of colours (only the parts the user chose).
//! No window calls, so it is tested.
use winrust_common::style::{Pal, is_light_colour, rgb};

/// Where a colour takes effect.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Reach {
    /// Title bar and border, through DWM.
    Title,
    /// Windows' accent colour, the taskbar and Start.
    Shell,
    /// The classic system colours.
    Classic,
}

impl Reach {
    pub(crate) fn explain(self) -> &'static str {
        match self {
            Reach::Title => t!("Окна со стандартным заголовком Windows 11. Цвет держит небольшой фоновый процесс. Программы, рисующие заголовок сами (браузеры, Office), не меняются.", "Windows with the standard Windows 11 title bar. A small background process keeps the colour. Programs that draw their own bar (browsers, Office) do not change.", it: "Finestre con la barra del titolo standard di Windows 11. Il colore resta grazie a un piccolo processo avviato con Windows. I programmi che disegnano da soli la barra (browser, Office) non cambiano.", tw: "使用 Windows 11 標準標題列的視窗。色彩由背景小程式維持。自行繪製標題列的程式（瀏覽器、Office）不會改變。"),
            Reach::Shell => t!("Основной цвет Windows. Панель задач и «Пуск» Windows окрашиваются в тёмной теме; нужен перезапуск проводника.", "Windows' accent colour. Windows' taskbar and Start take it with the dark theme; Explorer has to be restarted.", it: "Colore principale di Windows. Barra delle applicazioni e Start di Windows si colorano con il tema scuro; serve «Riavvia Esplora file».", tw: "Windows 的強調色。Windows 工作列與開始功能表在深色模式下套用；需要重新啟動檔案總管。"),
            Reach::Classic => t!("Только классические программы. Современные приложения Windows 11 используют светлую или тёмную тему и игнорируют этот цвет.", "Classic programs only. Modern Windows 11 apps use the light or dark theme and ignore this colour.", it: "Solo programmi classici (pannelli e utility di vecchio stile). Le app moderne di Windows 11 usano il tema chiaro o scuro e ignorano questo colore.", tw: "僅限傳統程式。新式 Windows 11 應用程式使用淺色或深色模式，會忽略此色彩。"),
        }
    }
}

macro_rules! parts {
    ($($id:ident, $reach:ident, $def:expr, $ru:literal, $en:literal, $it:literal, $tw:literal;)*) => {
        #[derive(Clone, Copy, PartialEq, Eq, Debug)]
        pub(crate) enum Part { $($id,)* }
        impl Part {
            pub(crate) const ALL: &'static [Part] = &[$(Part::$id,)*];
            pub(crate) fn key(self) -> &'static str { match self { $(Part::$id => stringify!($id),)* } }
            pub(crate) fn label(self) -> &'static str { match self { $(Part::$id => t!($ru, $en, it: $it, tw: $tw),)* } }
            pub(crate) fn reach(self) -> Reach { match self { $(Part::$id => Reach::$reach,)* } }
            pub(crate) fn default_color(self) -> u32 { match self { $(Part::$id => $def,)* } }
        }
    };
}

parts! {
    TitleActive, Title, rgb(243, 243, 243), "Заголовок (активное окно)", "Title bar (active)", "Barra del titolo (attiva)", "標題列（使用中）";
    TitleTextActive, Title, rgb(0, 0, 0), "Текст заголовка (активное)", "Title text (active)", "Testo del titolo (attiva)", "標題文字（使用中）";
    BorderActive, Title, rgb(0, 120, 212), "Рамка (активное)", "Border (active)", "Bordo (attiva)", "框線（使用中）";
    TitleInactive, Title, rgb(249, 249, 249), "Заголовок (неактивное)", "Title bar (inactive)", "Barra del titolo (inattiva)", "標題列（非使用中）";
    TitleTextInactive, Title, rgb(140, 140, 140), "Текст заголовка (неактивное)", "Title text (inactive)", "Testo del titolo (inattiva)", "標題文字（非使用中）";
    BorderInactive, Title, rgb(200, 200, 200), "Рамка (неактивное)", "Border (inactive)", "Bordo (inattiva)", "框線（非使用中）";
    Accent, Shell, rgb(0, 120, 212), "Основной цвет", "Accent colour", "Colore principale", "強調色";
    Taskbar, Shell, rgb(32, 32, 32), "Панель задач и Пуск Windows", "Windows taskbar and Start", "Barra delle applicazioni e Start di Windows", "Windows 工作列與開始";
    Window, Classic, rgb(255, 255, 255), "Фон окна", "Window background", "Sfondo della finestra", "視窗背景";
    WindowText, Classic, rgb(0, 0, 0), "Текст окна", "Window text", "Testo della finestra", "視窗文字";
    MenuBar, Classic, rgb(240, 240, 240), "Строка меню", "Menu bar", "Barra dei menu", "功能表列";
    Menu, Classic, rgb(240, 240, 240), "Фон меню", "Menu background", "Sfondo dei menu", "功能表背景";
    MenuText, Classic, rgb(0, 0, 0), "Текст меню", "Menu text", "Testo dei menu", "功能表文字";
    Highlight, Classic, rgb(0, 120, 215), "Выделение", "Selection", "Selezione", "選取範圍";
    HighlightText, Classic, rgb(255, 255, 255), "Выделенный текст", "Selected text", "Testo selezionato", "選取的文字";
    Button, Classic, rgb(240, 240, 240), "Кнопки", "Buttons", "Pulsanti", "按鈕";
    ButtonText, Classic, rgb(0, 0, 0), "Текст кнопок", "Button text", "Testo dei pulsanti", "按鈕文字";
    GrayText, Classic, rgb(109, 109, 109), "Неактивный текст", "Disabled text", "Testo disattivato", "停用的文字";
    Link, Classic, rgb(0, 102, 204), "Ссылки", "Links", "Collegamenti", "連結";
    Tooltip, Classic, rgb(255, 255, 225), "Подсказка", "Tooltip", "Suggerimento", "工具提示";
    TooltipText, Classic, rgb(0, 0, 0), "Текст подсказки", "Tooltip text", "Testo del suggerimento", "工具提示文字";
    Scrollbar, Classic, rgb(200, 200, 200), "Полоса прокрутки", "Scroll bar", "Barra di scorrimento", "捲軸";
    Desktop, Classic, rgb(0, 99, 177), "Рабочий стол (без обоев)", "Desktop (no wallpaper)", "Desktop (senza immagine di sfondo)", "桌面（無桌布）";
}

const HEADER: &str = "WINRUST-COLORS-1";

/// The chosen colours, as COLORREF (0x00BBGGRR), by part. A part not chosen is left as Windows has it.
#[derive(Clone, PartialEq, Debug, Default)]
pub(crate) struct Colors([Option<u32>; 23]);

impl Colors {
    pub(crate) fn get(&self, p: Part) -> Option<u32> {
        self.0[p as usize]
    }
    pub(crate) fn shown(&self, p: Part) -> u32 {
        self.get(p).unwrap_or_else(|| p.default_color())
    }
    pub(crate) fn set(&mut self, p: Part, c: Option<u32>) {
        self.0[p as usize] = c;
    }
    pub(crate) fn has(&self, r: Reach) -> bool {
        Part::ALL.iter().any(|&p| p.reach() == r && self.get(p).is_some())
    }

    pub(crate) fn text(&self) -> String {
        let mut s = format!("{HEADER}\n");
        for &p in Part::ALL {
            if let Some(c) = self.get(p) {
                s += &format!("{}={}\n", p.key(), hex(c));
            }
        }
        s
    }

    /// None when the text is not a colours file.
    pub(crate) fn parse(text: &str) -> Option<Colors> {
        let mut lines = text.trim_start_matches('\u{FEFF}').lines();
        if lines.next()?.trim() != HEADER {
            return None;
        }
        let mut out = Colors::default();
        for line in lines {
            let Some((key, value)) = line.split_once('=') else { continue };
            if let Some(&p) = Part::ALL.iter().find(|p| p.key() == key.trim()) {
                out.set(p, parse_hex(value));
            }
        }
        Some(out)
    }

    /// Every part filled from the seven colours of a WinRust theme.
    pub(crate) fn from_theme(p: &Pal) -> Colors {
        use Part::*;
        let on_accent = if is_light_colour(p.accent) { rgb(0, 0, 0) } else { rgb(255, 255, 255) };
        let mut c = Colors::default();
        for (part, colour) in [
            (TitleActive, p.bg), (TitleTextActive, p.text), (BorderActive, p.accent),
            (TitleInactive, p.hover), (TitleTextInactive, p.dim), (BorderInactive, p.line),
            (Accent, p.accent), (Taskbar, p.bg), (Window, p.bg), (WindowText, p.text),
            (MenuBar, p.hover), (Menu, p.hover), (MenuText, p.text), (Highlight, p.accent), (HighlightText, on_accent),
            (Button, p.active), (ButtonText, p.text), (GrayText, p.dim), (Link, p.accent),
            (Tooltip, p.active), (TooltipText, p.text), (Scrollbar, p.line), (Desktop, p.bg),
        ] {
            c.set(part, Some(colour));
        }
        c
    }
}

/// "#RRGGBB" of a COLORREF.
pub(crate) fn hex(c: u32) -> String {
    format!("#{:02X}{:02X}{:02X}", c & 0xFF, (c >> 8) & 0xFF, (c >> 16) & 0xFF)
}

pub(crate) fn parse_hex(s: &str) -> Option<u32> {
    let s = s.trim().trim_start_matches('#');
    if s.len() != 6 || !s.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    let v = u32::from_str_radix(s, 16).ok()?;
    Some(rgb((v >> 16) as u8, (v >> 8) as u8, v as u8))
}

/// The eight RGBA shades Windows keeps for the accent colour: three lighter, the colour, then darker ones. The taskbar
/// takes the dark ones, so the taskbar's own colour goes there when one is chosen.
pub(crate) fn accent_palette(accent: u32, taskbar: Option<u32>) -> [u8; 32] {
    let bytes = |c: u32| [c as u8, (c >> 8) as u8, (c >> 16) as u8];
    let mix = |to: u8, t: u16| bytes(accent).map(|c| ((u16::from(c) * (100 - t) + u16::from(to) * t) / 100) as u8);
    let dark = |t| taskbar.map(bytes).unwrap_or_else(|| mix(0, t));
    let shades = [mix(255, 60), mix(255, 40), mix(255, 20), bytes(accent), dark(20), dark(40), dark(60), mix(0, 70)];
    let mut out = [0u8; 32];
    for (slot, c) in out.chunks_mut(4).zip(shades) {
        slot[..3].copy_from_slice(&c);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn text_round_trips_only_the_chosen_parts() {
        let mut c = Colors::default();
        c.set(Part::Window, Some(rgb(1, 2, 3)));
        assert!(c.has(Reach::Classic) && !c.has(Reach::Title));
        assert_eq!(c.text(), "WINRUST-COLORS-1\nWindow=#010203\n");
        assert_eq!(Colors::parse(&c.text()), Some(c));
        assert_eq!(Colors::parse("[Theme]\nWindow=#010203"), None);
    }

    #[test]
    fn hex_and_palette() {
        assert_eq!(parse_hex("#0A14ff"), Some(rgb(10, 20, 255)));
        assert_eq!(parse_hex("+12345"), None);
        let p = accent_palette(rgb(100, 100, 100), Some(rgb(9, 8, 7)));
        assert_eq!(&p[12..16], &[100, 100, 100, 0]);
        assert_eq!(&p[20..24], &[9, 8, 7, 0]);
    }

    #[test]
    fn a_theme_fills_every_part() {
        let c = Colors::from_theme(&winrust_common::style::PALS[7]);
        assert!(Part::ALL.iter().all(|&p| c.get(p).is_some()));
        assert_eq!(c.get(Part::Accent), Some(winrust_common::style::PALS[7].accent));
    }
}
