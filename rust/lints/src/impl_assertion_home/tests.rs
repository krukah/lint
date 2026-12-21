use crate::{Language, Violation};

/// The `novig` monorepo's crate root, kept as a fixture of a populated `ASSERTION_ROOTS`.
const NOVIG_ROOTS: &[&str] = &["rust/"];

impl Language {
    fn assertion_lines(self, path: &str, src: &str) -> Vec<usize> {
        self.impl_assertion_home_in(NOVIG_ROOTS, path, src, None)
            .into_iter()
            .map(|violation| violation.line())
            .collect()
    }
}

#[test]
fn an_assertion_outside_impls_fails() {
    let src = "mod tests {\n    assert_impl_all!(Primary: Autocommits<Reads>);\n    static_assertions::assert_not_impl_any!(Primary: Replica);\n}\n";
    assert_eq!(Language::Rust.assertion_lines("rust/database/src/postgres/tests.rs", src), vec![2, 3]);
}

#[test]
fn an_assertion_in_impls_passes() {
    let src = "assert_impl_all!(Primary: Autocommits<Reads>);\n";
    assert!(
        Language::Rust
            .assertion_lines("rust/database/src/impls.rs", src)
            .is_empty()
    );
}

#[test]
fn a_value_assertion_and_a_path_outside_rust_pass() {
    let src = "const _: () = assert!(CANCEL >= PLACE);\nassert_eq!(a, b);\n";
    assert!(
        Language::Rust
            .assertion_lines("rust/matching/src/partition/mod.rs", src)
            .is_empty()
    );
    let impl_src = "assert_impl_all!(A: B);\n";
    assert!(Language::Rust.assertion_lines("web/a.rs", impl_src).is_empty());
}

#[test]
fn an_assertion_inside_another_macro_fails() {
    let src = "cfg_if::cfg_if! {\n    if #[cfg(test)] {\n        assert_impl_all!(Primary: Replica);\n    }\n}\n";
    assert_eq!(Language::Rust.assertion_lines("rust/database/src/lib.rs", src), vec![3]);
}

#[test]
fn a_root_crate_keeps_its_home_and_a_lookalike_does_not() {
    let src = "assert_impl_all!(A: B);\n";
    let everywhere = &[""];
    let home = Language::Rust.impl_assertion_home_in(everywhere, "src/impls.rs", src, None);
    let lookalike = Language::Rust.impl_assertion_home_in(everywhere, "crates/xsrc/impls.rs", src, None);
    assert_eq!((home.len(), lookalike.len()), (0, 1));
}

#[test]
fn an_unlisted_repo_is_ignored() {
    let src = "assert_impl_all!(A: B);\n";
    assert!(
        Language::Rust
            .impl_assertion_home("rust/database/src/lib.rs", src, None)
            .is_empty()
    );
}

#[test]
fn only_a_changed_line_answers_when_ranges_are_given() {
    let src = "assert_impl_all!(A: B);\nassert_impl_all!(C: D);\n";
    let changed = [2..3, 9..10];
    let found = Language::Rust.impl_assertion_home_in(NOVIG_ROOTS, "rust/a/src/lib.rs", src, Some(&changed));
    assert_eq!(found.iter().map(Violation::line).collect::<Vec<_>>(), vec![2]);
}
