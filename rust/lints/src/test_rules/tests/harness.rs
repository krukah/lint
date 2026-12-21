use super::*;

const PACKAGE: &str = "[package]\nname = \"a\"\n";
const QUIET_LIB: &str = "[lib]\ntest = false\ndoctest = false\n";
const TESTED_LIB: &str = "[lib]\ndoctest = false\n";
const UNTESTED: &str = "pub struct A;\n";
const TESTED: &str = "#[cfg(test)]\nmod tests;\n";
const SUITE: &str = "#[test]\nfn t() {}\n";
const MAIN: &str = "fn main() {}\n";

#[test]
fn a_library_runs_its_harness_exactly_when_it_has_tests() {
    let tested = [("src/lib.rs", TESTED), ("src/tests.rs", SUITE)];
    assert!(Judged::of(&format!("{PACKAGE}{TESTED_LIB}"), &tested).is_empty());
    let untested = [("src/lib.rs", UNTESTED)];
    assert!(Judged::of(&format!("{PACKAGE}{QUIET_LIB}"), &untested).is_empty());
}

#[test]
fn a_library_with_no_tests_sets_test_false() {
    let untested = [("src/lib.rs", UNTESTED)];
    assert_eq!(Judged::of(&format!("{PACKAGE}{TESTED_LIB}"), &untested).lines(), vec![3]);
}

#[test]
fn a_library_that_sets_test_false_never_runs_its_tests() {
    let tested = [("src/lib.rs", TESTED), ("src/tests.rs", SUITE)];
    assert_eq!(Judged::of(&format!("{PACKAGE}{QUIET_LIB}"), &tested).lines(), vec![4]);
}

#[test]
fn every_library_sets_doctest_false() {
    let manifest = format!("{PACKAGE}[lib]\ntest = false\n");
    assert_eq!(Judged::of(&manifest, &[("src/lib.rs", UNTESTED)]).lines(), vec![3]);
    let tested = [("src/lib.rs", TESTED), ("src/tests.rs", SUITE)];
    assert_eq!(Judged::of(PACKAGE, &tested).lines(), vec![1]);
}

#[test]
fn a_dotted_lib_path_reaches_the_lib_tree() {
    let manifest = format!("{PACKAGE}[lib]\npath = \"./src/lib.rs\"\ndoctest = false\n");
    let tested = [("src/lib.rs", TESTED), ("src/tests.rs", SUITE)];
    assert!(Judged::of(&manifest, &tested).is_empty());
}

#[test]
fn the_lib_tree_follows_paths_and_nested_modules() {
    let manifest = format!("{PACKAGE}{TESTED_LIB}");
    let path = [
        ("src/lib.rs", "#[path = \"suite/all.rs\"]\nmod all;\n"),
        ("src/suite/all.rs", SUITE),
    ];
    assert!(Judged::of(&manifest, &path).is_empty());
    let nested = [
        ("src/lib.rs", "mod a;\n"),
        ("src/a.rs", "mod b;\n"),
        ("src/a/b/mod.rs", TESTED),
        ("src/a/b/tests.rs", SUITE),
    ];
    assert!(Judged::of(&manifest, &nested).is_empty());
}

#[test]
fn a_test_outside_the_lib_tree_does_not_count() {
    let files = [
        ("src/lib.rs", UNTESTED),
        ("src/stray.rs", SUITE),
        ("tests/flow.rs", SUITE),
    ];
    assert_eq!(Judged::of(&format!("{PACKAGE}{TESTED_LIB}"), &files).lines(), vec![3]);
}

#[test]
fn a_macro_that_writes_tests_counts() {
    let src = "macro_rules! laws {\n    ($law:ident) => {\n        #[test]\n        fn $law() {}\n    };\n}\n";
    assert!(Judged::of(&format!("{PACKAGE}{TESTED_LIB}"), &[("src/lib.rs", src)]).is_empty());
}

#[test]
fn every_binary_sets_test_false() {
    let main = [("src/main.rs", MAIN)];
    let manifest = format!("{PACKAGE}[[bin]]\nname = \"a\"\npath = \"src/main.rs\"\n");
    assert_eq!(Judged::of(&manifest, &main).lines(), vec![3]);
    let quiet = format!("{manifest}test = false\n");
    assert!(Judged::of(&quiet, &main).is_empty());
}

#[test]
fn an_implicit_binary_needs_a_bin_table() {
    let main = [("src/main.rs", MAIN)];
    assert_eq!(Judged::of(PACKAGE, &main).lines(), vec![1]);
    assert_eq!(Judged::of(PACKAGE, &[("src/bin/tool.rs", MAIN)]).lines(), vec![1]);
    let named = format!("{PACKAGE}[[bin]]\nname = \"a\"\ntest = false\n");
    assert!(Judged::of(&named, &main).is_empty());
    let off = "[package]\nname = \"a\"\nautobins = false\n";
    assert!(Judged::of(off, &main).is_empty());
}

#[test]
fn a_directive_above_a_table_exempts_that_table() {
    let manifest = format!(
        "{PACKAGE}{TESTED_LIB}# lint:allow(test-harness) the CI smoke test runs this binary\n[[bin]]\nname = \"a\"\npath = \"src/main.rs\"\n"
    );
    let files = [("src/lib.rs", UNTESTED), ("src/main.rs", MAIN)];
    assert_eq!(Judged::of(&manifest, &files).lines(), vec![3]);
}

#[test]
fn a_directive_atop_the_manifest_exempts_the_package() {
    let manifest = format!("# lint:allow(test-harness) a vendored crate keeps its upstream manifest\n{PACKAGE}");
    assert!(Judged::of(&manifest, &[("src/lib.rs", UNTESTED)]).is_empty());
}
