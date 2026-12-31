//! rust-explorer: the file manager's own theme (#1426), "Theme" in the View menu. As the bar unless chosen otherwise.

use super::*;
use winrust_common::style::{self, ALL, FolderLook as Choice, OwnStyle};

/// Menu ids: `FIRST` as the bar, then the styles, then the user's saved themes (the first `SAVED` of them).
pub(super) const FIRST: usize = 250;
const SAVED_FIRST: usize = FIRST + 1 + ALL.len();
const SAVED: usize = 64;
/// The menu's columns: the look of the bar and the older styles, then the Laguna colours, then the saved themes.
const LAGUNA_COLOURS: usize = 10;
const SECOND_COLUMN: usize = SAVED_FIRST - LAGUNA_COLOURS;
const PER_COLUMN: usize = 12;

fn starts_column(id: usize) -> bool { id == SECOND_COLUMN || (id >= SAVED_FIRST && (id - SAVED_FIRST).is_multiple_of(PER_COLUMN)) }
pub(super) const LAST: usize = SAVED_FIRST + SAVED - 1;

/// Takes the saved choice: at the start, and when a window (this one too) broadcasts a new look. A saved theme that was
/// deleted leaves the bar's look.
pub(super) fn load() {
    match style::folder_look() {
        Choice::Own(own) => style::set_own_style(own),
        Choice::Saved(name) => match style::themes().into_iter().find(|t| t.name == name) {
            Some(theme) => style::set_own_theme(&theme),
            None => style::set_own_style(OwnStyle::Bar),
        },
    }
}

fn choice(id: usize, themes: &[style::Theme]) -> Option<Choice> {
    match id {
        FIRST => Some(Choice::Own(OwnStyle::Bar)),
        _ if id > FIRST && id < SAVED_FIRST => Some(Choice::Own(OwnStyle::Fixed(ALL[id - FIRST - 1]))),
        _ if (SAVED_FIRST..=LAST).contains(&id) => themes.get(id - SAVED_FIRST).map(|t| Choice::Saved(t.name.clone())),
        _ => None,
    }
}

/// Adds the "Theme" submenu to menu `m`, the choice in use ticked.
pub(super) unsafe fn append(m: HMENU) {
    let (now, themes) = (style::folder_look(), style::themes());
    unsafe {
        let sub = CreatePopupMenu();
        for id in FIRST..=LAST {
            let Some(item) = choice(id, &themes) else { continue };
            let label = match &item {
                Choice::Own(OwnStyle::Bar) => t!("Как у панели", "Same as the bar", it: "Come la barra", ar: "مثل الشريط", ja: "バーと同じ", pt: "Igual à barra", zh: "与任务栏相同", es: "Igual que la barra", de: "Wie die Leiste", fr: "Comme la barre", tr: "Çubukla aynı", tw: "與工作列相同", ko: "작업 표시줄과 동일", uk: "Як у панелі"),
                Choice::Own(OwnStyle::Fixed(s)) => s.title(),
                Choice::Saved(name) => name.as_str(),
            };
            if id == FIRST + 1 { menu::sep(sub); }
            menu::item(sub, id, "", label, item == now);
            if starts_column(id) { menu::column_break(sub); }
        }
        menu::submenu(m, "\u{E790}", t!("Тема", "Theme", it: "Tema", ar: "السمة", ja: "テーマ", pt: "Tema", zh: "主题", es: "Tema", de: "Design", fr: "Thème", tr: "Tema", tw: "佈景主題", ko: "테마", uk: "Тема"), sub);
    }
}

/// The theme picked as menu id `id`: saved, then every window takes it on the broadcast.
pub(super) fn pick(h: HWND, id: usize) {
    let Some(picked) = choice(id, &style::themes()) else { return };
    match style::try_set_folder_look(&picked) {
        Ok(()) => style::broadcast(),
        Err(e) => warn(h, &e.to_string()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_choice_has_one_menu_id_and_saved_themes_follow_the_styles() {
        let mine = [style::Theme { name: "Mio: blu".into(), style: style::Style::Lagoon, colors: [1; 7], opacity: 100 }];
        let all: Vec<Choice> = (FIRST..=LAST).filter_map(|id| choice(id, &mine)).collect();
        assert_eq!(all.len(), ALL.len() + 2);
        assert_eq!(all[0], Choice::Own(OwnStyle::Bar));
        assert_eq!(all[all.len() - 1], Choice::Saved("Mio: blu".into()));
        assert!(all.iter().all(|c| Choice::parse(&c.text()) == *c));
        assert_eq!((choice(FIRST - 1, &mine), choice(LAST + 1, &mine)), (None, None));
    }

    #[test]
    fn no_column_is_too_tall_for_a_small_screen() {
        let mut rows = 0;
        for id in FIRST..=LAST {
            rows = if starts_column(id) { 1 } else { rows + 1 };
            assert!(rows <= PER_COLUMN, "{id}");
        }
        assert_eq!(choice(SECOND_COLUMN, &[]), Some(Choice::Own(OwnStyle::Fixed(style::Style::Sapphire))));
    }

}
