use crate::*;

#[test]
fn a_box_drawing_rule_is_a_banner() {
    assert!(Block::is_banner_line("\u{2550}\u{2550}\u{2550}\u{2550}\u{2550}"));
    assert!(Block::is_banner_line("\u{2500}\u{2500}\u{2500}\u{2500} Section \u{2500}\u{2500}\u{2500}\u{2500}"));
    assert!(!Block::is_banner_line("a \u{2500} b"));
}

#[test]
fn a_markdown_table_separator_is_not_a_banner() {
    assert!(!Block::is_banner_line("|---|---|---|"));
    assert!(!Block::is_banner_line("| -------- | :----: | ---: |"));
    assert!(!Block::is_banner_line("|---|"));
    assert!(Block::is_banner_line("-----------------"));
    assert!(Block::is_banner_line("==== Section ===="));
    assert!(Block::is_banner_line("====|===="));
    assert!(!Block::is_banner_line("| a | b |"));
}
