use super::*;
use crate::test_rules::{FIXTURE_FEATURE, TEST_CFG, TEST_HOME};

#[test]
fn a_cfg_that_names_test_fails_on_any_item() {
    let cases = [
        "#[cfg(test)]\nfn helper() {}\n",
        "#[cfg(test)]\nuse std::fmt;\n",
        "#[cfg(test)]\nimpl A {}\n",
        "#[cfg(not(test))]\nimpl Default for A {}\n",
        "#[cfg_attr(test, derive(Debug))]\nstruct A;\n",
        "#[cfg(any(test, feature = \"intg-test\"))]\npub fn fixture() {}\n",
        "struct A {\n    #[cfg(test)]\n    probe: u8,\n}\n",
    ];
    for src in cases {
        assert_eq!(Found::of("src/a.rs", src).count(TEST_CFG), 1, "{src}");
    }
}

#[test]
fn the_fixture_gate_passes() {
    let cases = [
        format!("#[cfg(any(test, feature = \"{FIXTURE_FEATURE}\"))]\npub fn fixture() {{}}\n"),
        format!("#[cfg(any(feature = \"{FIXTURE_FEATURE}\", test))]\npub fn fixture() {{}}\n"),
        format!("#[cfg_attr(any(test, feature = \"{FIXTURE_FEATURE}\"), derive(PartialEq))]\nstruct A;\n"),
    ];
    for src in cases {
        assert!(Found::of("src/a.rs", &src).is_empty(), "{src}");
    }
    let wider = format!("#[cfg(any(test, feature = \"{FIXTURE_FEATURE}\", feature = \"x\"))]\npub fn f() {{}}\n");
    assert_eq!(Found::of("src/a.rs", &wider).count(TEST_CFG), 1);
}

#[test]
fn a_feature_named_test_is_no_test_cfg() {
    let src = "#[cfg(feature = \"intg-test\")]\npub fn f() {}\n";
    assert!(Found::of("src/a.rs", src).is_empty());
}

#[test]
fn a_cfg_macro_that_names_test_fails() {
    let cases = [
        "fn f() -> bool {\n    cfg!(test)\n}\n",
        "fn f() {\n    assert!(cfg!(not(test)));\n}\n",
    ];
    for src in cases {
        assert_eq!(Found::of("src/a.rs", src).lines(TEST_CFG), vec![2], "{src}");
    }
    let feature = "fn f() -> bool {\n    cfg!(feature = \"test\")\n}\n";
    assert!(Found::of("src/a.rs", feature).is_empty());
}

#[test]
fn the_body_of_a_test_confined_item_is_test_code() {
    let src = "#[cfg(test)]\nimpl A {\n    fn f() -> bool {\n        cfg!(test)\n    }\n}\n";
    assert_eq!(Found::of("src/a.rs", src).lines(TEST_CFG), vec![1]);
    let marked = "#[test]\nfn t() {\n    assert!(cfg!(test));\n}\n";
    assert_eq!(Found::of("src/a.rs", marked).count(TEST_CFG), 0);
}

#[test]
fn a_suite_takes_a_bare_cfg_test() {
    let cases = [
        ("#[cfg(all(test, feature = \"coin\"))]\nmod tests;\n", 1),
        ("#[cfg(test)]\n#[cfg(feature = \"coin\")]\nmod tests;\n", 2),
        ("pub mod a;\nmod tests;\n", 2),
    ];
    for (src, line) in cases {
        let found = Found::of("src/lib.rs", src);
        assert_eq!(found.lines(TEST_CFG), vec![line], "{src}");
        assert_eq!(found.count(TEST_HOME), 0, "{src}");
    }
    let inside = "#[cfg(feature = \"coin\")]\nmod kafka;\n";
    assert!(Found::of("src/a/tests/mod.rs", inside).is_empty());
    let confined = "mod law;\nmod tests;\n";
    assert!(Found::confined("src/fuzz/mod.rs", confined).is_empty());
}

#[test]
fn a_finding_quotes_the_whole_attribute() {
    let wrapped = "#[cfg(any(\n    test,\n    feature = \"x\"\n))]\nfn f() {}\n";
    let found = Found::of("src/a.rs", wrapped);
    assert!(found.messages(TEST_CFG)[0].starts_with("`#[cfg(any(test, feature = \"x\"))]` gates"));
    let inline = Found::of("src/a.rs", "#[cfg(test)] fn f() {}\n");
    assert!(inline.messages(TEST_CFG)[0].starts_with("`#[cfg(test)]` gates"));
}

#[test]
fn a_tests_module_is_free_to_gate() {
    let src = "#[cfg(test)]\nfn helper() {}\nfn f() -> bool {\n    cfg!(test)\n}\n";
    assert!(Found::of("src/a/tests.rs", src).is_empty());
}

#[test]
fn a_directive_reaches_across_comments_and_attributes() {
    let src = "pub struct B;\n// lint:allow(test-cfg) the derive differs in tests on purpose\n/// A row.\n#[derive(\n    Debug,\n)]\n#[cfg(test)]\nstruct A;\n";
    assert!(Found::of("src/a.rs", src).is_empty());
    let gap = "pub struct B;\n// lint:allow(test-cfg) a reason\n\n#[cfg(test)]\nstruct A;\n";
    assert_eq!(Found::of("src/a.rs", gap).count(TEST_CFG), 1);
}

#[test]
fn a_directive_stops_at_an_item_that_shares_its_attribute_line() {
    let src = "pub struct C;\n// lint:allow(test-cfg) a reason\n#[derive(Debug)] struct B;\n#[cfg(test)]\nstruct A;\n";
    assert_eq!(Found::of("src/a.rs", src).lines(TEST_CFG), vec![4]);
    let trailing =
        "pub struct C;\n// lint:allow(test-cfg) a reason\n#[derive(Debug)] // a note\n#[cfg(test)]\nstruct A;\n";
    assert!(Found::of("src/a.rs", trailing).is_empty());
}
