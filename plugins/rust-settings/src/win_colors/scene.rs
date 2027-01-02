//! The fake desktop that is clicked on: a list of shapes, each knowing its part. Coordinates are in a 700×520 picture.
//! No window calls, so it is tested.
use super::model::Part;

pub(crate) const W: i32 = 700;
pub(crate) const H: i32 = 520;

#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum Kind {
    Fill,
    /// A border drawn around the rectangle.
    Frame,
    Text(&'static str),
}

#[derive(Clone, Copy)]
pub(crate) struct Shape {
    pub(crate) part: Part,
    pub(crate) kind: Kind,
    /// left, top, width, height
    pub(crate) at: [i32; 4],
}

impl Shape {
    pub(crate) fn hit(&self, x: i32, y: i32) -> bool {
        let [l, t, w, h] = self.at;
        let inside = |grow: i32| x >= l - grow && x < l + w + grow && y >= t - grow && y < t + h + grow;
        match self.kind {
            Kind::Frame => inside(7) && !inside(-3),
            _ => inside(0),
        }
    }
}

/// The part under a point: the shape drawn last wins.
pub(crate) fn part_at(shapes: &[Shape], x: i32, y: i32) -> Option<Part> {
    shapes.iter().rev().find(|s| s.hit(x, y)).map(|s| s.part)
}

pub(crate) fn shapes() -> Vec<Shape> {
    use Part::*;
    let mut v = Vec::new();
    let mut add = |part, kind, x, y, w, h| v.push(Shape { part, kind, at: [x, y, w, h] });
    let fill = Kind::Fill;
    add(Desktop, fill, 0, 0, W, H);

    // the inactive window
    add(Window, fill, 330, 24, 340, 200);
    add(TitleInactive, fill, 330, 24, 340, 34);
    add(BorderInactive, Kind::Frame, 330, 24, 340, 200);
    add(TitleTextInactive, Kind::Text(t!("Неактивное окно", "Inactive window", it: "Finestra inattiva", tw: "非使用中視窗")), 342, 31, 170, 20);
    add(TitleTextInactive, Kind::Text("—   □   ×"), 586, 31, 76, 20);
    add(WindowText, Kind::Text(t!("Обычный текст", "Normal text", it: "Testo normale", tw: "一般文字")), 520, 74, 130, 20);

    // the active window
    add(Window, fill, 40, 100, 470, 340);
    add(TitleActive, fill, 40, 100, 470, 36);
    add(BorderActive, Kind::Frame, 40, 100, 470, 340);
    add(TitleTextActive, Kind::Text(t!("Активное окно", "Active window", it: "Finestra attiva", tw: "使用中視窗")), 54, 108, 180, 20);
    add(TitleTextActive, Kind::Text("—   □   ×"), 422, 108, 76, 20);
    add(MenuBar, fill, 40, 136, 470, 28);
    add(MenuText, Kind::Text(t!("Файл", "File", it: "File", tw: "檔案")), 54, 140, 44, 20);
    add(MenuText, Kind::Text(t!("Правка", "Edit", it: "Modifica", tw: "編輯")), 106, 140, 70, 20);
    add(MenuText, Kind::Text(t!("Вид", "View", it: "Visualizza", tw: "檢視")), 184, 140, 80, 20);
    add(Scrollbar, fill, 492, 164, 18, 276);
    add(WindowText, Kind::Text(t!("Обычный текст окна", "Normal window text", it: "Testo normale della finestra", tw: "視窗中的一般文字")), 64, 182, 200, 20);
    add(Highlight, fill, 60, 212, 190, 24);
    add(HighlightText, Kind::Text(t!("Выделенный текст", "Selected text", it: "Testo selezionato", tw: "選取的文字")), 66, 214, 160, 20);
    add(Link, Kind::Text(t!("Ссылка", "A link", it: "Un collegamento", tw: "連結")), 64, 248, 140, 20);
    add(GrayText, Kind::Text(t!("Неактивный текст", "Disabled text", it: "Testo disattivato", tw: "停用的文字")), 64, 278, 150, 20);
    add(Button, fill, 64, 390, 110, 32);
    add(ButtonText, Kind::Text("OK"), 108, 396, 28, 20);
    add(Button, fill, 186, 390, 110, 32);
    add(ButtonText, Kind::Text(t!("Отмена", "Cancel", it: "Annulla", tw: "取消")), 210, 396, 66, 20);
    add(Accent, fill, 320, 394, 160, 24);
    add(HighlightText, Kind::Text(t!("Основной цвет", "Accent colour", it: "Colore principale", tw: "強調色")), 336, 396, 130, 20);

    // an open menu and a tooltip
    add(Menu, fill, 280, 166, 160, 100);
    add(MenuText, Kind::Text(t!("Открыть", "Open", it: "Apri", tw: "開啟")), 294, 174, 90, 20);
    add(Highlight, fill, 284, 200, 152, 24);
    add(HighlightText, Kind::Text(t!("Сохранить", "Save", it: "Salva", tw: "儲存")), 294, 202, 90, 20);
    add(GrayText, Kind::Text(t!("Печать", "Print", it: "Stampa", tw: "列印")), 294, 234, 90, 20);
    add(Tooltip, fill, 330, 320, 150, 30);
    add(TooltipText, Kind::Text(t!("Подсказка", "Tooltip", it: "Suggerimento", tw: "工具提示")), 342, 325, 110, 20);

    // the taskbar
    add(Taskbar, fill, 0, 472, W, 48);
    add(Accent, fill, 292, 484, 24, 24);
    add(Accent, fill, 328, 512, 24, 4);
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_part_can_be_clicked() {
        let shapes = shapes();
        for &p in Part::ALL {
            let found = (-8..W + 8).any(|x| (-8..H + 8).any(|y| part_at(&shapes, x, y) == Some(p)));
            assert!(found, "{p:?}");
        }
    }

    #[test]
    fn the_border_is_an_edge_and_the_last_shape_wins() {
        let s = shapes();
        assert_eq!(part_at(&s, 40, 300), Some(Part::BorderActive));
        assert_eq!(part_at(&s, 200, 300), Some(Part::Window));
        assert_eq!(part_at(&s, 10, 10), Some(Part::Desktop));
        assert_eq!(part_at(&s, 300, 500), Some(Part::Accent));
    }
}
