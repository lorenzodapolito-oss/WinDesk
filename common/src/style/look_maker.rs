//! A whole theme from one main colour: what the theme editor starts from.
use super::{mix, rgb};

/// The seven colours (in the order of `COLOR_NAMES`) of a dark or light theme around `accent`.
pub fn theme_colors(accent: u32, light: bool) -> [u32; 7] {
    let white = rgb(255, 255, 255);
    if light {
        let bg = mix(white, accent, 0.07);
        return [
            bg,
            mix(white, accent, 0.24),
            mix(white, accent, 0.13),
            mix(white, accent, 0.20),
            accent,
            mix(rgb(20, 22, 28), accent, 0.12),
            mix(rgb(96, 100, 110), accent, 0.15),
        ];
    }
    let bg = mix(rgb(8, 10, 14), accent, 0.10);
    [
        bg,
        mix(bg, accent, 0.25),
        mix(bg, accent, 0.11),
        mix(bg, accent, 0.18),
        accent,
        mix(white, accent, 0.07),
        mix(rgb(150, 155, 165), accent, 0.22),
    ]
}

/// The three soft glows behind a theme whose main colour is `accent`.
pub fn glows_of(accent: u32) -> [u32; 3] {
    [accent, mix(accent, rgb(36, 90, 224), 0.45), mix(accent, rgb(255, 255, 255), 0.35)]
}

/// Whether dark text reads better than white on this colour.
pub fn is_light_colour(c: u32) -> bool {
    let [r, g, b, _] = c.to_le_bytes().map(u32::from);
    r * 299 + g * 587 + b * 114 > 150_000
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_colour_makes_a_readable_dark_or_light_theme() {
        for accent in [rgb(0, 0, 0), rgb(255, 255, 255), rgb(200, 30, 90), rgb(250, 230, 20)] {
            let (dark, light) = (theme_colors(accent, false), theme_colors(accent, true));
            assert!(!is_light_colour(dark[0]) && is_light_colour(dark[5]));
            assert!(is_light_colour(light[0]) && !is_light_colour(light[5]));
            assert_eq!((dark[4], light[4]), (accent, accent));
        }
    }
}
