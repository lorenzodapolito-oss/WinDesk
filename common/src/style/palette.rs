//! Built-in style palettes, custom colour overrides, and colour mixing helpers.
use super::{ALL, Cached, Style, broadcast, data_file, is_light_colour, mac_light, own, read_file, style, try_set_bar_opacity, windows_looks, write_file};
use std::io;

/// Colours of one style, as COLORREF (0x00BBGGRR) like GDI wants them.
#[derive(Clone, Copy)]
pub struct Pal {
    pub bg: u32,
    pub line: u32,
    pub hover: u32,
    pub active: u32,
    pub accent: u32,
    pub text: u32,
    pub dim: u32,
}

pub const fn rgb(r: u8, g: u8, b: u8) -> u32 {
    r as u32 | (g as u32) << 8 | (b as u32) << 16
}

/// In the order of `ALL`. Neutral, low-contrast surfaces and one restrained accent (the look of macOS / modern fintech apps).
pub const PALS: [Pal; 18] = [
    // normal: graphite with the Apple system blue
    Pal { bg: rgb(22, 22, 24), line: rgb(46, 46, 50), hover: rgb(36, 36, 40), active: rgb(44, 44, 49), accent: rgb(10, 132, 255), text: rgb(245, 245, 247), dim: rgb(142, 142, 147) },
    // terminal: green on black
    Pal { bg: rgb(8, 11, 9), line: rgb(30, 48, 35), hover: rgb(16, 28, 20), active: rgb(22, 38, 27), accent: rgb(74, 222, 128), text: rgb(204, 232, 212), dim: rgb(98, 132, 108) },
    // dock: midnight ink with indigo
    Pal { bg: rgb(17, 18, 25), line: rgb(40, 42, 56), hover: rgb(29, 31, 42), active: rgb(37, 40, 54), accent: rgb(124, 134, 255), text: rgb(240, 241, 246), dim: rgb(138, 142, 160) },
    // ruby: deep garnet surfaces, a bright ruby accent, warm rose-white text
    Pal { bg: rgb(26, 7, 13), line: rgb(72, 22, 36), hover: rgb(46, 13, 24), active: rgb(60, 17, 31), accent: rgb(232, 52, 84), text: rgb(252, 238, 241), dim: rgb(178, 126, 139) },
    // win7: Aero glass blue
    Pal { bg: rgb(38, 62, 92), line: rgb(92, 122, 158), hover: rgb(58, 90, 128), active: rgb(78, 115, 158), accent: rgb(112, 200, 255), text: rgb(255, 255, 255), dim: rgb(184, 201, 222) },
    // Windows 11 dark: charcoal surfaces and the brighter dark-mode system accent
    Pal { bg: rgb(32, 32, 32), line: rgb(59, 59, 59), hover: rgb(42, 42, 42), active: rgb(51, 51, 51), accent: rgb(96, 205, 255), text: rgb(255, 255, 255), dim: rgb(157, 157, 157) },
    // macos: dark vibrancy. Window graphite, separator grey, the system blue, label white and secondary label grey
    Pal { bg: rgb(30, 30, 32), line: rgb(62, 62, 66), hover: rgb(50, 50, 54), active: rgb(64, 64, 68), accent: rgb(10, 132, 255), text: rgb(242, 242, 247), dim: rgb(152, 152, 158) },
    // lagoon: deep sea green, a bright turquoise accent, foam-white text
    Pal { bg: rgb(6, 30, 34), line: rgb(24, 74, 80), hover: rgb(12, 48, 54), active: rgb(18, 62, 69), accent: rgb(45, 212, 191), text: rgb(226, 250, 247), dim: rgb(128, 176, 178) },
    // sapphire
    Pal { bg: rgb(15, 24, 38), line: rgb(31, 55, 92), hover: rgb(22, 38, 62), active: rgb(27, 46, 77), accent: rgb(79, 148, 255), text: rgb(243, 248, 255), dim: rgb(134, 153, 185) },
    // sky
    Pal { bg: rgb(13, 29, 38), line: rgb(24, 71, 92), hover: rgb(18, 47, 62), active: rgb(21, 59, 77), accent: rgb(56, 196, 255), text: rgb(241, 251, 255), dim: rgb(129, 164, 185) },
    // indigo
    Pal { bg: rgb(21, 22, 38), line: rgb(49, 49, 92), hover: rgb(33, 34, 62), active: rgb(41, 41, 77), accent: rgb(134, 128, 255), text: rgb(247, 246, 255), dim: rgb(146, 149, 185) },
    // amethyst
    Pal { bg: rgb(25, 21, 38), line: rgb(64, 45, 92), hover: rgb(42, 32, 62), active: rgb(53, 38, 77), accent: rgb(181, 118, 255), text: rgb(250, 245, 255), dim: rgb(157, 147, 185) },
    // orchid
    Pal { bg: rgb(30, 19, 35), line: rgb(81, 39, 82), hover: rgb(52, 28, 56), active: rgb(66, 34, 69), accent: rgb(232, 100, 222), text: rgb(253, 244, 253), dim: rgb(168, 143, 178) },
    // rose
    Pal { bg: rgb(33, 20, 29), line: rgb(89, 43, 63), hover: rgb(57, 30, 44), active: rgb(73, 37, 54), accent: rgb(255, 112, 166), text: rgb(255, 245, 249), dim: rgb(173, 146, 165) },
    // crimson
    Pal { bg: rgb(33, 18, 23), line: rgb(89, 37, 42), hover: rgb(57, 26, 31), active: rgb(73, 31, 37), accent: rgb(255, 92, 100), text: rgb(255, 244, 244), dim: rgb(173, 141, 151) },
    // sunset
    Pal { bg: rgb(33, 23, 19), line: rgb(89, 52, 30), hover: rgb(57, 36, 24), active: rgb(73, 44, 27), accent: rgb(255, 138, 61), text: rgb(255, 247, 241), dim: rgb(173, 151, 142) },
    // amber
    Pal { bg: rgb(32, 28, 18), line: rgb(85, 69, 28), hover: rgb(55, 46, 22), active: rgb(70, 57, 25), accent: rgb(245, 190, 56), text: rgb(254, 250, 241), dim: rgb(171, 163, 141) },
    // slate
    Pal { bg: rgb(23, 26, 32), line: rgb(57, 63, 73), hover: rgb(38, 42, 50), active: rgb(47, 52, 62), accent: rgb(158, 172, 196), text: rgb(248, 249, 251), dim: rgb(152, 159, 172) },
];

