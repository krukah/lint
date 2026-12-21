use crate::*;

impl Language {
    fn anyhow_count(self, src: &str) -> usize {
        self.anyhow_typed_error(src, None).len()
    }
}

#[test]
fn a_signature_returning_anyhow_result_fails() {
    let src = "pub fn f() -> anyhow::Result<u8> { Ok(1) }\n";
    assert_eq!(Language::Rust.anyhow_count(src), 1);
}

#[test]
fn a_try_from_error_alias_fails() {
    let src = "pub struct Foo;\nimpl TryFrom<u8> for Foo {\n    type Error = anyhow::Error;\n    fn try_from(v: u8) -> Result<Self, Self::Error> { Ok(Foo) }\n}\n";
    assert_eq!(Language::Rust.anyhow_count(src), 1);
}

#[test]
fn a_bare_anyhow_error_parameter_fails() {
    let src = "pub fn f(e: anyhow::Error) {}\n";
    assert_eq!(Language::Rust.anyhow_count(src), 1);
}

#[test]
fn a_qualified_macro_call_fails_with_no_import_at_all() {
    let src = "pub fn f(ok: bool) -> anyhow::Result<()> {\n    if !ok {\n        anyhow::bail!(\"bad\");\n    }\n    Ok(())\n}\n";
    assert_eq!(Language::Rust.anyhow_count(src), 2);
}

#[test]
fn a_bare_macro_call_fails_only_when_the_file_imports_anyhow() {
    let imported = "use anyhow::bail;\npub fn f(ok: bool) {\n    if !ok {\n        bail!(\"bad\");\n    }\n}\n";
    assert_eq!(Language::Rust.anyhow_count(imported), 1);
}

#[test]
fn a_bare_ensure_from_a_lookalike_macro_passes() {
    let src = "use public_api::ensure;\npub fn f(ok: bool) -> Result<(), Error> {\n    ensure!(ok, Error::Bad);\n    Ok(())\n}\n";
    assert_eq!(Language::Rust.anyhow_count(src), 0);
}

#[test]
fn a_context_call_with_an_argument_fails() {
    let src = "pub fn f() -> anyhow::Result<()> {\n    g().context(\"doing thing\")?;\n    Ok(())\n}\n";
    assert_eq!(Language::Rust.anyhow_count(src), 2);
}

#[test]
fn a_with_context_call_fails() {
    let src = "pub fn f() -> anyhow::Result<()> {\n    g().with_context(|| \"lazy\")?;\n    Ok(())\n}\n";
    assert_eq!(Language::Rust.anyhow_count(src), 2);
}

#[test]
fn a_context_call_reports_its_own_line_not_the_chains_first_line() {
    let src = "pub fn f() -> anyhow::Result<()> {\n    web::get(url)\n        .query(&q)\n        .send()\n        .context(\"failed\")?;\n    Ok(())\n}\n";
    let lines = Language::Rust
        .anyhow_typed_error(src, None)
        .into_iter()
        .map(|violation| violation.line())
        .collect::<Vec<usize>>();
    assert_eq!(lines, vec![1, 5]);
}

#[test]
fn a_zero_argument_context_call_passes() {
    let src = "pub fn f(span: &Span) {\n    let ctx = span.context();\n}\n";
    assert_eq!(Language::Rust.anyhow_count(src), 0);
}

#[test]
fn a_clean_file_with_no_anyhow_usage_passes() {
    let src = "pub fn f(v: u8) -> Result<u8, MyError> {\n    if v == 0 {\n        return Err(MyError::Zero);\n    }\n    Ok(v)\n}\n";
    assert_eq!(Language::Rust.anyhow_count(src), 0);
}

#[test]
fn an_untouched_finding_is_not_reported() {
    let src = "pub fn f() -> anyhow::Result<()> {\n    Ok(())\n}\npub fn g() {}\n";
    let elsewhere = [4..5, 10..11];
    assert!(Language::Rust.anyhow_typed_error(src, Some(&elsewhere)).is_empty());
}

#[test]
fn a_touched_finding_is_reported() {
    let src = "pub fn f() -> anyhow::Result<()> {\n    Ok(())\n}\npub fn g() {}\n";
    let on_signature = [1..2, 10..11];
    assert_eq!(Language::Rust.anyhow_typed_error(src, Some(&on_signature)).len(), 1);
}

#[test]
fn a_bare_anyhow_macro_call_fails_when_the_file_imports_anyhow() {
    let src = "use anyhow::anyhow;\npub fn f() -> Result<(), MyError> {\n    let _unused = anyhow!(\"bad\");\n    Ok(())\n}\n";
    assert_eq!(Language::Rust.anyhow_count(src), 1);
}

