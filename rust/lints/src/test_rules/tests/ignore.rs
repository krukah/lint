use super::*;
use crate::test_rules::TEST_IGNORE;

#[test]
fn an_ignored_test_fails_on_its_attribute() {
    let cases = [
        "#[test]\n#[ignore]\nfn t() {}\n",
        "#[test]\n#[ignore = \"slow\"]\nfn t() {}\n",
        "#[tokio::test]\n#[cfg_attr(not(feature = \"coin\"), ignore)]\nasync fn t() {}\n",
    ];
    for src in cases {
        assert_eq!(Found::of("src/a/tests.rs", src).lines(TEST_IGNORE), vec![2], "{src}");
    }
}

#[test]
fn an_ignored_test_fails_anywhere() {
    let src = "#[test]\n#[ignore]\nfn t() {}\n";
    assert_eq!(Found::of("tests/flow.rs", src).count(TEST_IGNORE), 1);
    let inline = "#[cfg(test)]\nmod tests {\n    #[test]\n    #[ignore]\n    fn t() {}\n}\n";
    assert_eq!(Found::of("src/a.rs", inline).lines(TEST_IGNORE), vec![4]);
}

#[test]
fn an_ignored_method_fails() {
    let src = "impl A {\n    #[ignore]\n    fn m() {}\n}\n";
    assert_eq!(Found::of("src/a.rs", src).lines(TEST_IGNORE), vec![2]);
}

#[test]
fn a_running_test_passes() {
    let src = "#[test]\n#[should_panic]\nfn t() {}\n";
    assert!(Found::of("src/a/tests.rs", src).is_empty());
}

#[test]
fn a_directive_exempts_the_test_below_it() {
    let src = "use super::*;\n// lint:allow(test-ignore) a benchmark the suite runs on request\n#[test]\n#[ignore]\nfn t() {}\n";
    assert!(Found::of("src/a/tests.rs", src).is_empty());
}
