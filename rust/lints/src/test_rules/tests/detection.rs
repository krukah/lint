use super::*;
use crate::test_rules::{FIXTURE_FEATURE, TestCode};

#[test]
fn a_test_mark_makes_a_function_a_test() {
    let marks = [
        "#[test]",
        "#[tokio::test]",
        "#[tokio::test(flavor = \"multi_thread\")]",
        "#[::tokio::test]",
        "#[intg_test]",
        "#[rstest]",
    ];
    assert!(marks.iter().all(|text| TestCode::marks(&Attr::parse(text))));
    let others = ["#[test_case(1)]", "#[should_panic]", "#[derive(Debug)]"];
    assert!(!others.iter().any(|text| TestCode::marks(&Attr::parse(text))));
}

#[test]
fn only_a_predicate_that_requires_test_confines_to_tests() {
    let confined = |text: &str| TestCode::confines(&[Attr::parse(text)]);
    assert!(confined("#[cfg(test)]"));
    assert!(confined("#[cfg(all(not(feature = \"x\"), test))]"));
    assert!(confined("#[intg_test]"));
    assert!(!confined("#[cfg(any(test, feature = \"notify\"))]"));
    assert!(!confined("#[cfg(not(test))]"));
    assert!(!confined("#[cfg(feature = \"contest\")]"));
}

#[test]
fn a_predicate_mentions_test_wherever_it_names_it() {
    let named = [
        "#[cfg(test)]",
        "#[cfg(not(test))]",
        "#[cfg(any(test, feature = \"x\"))]",
        "#[cfg_attr(test, derive(Debug))]",
    ];
    assert!(named.iter().all(|text| TestCode::mentions(&Attr::parse(text))));
    let unnamed = ["#[cfg(feature = \"test\")]", "#[cfg_attr(unix, test)]"];
    assert!(!unnamed.iter().any(|text| TestCode::mentions(&Attr::parse(text))));
}

#[test]
fn the_fixture_gate_is_test_or_the_fixture_feature() {
    let gates = [
        format!("#[cfg(any(test, feature = \"{FIXTURE_FEATURE}\"))]"),
        format!("#[cfg(any(feature = \"{FIXTURE_FEATURE}\", test))]"),
        format!("#[cfg_attr(any(test, feature = \"{FIXTURE_FEATURE}\"), derive(PartialEq))]"),
    ];
    assert!(gates.iter().all(|text| TestCode::fixture(&Attr::parse(text))));
    let others = [
        "#[cfg(test)]".to_string(),
        format!("#[cfg(any(test, feature = \"{FIXTURE_FEATURE}\", feature = \"x\"))]"),
        format!("#[cfg(all(test, feature = \"{FIXTURE_FEATURE}\"))]"),
    ];
    assert!(!others.iter().any(|text| TestCode::fixture(&Attr::parse(text))));
}

#[test]
fn a_comment_rule_scopes_test_marks_and_test_cfgs() {
    let scoped = [
        "#[cfg(test)]",
        "#[cfg(not(test))]",
        "#[cfg(feature = \"intg-test\")]",
        "#[::tokio::test]",
    ];
    assert!(scoped.iter().all(|text| TestCode::scopes(text)));
    let unscoped = [
        "#[cfg(feature = \"contest\")]",
        "#[cfg(feature = \"test_utils\")]",
        "#[cfg_attr(test, derive(Debug))]",
        "#[derive(Debug)]",
        "#[doc = \"see cfg(test)\"]",
    ];
    assert!(!unscoped.iter().any(|text| TestCode::scopes(text)));
}

#[test]
fn a_path_inside_a_tests_module_is_test_code() {
    let inside = [
        "src/a/tests.rs",
        "src/a/tests/fills.rs",
        "src/tests/mod.rs",
        "tests/flow.rs",
        "tests.rs",
    ];
    assert!(inside.iter().all(|path| TestCode::in_tests(path)));
    let outside = ["src/a/tests_util.rs", "src/latests/a.rs", "src/a.rs", "src/a_test.rs"];
    assert!(!outside.iter().any(|path| TestCode::in_tests(path)));
}
