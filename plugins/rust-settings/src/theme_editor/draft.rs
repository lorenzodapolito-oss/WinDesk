//! The theme being edited, and the list of saved themes it goes into. No window calls, so it is tested.
use winrust_common::style::{self as st, ALL, PALS, Style, Theme, is_light_colour, theme_colors};

#[derive(Clone, PartialEq, Debug)]
pub(super) struct Draft {
    /// The saved theme being edited, None for a new one.
    pub from: Option<String>,
    pub style: Style,
    pub colors: [u32; 7],
    pub opacity: u8,
}

impl Draft {
    /// A new dark theme of the Lagoon family around `accent`.
    pub(super) fn new(accent: u32, opacity: u8) -> Draft {
        Draft { from: None, style: Style::Lagoon, colors: theme_colors(accent, false), opacity }
    }

    /// A saved theme, with the colours it leaves to its style filled in.
    pub(super) fn of(theme: &Theme) -> Draft {
        let p = &PALS[ALL.iter().position(|&s| s == theme.style).unwrap_or(0)];
        let own = [p.bg, p.line, p.hover, p.active, p.accent, p.text, p.dim];
        let colors = std::array::from_fn(|i| if theme.colors[i] == u32::MAX { own[i] } else { theme.colors[i] });
        Draft { from: Some(theme.name.clone()), style: theme.style, colors, opacity: theme.opacity }
    }

    pub(super) fn light(&self) -> bool {
        is_light_colour(self.colors[0])
    }

    /// Every colour again from a main colour, dark or light. Only the Lagoon family can be light.
    pub(super) fn recolor(&mut self, accent: u32, light: bool) {
        self.colors = theme_colors(accent, light);
        if light && self.style.glows().is_none() {
            self.style = Style::Lagoon;
        }
    }

    pub(super) fn theme(&self, name: &str) -> Theme {
        Theme { name: clean(name), style: self.style, colors: self.colors, opacity: self.opacity }
    }
}

/// A name as themes.txt can hold it: one line, no tabs.
pub(super) fn clean(name: &str) -> String {
    name.replace(['\t', '\r', '\n'], " ").trim().to_string()
}

/// `list` with `theme` in it: in place of the one edited (`from`) or of one with its name, else at the end.
pub(super) fn upsert(mut list: Vec<Theme>, from: Option<&str>, theme: Theme) -> Vec<Theme> {
    let at = list.iter().position(|t| Some(t.name.as_str()) == from).or_else(|| list.iter().position(|t| t.name == theme.name));
    match at {
        Some(i) => {
            list[i] = theme.clone();
            let mut k = 0;
            list.retain(|t| { let keep = k == i || t.name != theme.name; k += 1; keep });
        }
        None => list.push(theme),
    }
    list
}

/// Saves and shows a theme. False when the shared files cannot be written.
pub(super) fn save(from: Option<&str>, theme: Theme) -> bool {
    if !["themes.txt", "colors.txt", "style.txt"].iter().all(|f| st::is_writable(f)) {
        return false;
    }
    st::save_themes(&upsert(st::themes(), from, theme.clone()));
    theme.apply();
    true
}

/// Removes a saved theme; the screen goes back to the style's own colours if it was showing it.
pub(super) fn delete(name: &str) -> bool {
    if !["themes.txt", "colors.txt"].iter().all(|f| st::is_writable(f)) {
        return false;
    }
    let list = st::themes();
    let shown = list.iter().any(|t| t.name == name && Some(t.colors) == st::custom_colors());
    if shown {
        st::reset_custom();
    }
    st::save_themes(&list.into_iter().filter(|t| t.name != name).collect::<Vec<_>>());
    st::broadcast();
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    fn named(name: &str, accent: u32) -> Theme {
        Draft::new(accent, 100).theme(name)
    }

    #[test]
    fn saving_adds_replaces_or_renames_without_doubles() {
        let list = upsert(upsert(vec![], None, named("A", 1)), None, named("B", 2));
        assert_eq!(upsert(list.clone(), None, named("A", 3)), [named("A", 3), named("B", 2)]);
        assert_eq!(upsert(list.clone(), Some("A"), named("C", 1)), [named("C", 1), named("B", 2)]);
        assert_eq!(upsert(list, Some("B"), named("A", 4)), [named("A", 4)]);
    }

    #[test]
    fn a_draft_keeps_every_colour_and_can_turn_light() {
        let mut d = Draft::new(0x0000_80FF, 90);
        assert!(!d.light() && d.colors.iter().all(|&c| c != u32::MAX));
        d.recolor(0x0000_80FF, true);
        assert!(d.light());
        let old = Theme { name: "old".into(), style: Style::Terminal, colors: [u32::MAX; 7], opacity: 80 };
        let mut d = Draft::of(&old);
        assert_eq!((d.colors[4], d.style, d.opacity), (PALS[1].accent, Style::Terminal, 80));
        d.recolor(1, true);
        assert_eq!(d.style, Style::Lagoon);
        assert_eq!(clean(" a\tb\n "), "a b");
    }
}
