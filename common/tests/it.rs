//! Italian: the language code, the table and the inline `it:` arms.
use winrust_common::{Lang, tables};

#[test]
fn italian_codes_parse() {
    assert_eq!(Lang::parse("it"), Lang::It);
    assert_eq!(Lang::parse("it-IT\r\n"), Lang::It);
    assert_eq!(Lang::parse("it_CH"), Lang::It);
    assert_eq!(Lang::It.name(), "Italiano");
}

#[test]
fn italian_table_has_the_static_texts() {
    assert_eq!(tables::text(Lang::It, "Recycle Bin"), Some("Cestino"));
    assert_eq!(tables::text(Lang::It, "No such text anywhere"), None);
}
