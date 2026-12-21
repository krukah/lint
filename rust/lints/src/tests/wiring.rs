use crate::*;

impl Entry {
    fn rules(path: &str, src: &str) -> Vec<&'static str> {
        Self::check(path, src).iter().map(Violation::rule).collect()
    }
}

#[test]
fn a_wiring_file_takes_modules_and_re_exports() {
    let src =
        "#![allow(dead_code)]\n// a note\nmod a;\npub mod b;\npub use a::*;\nuse std::fmt;\nextern crate alloc;\n";
    assert!(Entry::rules("crate/src/lib.rs", src).is_empty());
    assert!(Entry::rules("crate/src/a/mod.rs", src).is_empty());
}

#[test]
fn a_wiring_file_takes_no_declaration() {
    assert_eq!(Entry::rules("c/src/lib.rs", "pub struct A(u8);"), vec![WIRING_FILE]);
    assert_eq!(Entry::rules("c/src/mod.rs", "const N: u8 = 1;"), vec![WIRING_FILE]);
    assert_eq!(Entry::rules("c/src/lib.rs", "fn f() {}"), vec![WIRING_FILE]);
    assert_eq!(Entry::rules("c/src/lib.rs", "impl A { fn f(&self) {} }"), vec![WIRING_FILE]);
    assert_eq!(Entry::rules("c/src/lib.rs", "thread_local! { static A: u8 = 1; }"), vec![WIRING_FILE]);
}

#[test]
fn an_inline_module_is_a_body_a_wiring_file_may_not_hold() {
    assert_eq!(Entry::rules("c/src/lib.rs", "mod a { pub struct A(u8); }"), vec![WIRING_FILE]);
    assert_eq!(Entry::rules("c/src/lib.rs", "#[cfg(test)]\nmod tests { #[test] fn t() {} }"), vec![WIRING_FILE]);
}

#[test]
fn a_main_file_keeps_its_entry_point_and_nothing_else() {
    assert!(Entry::rules("c/src/main.rs", "use a::b;\nmod c;\nfn main() {}").is_empty());
    assert_eq!(Entry::rules("c/src/main.rs", "fn main() {}\nfn helper() {}"), vec![ENTRY_FILE]);
    assert_eq!(Entry::rules("c/src/main.rs", "struct Args;\nfn main() {}"), vec![ENTRY_FILE]);
}

#[test]
fn a_body_inside_fn_main_is_the_point() {
    let src = "fn main() {\n    struct Local(u8);\n    let a = Local(1);\n}";
    assert!(Entry::rules("c/src/main.rs", src).is_empty());
}

#[test]
fn every_other_file_answers_to_neither_rule() {
    assert!(Entry::rules("c/src/order.rs", "pub struct A(u8);\nfn f() {}").is_empty());
    assert!(Entry::rules("c/src/lib.ts", "export const a = 1;").is_empty());
}

#[test]
fn rust_puts_a_procedural_macro_in_the_crate_root() {
    let src = "#[proc_macro_derive(QueryRow)]\npub fn derive(input: TokenStream) -> TokenStream { input }";
    assert!(Entry::rules("macros/src/lib.rs", src).is_empty());
    let plain = "pub fn derive(input: TokenStream) -> TokenStream { input }";
    assert_eq!(Entry::rules("macros/src/lib.rs", plain), vec![WIRING_FILE]);
}

#[test]
fn a_comment_does_not_break_the_proc_macro_exception() {
    let src = "#[proc_macro_attribute]\n// what it expands to\npub fn mark(a: TokenStream, b: TokenStream) -> TokenStream { b }";
    assert!(Entry::rules("macros/src/lib.rs", src).is_empty());
}

#[test]
fn only_the_attribute_path_marks_a_proc_macro() {
    let src = "#[doc = \"the proc_macro helper\"]\npub fn helper() {}";
    assert_eq!(Entry::rules("macros/src/lib.rs", src), vec![WIRING_FILE]);
}

#[test]
fn a_directive_above_the_item_exempts_it() {
    let src = "mod a;\n// lint:allow(wiring-file) the macro writes the module tree\ntonic::include_proto!(\"v1\");\npub struct A(u8);";
    assert_eq!(Entry::rules("c/src/lib.rs", src), vec![WIRING_FILE]);
    let attributed = "mod a;\n// lint:allow(entry-file) a reason\n#[derive(Debug)]\nstruct Args;\nfn main() {}";
    assert!(Entry::rules("c/src/main.rs", attributed).is_empty());
}

#[test]
fn a_directive_on_the_first_line_exempts_the_file() {
    let src = "// lint:allow(wiring-file) generated bindings land here\npub struct A(u8);\npub struct B(u8);";
    assert!(Entry::rules("c/src/lib.rs", src).is_empty());
}

#[test]
fn a_directive_with_no_reason_exempts_nothing() {
    let src = "// lint:allow(wiring-file)\npub struct A(u8);";
    assert_eq!(Entry::rules("c/src/lib.rs", src), vec![WIRING_FILE]);
    let item = "mod a;\n// lint:allow(wiring-file)\npub struct A(u8);";
    assert_eq!(Entry::rules("c/src/lib.rs", item), vec![WIRING_FILE]);
}
