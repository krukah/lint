use crate::{Language, Violation};

impl Language {
    fn blank_lines(self, src: &str) -> Vec<usize> {
        self.blank_line(src).iter().map(Violation::line).collect()
    }
}

#[test]
fn a_blank_line_inside_a_body_fails() {
    let src = "impl A {\n    fn f() {\n        a();\n\n        b();\n    }\n}\n";
    assert_eq!(Language::Rust.blank_lines(src), vec![4]);
}

#[test]
fn a_blank_line_in_a_nested_expression_fails() {
    let arms = "fn f() {\n    match a {\n        B => 1,\n\n        C => 2,\n    }\n}\n";
    assert_eq!(Language::Rust.blank_lines(arms), vec![4]);
    let closure = "fn f() {\n    a(|| {\n        // first\n\n        b()\n    })\n}\n";
    assert_eq!(Language::Rust.blank_lines(closure), vec![4]);
}

#[test]
fn text_and_macro_input_keep_their_blank_lines() {
    let text = "fn f() {\n    a(\"one\n\ntwo\");\n    b(r\"one\n\ntwo\");\n    /* one\n\n    two */\n}\n";
    assert!(Language::Rust.blank_lines(text).is_empty());
    let input = "fn f() {\n    quote! {\n        fn a() {}\n\n        fn b() {}\n    }\n}\n";
    assert!(Language::Rust.blank_lines(input).is_empty());
}

#[test]
fn an_item_inside_a_body_may_stand_apart() {
    let src = "fn f() {\n    struct A {\n        b: u8,\n    }\n\n    impl A {\n        fn c() {}\n\n        fn d() {}\n    }\n\n    a();\n}\n";
    assert!(Language::Rust.blank_lines(src).is_empty());
}

#[test]
fn cuddled_functions_fail() {
    let src = "impl A {\n    fn f() {\n        a();\n    }\n    /// Doc.\n    #[inline]\n    pub(crate) async fn g() {\n        b();\n    }\n}\n";
    assert_eq!(Language::Rust.blank_lines(src), vec![7]);
}

#[test]
fn cuddled_blocks_at_module_scope_fail() {
    let src = "struct A {\n    b: u8,\n}\nimpl A {}\n";
    assert_eq!(Language::Rust.blank_lines(src), vec![4]);
}

#[test]
fn associated_items_cuddle_until_the_first_function() {
    let cuddled = "impl A for B {\n    type C = u8;\n    const D: u8 = 1;\n    fn f() {}\n}\n";
    assert_eq!(Language::Rust.blank_lines(cuddled), vec![4]);
    let declared = "trait A {\n    type C;\n    fn f();\n}\n";
    assert_eq!(Language::Rust.blank_lines(declared), vec![3]);
    let apart = "impl A for B {\n    type C = u8;\n    const D: u8 = 1;\n\n    fn f() {}\n}\n";
    assert!(Language::Rust.blank_lines(apart).is_empty());
}

#[test]
fn signatures_and_one_line_items_may_cuddle() {
    let src = "trait A {\n    fn f();\n    fn g();\n}\n\nstruct B(u8);\nstruct C(u8);\n";
    assert!(Language::Rust.blank_lines(src).is_empty());
}

#[test]
fn a_directive_exempts_the_item_it_sits_above() {
    let src = "// lint:allow(blank-line) a table read in sections\nfn f() {\n    a();\n\n    b();\n}\n\nfn g() {\n    a();\n\n    b();\n}\n";
    assert_eq!(Language::Rust.blank_lines(&format!("mod a;\n{src}")), vec![11]);
}

#[test]
fn typescript_answers_to_nothing() {
    assert!(
        Language::TypeScript
            .blank_lines("function f() {\n  a();\n\n  b();\n}\n")
            .is_empty()
    );
}