/// Status colours shared by every style (Apple's dark-mode system green, yellow, red).
pub const GOOD: u32 = rgb(48, 209, 88);
pub const WARN: u32 = rgb(255, 214, 10);
pub const BAD: u32 = rgb(255, 69, 58);

pub fn pal() -> &'static Pal {
    let base = if style() == Style::Mac && mac_light() { &MAC_LIGHT } else { &PALS[ALL.iter().position(|&s| s == style()).unwrap_or(0)] };
    let Some(o) = custom_colors() else { return base };
    // one leaked copy per (style, overrides): a handful at most, and pal() has to hand out a reference
    static CACHE: std::sync::Mutex<Vec<(usize, [u32; 7], &'static Pal)>> = std::sync::Mutex::new(Vec::new());
    let key = base as *const Pal as usize;
    let mut v = CACHE.lock().unwrap();
    if let Some(e) = v.iter().find(|e| e.0 == key && e.1 == o) {
        return e.2;
    }
    let p: &'static Pal = Box::leak(Box::new(custom_pal(base, o)));
    v.push((key, o, p));
    p
}

/// The style's palette with the user's colours on top. Lines, hover and pressed colours that were not set follow the
/// background and text colours, so changing just the background still gives a consistent bar.
pub(super) fn custom_pal(base: &Pal, o: [u32; 7]) -> Pal {
    let get = |i: usize, d: u32| if o[i] == u32::MAX { d } else { o[i] };
    let bg = get(0, base.bg);
    let text = get(5, base.text);
    let derive = o[0] != u32::MAX || o[5] != u32::MAX;
    Pal {
        bg,
        line: get(1, if derive { mix(bg, text, 0.12) } else { base.line }),
        hover: get(2, if derive { mix(bg, text, 0.07) } else { base.hover }),
        active: get(3, if derive { mix(bg, text, 0.12) } else { base.active }),
        accent: get(4, base.accent),
        text,
        dim: get(6, if derive { mix(bg, text, 0.55) } else { base.dim }),
    }
}

/// Names of the colours the user can set, in the order of `Pal`'s fields (bg, line, hover, active, accent, text, dim).
/// The macOS style's own settings, from %ProgramData%\WinRust\glass.txt (`name=value` lines, written by the Glass
/// The macOS style's light colours (light glass, dark text).
pub const MAC_LIGHT: Pal = Pal { bg: rgb(236, 238, 242), line: rgb(204, 206, 212), hover: rgb(224, 226, 231), active: rgb(212, 215, 221), accent: rgb(0, 122, 255), text: rgb(28, 28, 30), dim: rgb(98, 100, 108) };

pub const COLOR_NAMES: [&str; 7] = ["bg", "line", "hover", "active", "accent", "text", "dim"];

static COLORS: Cached<[u32; 7]> = Cached::new("colors.txt", [u32::MAX; 7]); // COLORREF, u32::MAX = the style's own

