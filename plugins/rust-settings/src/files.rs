//! The "File manager" page under Personalization: the theme of rust-explorer's windows, the same list as its View > Theme
//! menu and written to the same file (common style::own), so either one shows what the other picked.
use super::*;
use winrust_common::style::{self as st, ALL, FolderLook, OwnStyle};

/// The header, "Same as the bar", every style, then the user's saved themes and the editor that makes them.
pub(super) fn rows() -> Vec<Row> {
    let now = st::folder_look();
    let row = |label: &str, look: FolderLook| {
        let value = if look == now {
            t!("✓ Используется", "✓ In use", it: "✓ In uso", tw: "✓ 使用中")
        } else {
            t!("Применить", "Apply", it: "Applica", tw: "套用")
        };
        Row::Item(label.into(), value.into(), Cmd::FolderTheme(look.text()))
    };
    let bar = t!("Как у панели", "Same as the bar", it: "Come la barra", tw: "與工作列相同");
    let mut rows = vec![
        Row::Header(t!("Тема файлового менеджера", "File manager theme", it: "Tema del file manager", tw: "檔案管理員佈景主題").into()),
        row(bar, FolderLook::Own(OwnStyle::Bar)),
    ];
    rows.extend(ALL.into_iter().map(|s| row(s.title(), FolderLook::Own(OwnStyle::Fixed(s)))));
    rows.push(Row::Header(t!("Мои темы", "My themes", it: "I miei temi", tw: "我的佈景主題").into()));
    rows.push(Row::Item(t!("Создать или изменить тему…", "Create or edit a theme…", it: "Crea o modifica un tema…", tw: "建立或編輯佈景主題…").into(), String::new(), Cmd::ThemeEditor));
    rows.extend(st::themes().into_iter().map(|theme| row(&theme.name, FolderLook::Saved(theme.name.clone()))));
    rows
}

/// Saves the picked theme and tells the open windows.
pub(super) fn apply(choice: &str) {
    match st::try_set_folder_look(&FolderLook::parse(choice)) {
        Ok(()) => st::broadcast(),
        Err(e) => note(e.to_string()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_page_offers_the_bar_and_every_style_as_the_menu_does() {
        let picks: Vec<String> = rows().into_iter().filter_map(|r| match r { Row::Item(_, _, Cmd::FolderTheme(c)) => Some(c), _ => None }).collect();
        let styles: Vec<String> = std::iter::once(OwnStyle::Bar).chain(ALL.into_iter().map(OwnStyle::Fixed)).map(|o| o.name().to_string()).collect();
        assert_eq!(picks[..styles.len()], styles[..]);
    }
}