#[test]
fn a_result_with_an_explicit_anyhow_error_fails() {
    let src = "pub fn f() -> Result<(), anyhow::Error> {\n    Ok(())\n}\n";
    assert_eq!(Language::Rust.anyhow_count(src), 1);
}

#[test]
fn an_error_constructor_call_fails() {
    let src = "pub fn f(e: std::io::Error) -> Other {\n    Other(anyhow::Error::from(e))\n}\n";
    assert_eq!(Language::Rust.anyhow_count(src), 1);
}

#[test]
fn an_error_constructor_passed_as_a_function_fails() {
    let src = "pub fn f(r: Result<u8, std::io::Error>) -> Result<u8, Other> {\n    r.map_err(anyhow::Error::from).map_err(Other::from)\n}\n";
    assert_eq!(Language::Rust.anyhow_count(src), 1);
}

#[test]
fn an_error_import_alone_passes() {
    let src = "use anyhow::Error;\npub struct S;\n";
    assert_eq!(Language::Rust.anyhow_count(src), 0);
}

#[test]
fn a_bare_result_from_a_wrapped_braced_import_fails() {
    let src = "use anyhow::{\n    Context,\n    Result,\n};\npub fn f() -> Result<()> {\n    Ok(())\n}\n";
    assert_eq!(Language::Rust.anyhow_count(src), 1);
}

#[test]
fn a_typescript_file_is_not_judged() {
    assert!(Language::TypeScript.anyhow_typed_error("const x = 1;", None).is_empty());
}

#[test]
fn a_directive_above_the_function_suppresses_every_finding_inside() {
    let src = "// lint:allow(anyhow-typed-error) the vendor's callback signature fixes the return type\npub fn f() -> anyhow::Result<()> {\n    anyhow::bail!(\"bad\");\n}\n";
    assert_eq!(Language::Rust.anyhow_count(src), 0);
}

#[test]
fn a_bare_result_fails_when_the_file_imports_anyhow_result() {
    let src = "use anyhow::Result;\npub fn f() -> Result<()> {\n    Ok(())\n}\n";
    assert_eq!(Language::Rust.anyhow_count(src), 1);
}

#[test]
fn a_bare_result_from_a_braced_anyhow_import_fails() {
    let src = "use anyhow::{bail, Result};\npub fn f() -> Result<()> {\n    Ok(())\n}\n";
    assert_eq!(Language::Rust.anyhow_count(src), 1);
}

#[test]
fn a_bare_result_with_no_anyhow_import_passes() {
    let src = "pub fn f() -> Result<(), MyError> {\n    Ok(())\n}\n";
    assert_eq!(Language::Rust.anyhow_count(src), 0);
}

#[test]
fn a_qualified_result_with_an_explicit_error_type_passes() {
    let src = "pub fn f() -> anyhow::Result<(), MyError> {\n    Ok(())\n}\n";
    assert_eq!(Language::Rust.anyhow_count(src), 0);
}

#[test]
fn a_bare_result_with_an_explicit_error_type_passes() {
    let src = "use anyhow::Result;\npub fn f() -> Result<(), MyError> {\n    Ok(())\n}\n";
    assert_eq!(Language::Rust.anyhow_count(src), 0);
}

#[test]
fn a_same_named_context_method_passes_in_a_file_with_no_anyhow() {
    let src = "pub struct Handoff;\nimpl Handoff {\n    pub fn new() -> Self {\n        Handoff\n    }\n    pub fn context(self, parent: u8) -> u8 {\n        parent\n    }\n}\npub fn f(h: Handoff) -> u8 {\n    h.context(1)\n}\n";
    assert_eq!(Language::Rust.anyhow_count(src), 0);
}

#[test]
fn a_context_call_fails_when_the_file_only_imports_the_context_trait() {
    let src = "use anyhow::Context;\npub fn f() -> Result<(), MyError> {\n    g().context(\"doing thing\")?;\n    Ok(())\n}\n";
    assert_eq!(Language::Rust.anyhow_count(src), 1);
}

#[test]
fn a_directive_above_an_attribute_suppresses_the_annotated_function() {
    let src = "// lint:allow(anyhow-typed-error) the vendor's callback signature fixes the return type\n#[traced]\npub fn f() -> anyhow::Result<()> {\n    anyhow::bail!(\"bad\");\n}\n";
    assert_eq!(Language::Rust.anyhow_count(src), 0);
}

#[test]
fn a_traced_function_with_no_directive_still_fails() {
    let src = "#[traced]\npub fn f() -> anyhow::Result<()> {\n    anyhow::bail!(\"bad\");\n}\n";
    assert_eq!(Language::Rust.anyhow_count(src), 2);
}