pub(super) fn read_colors() -> [u32; 7] {
    parse_colors(&read_file("colors.txt").unwrap_or_default())
}

/// `bg=RRGGBB` pairs, one per line or separated by `;` (colors.txt and the templates); unknown names and junk are skipped.
pub(super) fn parse_colors(text: &str) -> [u32; 7] {
    let mut o = [u32::MAX; 7];
    for l in text.split(['\n', ';']) {
        if let Some((k, v)) = l.split_once('=') {
            if let (Some(i), Ok(v)) = (COLOR_NAMES.iter().position(|n| *n == k.trim()), u32::from_str_radix(v.trim(), 16)) {
                if v <= 0xFFFFFF { o[i] = rgb((v >> 16) as u8, (v >> 8) as u8, v as u8); }
            }
        }
    }
    o
}

pub(super) fn colors_text(c: &[u32; 7], sep: &str) -> String {
    c.iter().enumerate().filter(|(_, v)| **v != u32::MAX).map(|(i, v)| format!("{}={:02X}{:02X}{:02X}{sep}", COLOR_NAMES[i], v & 255, (v >> 8) & 255, (v >> 16) & 255)).collect()
}

/// The user's colours (one per `COLOR_NAMES`, u32::MAX = not set), None when none is set. Re-read once a second.
pub fn custom_colors() -> Option<[u32; 7]> {
    if own::active().is_some() { return own::colors(); } // the shared colours were picked for the shared style
    if let Some(look) = windows_looks::active() {
        return look.colors.iter().any(|&v| v != u32::MAX).then_some(look.colors);
    }
    let c = COLORS.get(|t| parse_colors(t.unwrap_or_default()));
    c.iter().any(|v| *v != u32::MAX).then_some(c)
}

/// Sets colour `i` (COLORREF; None = back to the style's own) and tells the other WinRust windows to repaint.
pub fn try_set_custom_color(i: usize, c: Option<u32>) -> io::Result<()> {
    let mut cur = read_colors();
    cur[i] = c.unwrap_or(u32::MAX);
    save_colors(cur)
}

pub fn set_custom_color(i: usize, c: Option<u32>) {
    let _ = try_set_custom_color(i, c);
}

/// Back to the style's own colours and opacity.
pub fn try_reset_custom() -> io::Result<()> {
    save_colors([u32::MAX; 7])?;
    try_set_bar_opacity(100)
}

pub fn reset_custom() {
    let _ = try_reset_custom();
}

pub(super) fn save_colors(c: [u32; 7]) -> io::Result<()> {
    let text = colors_text(&c, "\n");
    let f = data_file("colors.txt").ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "ProgramData"))?;
    if !text.is_empty() || f.exists() {
        write_file("colors.txt", &text)?;
    }
    windows_looks::clear();
    COLORS.store(c);
    broadcast();
    Ok(())
}


/// A raised surface (a card, a tile): pure white on the light style, a step up from the background on the dark ones.
pub fn card() -> u32 {
    if style().light() { rgb(255, 255, 255) } else { mix(pal().bg, pal().text, 0.06) }
}

/// Text and glyphs drawn on an accent fill.
pub fn on_accent() -> u32 {
    let accent = pal().accent;
    if style().light() {
        return if is_light_colour(accent) { pal().text } else { rgb(255, 255, 255) };
    }
    if matches!(style(), Style::Ruby | Style::Mac) || dark(accent) { rgb(255, 255, 255) } else { pal().bg }
}

/// Too dark for dark text on it: only an accent the user picked is.
fn dark(accent: u32) -> bool {
    let [r, g, b, _] = accent.to_le_bytes().map(u32::from);
    r * 299 + g * 587 + b * 114 < 90_000
}

/// `a` moved toward `b` by `t` (0..1), per channel.
pub fn mix(a: u32, b: u32, t: f32) -> u32 {
    let ch = |s: u32| {
        let (x, y) = (((a >> s) & 255) as f32, ((b >> s) & 255) as f32);
        (x + (y - x) * t.clamp(0.0, 1.0)).round() as u32
    };
    ch(0) | ch(8) << 8 | ch(16) << 16
}

pub(super) fn invalidate_colors() {
    COLORS.invalidate();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_picked_accent_is_too_dark_for_dark_text() {
        for (style, p) in ALL.iter().zip(&PALS).filter(|(s, _)| !s.light()) {
            assert!(!dark(p.accent), "{}", style.name());
        }
        assert!(dark(rgb(0, 0, 160)) && dark(rgb(120, 20, 40)) && dark(rgb(90, 90, 80)));
        assert!(!dark(rgb(0, 200, 0)) && !dark(rgb(255, 255, 255)));
    }
}
