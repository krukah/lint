use crate::*;

const RUST_PATH: &str = "crates/book/src/book.rs";
const TS_PATH: &str = "web/src/orders/orders.service.ts";

impl Language {
    fn logged_lines(self, path: &str, src: &str) -> Vec<usize> {
        self.happy_path_log(path, src, None)
            .into_iter()
            .map(|violation| violation.line())
            .collect()
    }
}

#[test]
fn every_rust_info_emit_fails() {
    for emit in [
        "info!(\"booked\");",
        "tracing::info!(\"booked\");",
        "::tracing::info!(\"booked\");",
        "log::info!(\"booked\");",
        "flog!(info, \"booked\");",
        "telemetry::flog!(info, \"booked\");",
    ] {
        let src = format!("fn f() {{\n    {emit}\n}}\n");
        assert_eq!(Language::Rust.logged_lines(RUST_PATH, &src), vec![2], "{emit}");
    }
}

#[test]
fn an_info_emit_inside_another_macro_fails() {
    let src = "async fn f() {\n    tokio::select! {\n        _ = a() => { info!(\"a\"); }\n        _ = b() => { flog!(info, \"b\"); }\n    }\n}\n";
    assert_eq!(Language::Rust.logged_lines(RUST_PATH, src), vec![3, 4]);
}

#[test]
fn an_info_attribute_fails() {
    let bare = "#[stopwatch]\nfn f() {}\n";
    let fields = "#[macros::stopwatch(book = %id)]\nfn f() {}\n";
    assert_eq!(Language::Rust.logged_lines(RUST_PATH, bare), vec![1]);
    assert_eq!(Language::Rust.logged_lines(RUST_PATH, fields), vec![1]);
}

#[test]
fn other_rust_levels_pass() {
    let src = "fn f() {\n    tracing::warn!(\"a\");\n    error!(\"b\");\n    debug!(\"c\");\n    tracing::trace!(\"d\");\n    flog!(warn, \"e\");\n    flog!(debug, \"f\");\n    other::info!(\"g\");\n}\n";
    assert!(Language::Rust.logged_lines(RUST_PATH, src).is_empty());
}

#[test]
fn rust_test_code_passes() {
    let module = "#[cfg(test)]\nmod tests {\n    fn f() {\n        info!(\"a\");\n    }\n}\n";
    let function = "#[test]\nfn t() {\n    info!(\"a\");\n}\n";
    assert!(Language::Rust.logged_lines(RUST_PATH, module).is_empty());
    assert!(Language::Rust.logged_lines(RUST_PATH, function).is_empty());
    let src = "fn f() {\n    info!(\"a\");\n}\n";
    for path in [
        "crates/book/tests/book.rs",
        "crates/book/src/tests/book.rs",
        "crates/book/src/book/tests.rs",
        "crates/book/src/book_test.rs",
        "crates/book/benches/book.rs",
    ] {
        assert!(Language::Rust.logged_lines(path, src).is_empty(), "{path}");
    }
    assert_eq!(Language::Rust.logged_lines("a.rs", src), vec![2]);
}

#[test]
fn every_typescript_info_emit_fails() {
    for emit in [
        "this.logger.log('booked');",
        "this.logger.info('booked');",
        "logger.log('booked');",
        "Logger.log('booked');",
        "this.auditLogger?.log('booked');",
        "console.log('booked');",
        "console.info('booked');",
    ] {
        let src = format!("function f(): void {{\n  {emit}\n}}\n");
        assert_eq!(Language::TypeScript.logged_lines(TS_PATH, &src), vec![2], "{emit}");
        assert_eq!(Language::Tsx.logged_lines("web/src/a.tsx", &src), vec![2], "{emit}");
    }
}

#[test]
fn other_typescript_levels_pass() {
    let src = "function f(): void {\n  this.logger.warn('a');\n  this.logger.error('b');\n  this.logger.debug('c');\n  this.logger.verbose('d');\n  console.warn('e');\n  console.error('f');\n  Math.log(2);\n  this.catalog.log('g');\n}\n";
    assert!(Language::TypeScript.logged_lines(TS_PATH, src).is_empty());
}

#[test]
fn a_spec_file_and_a_script_pass() {
    let src = "function f(): void {\n  this.logger.log('a');\n}\n";
    for path in [
        "web/src/orders/orders.service.spec.ts",
        "web/src/orders/orders.service.intg.spec.ts",
        "web/src/orders/orders.test.ts",
        "web/scripts/seed-data/seed-portfolio.ts",
    ] {
        assert!(Language::TypeScript.logged_lines(path, src).is_empty(), "{path}");
    }
}

#[test]
fn a_directive_above_the_emit_exempts_it() {
    let rust =
        "fn f() {\n    // lint:allow(happy-path-log) the admin audit trail reads this line\n    info!(\"a\");\n}\n";
    let attribute = "// lint:allow(happy-path-log) the persist alarm reads this line\n#[stopwatch]\nfn f() {}\n";
    let typescript = "function f(): void {\n  // lint:allow(happy-path-log) the money movement audit trail\n  this.logger.log('a');\n}\n";
    assert!(Language::Rust.logged_lines(RUST_PATH, rust).is_empty());
    assert!(Language::Rust.logged_lines(RUST_PATH, attribute).is_empty());
    assert!(Language::TypeScript.logged_lines(TS_PATH, typescript).is_empty());
}

#[test]
fn a_directive_without_a_reason_or_for_another_rule_exempts_nothing() {
    let bare = "fn f() {\n    // lint:allow(happy-path-log)\n    info!(\"a\");\n}\n";
    let other = "fn f() {\n    // lint:allow(long-comment) a different rule\n    info!(\"a\");\n}\n";
    let gap = "fn f() {\n    // lint:allow(happy-path-log) the audit trail\n\n    info!(\"a\");\n}\n";
    assert_eq!(Language::Rust.logged_lines(RUST_PATH, bare), vec![3]);
    assert_eq!(Language::Rust.logged_lines(RUST_PATH, other), vec![3]);
    assert_eq!(Language::Rust.logged_lines(RUST_PATH, gap), vec![4]);
}

#[test]
fn a_diff_answers_only_for_the_emits_it_adds() {
    let src = "fn f() {\n    info!(\"old\");\n    info!(\"new\");\n}\n";
    let added = Language::Rust.happy_path_log(RUST_PATH, src, Some(std::slice::from_ref(&(3..4))));
    assert_eq!(added.iter().map(Violation::line).collect::<Vec<_>>(), vec![3]);
}

#[test]
fn lint_file_reports_the_rule_and_accepts_its_directive() {
    let src =
        "fn f() {\n    info!(\"a\");\n    // lint:allow(happy-path-log) the admin audit trail\n    info!(\"b\");\n}\n";
    let rules = Language::Rust
        .lint_file(RUST_PATH, src, None)
        .into_iter()
        .map(|violation| violation.rule())
        .filter(|rule| !OPT_IN_RULES.contains(rule) && *rule != shape::FREE_FUNCTION)
        .collect::<Vec<_>>();
    assert_eq!(rules, vec![HAPPY_PATH_LOG]);
}
