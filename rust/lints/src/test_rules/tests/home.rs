use super::*;
use crate::test_rules::{FIXTURE_FEATURE, Package, TEST_CFG, TEST_HOME};

#[test]
fn an_inline_test_module_fails_wherever_it_sits() {
    let cases = [
        "#[cfg(test)]\nmod tests {\n    #[test]\n    fn t() {}\n}\n",
        "mod tests {\n    #[test]\n    fn t() {}\n}\n",
        "#[cfg(test)]\nmod fixtures {\n    pub fn f() {}\n}\n",
    ];
    for src in cases {
        assert_eq!(Found::of("src/a.rs", src).count(TEST_HOME), 1, "{src}");
        assert_eq!(Found::of("src/lib.rs", src).count(TEST_HOME), 1, "{src}");
    }
}

#[test]
fn an_inline_test_module_answers_on_its_mod_line() {
    let src = "pub struct A;\n#[cfg(test)]\nmod tests {\n    #[test]\n    fn t() {}\n}\n";
    assert_eq!(Found::of("src/a.rs", src).lines(TEST_HOME), vec![3]);
}

#[test]
fn an_inline_test_module_answers_to_test_home_alone() {
    let src = "#[cfg(test)]\nmod tests {\n    #[cfg(test)]\n    fn f() {}\n}\n";
    assert_eq!(Found::of("src/a.rs", src).count(TEST_CFG), 0);
}

#[test]
fn a_module_nested_in_a_test_module_is_free() {
    let src = "#[cfg(test)]\nmod tests {\n    mod inner {}\n    #[cfg(test)]\n    mod deeper {}\n}\n";
    assert_eq!(Found::of("src/a.rs", src).count(TEST_HOME), 1);
}

#[test]
fn a_wiring_file_declares_the_tests_module() {
    let src = "mod a;\n#[cfg(test)]\nmod tests;\n";
    for path in ["src/lib.rs", "src/a/mod.rs"] {
        assert!(Found::of(path, src).is_empty(), "{path}");
    }
}

#[test]
fn a_file_beside_its_module_directory_declares_the_tests_module() {
    let src = "mod b;\n#[cfg(test)]\nmod tests;\n";
    assert!(Found::parent("src/a.rs", src).is_empty());
    assert_eq!(Found::of("src/a.rs", src).lines(TEST_HOME), vec![3]);
    assert_eq!(Found::parent("src/main.rs", src).lines(TEST_HOME), vec![3]);
}

#[test]
fn only_a_module_besides_the_suite_makes_a_parent() {
    let files = [
        "src/a.rs",
        "src/a/b.rs",
        "src/c.rs",
        "src/c/tests.rs",
        "src/c/tests/fills.rs",
        "src/d.rs",
        "src/dd/e.rs",
    ]
    .map(str::to_string)
    .to_vec();
    let package = Package::new("rust/a", "[package]\nname = \"a\"\n", files);
    assert!(package.parent("src/a.rs"));
    assert!(!package.parent("src/c.rs"));
    assert!(!package.parent("src/d.rs"));
    assert!(!package.parent("src/a/b.rs"));
}

#[test]
fn a_binary_root_declares_no_tests_module() {
    let src = "mod a;\n#[cfg(test)]\nmod tests;\nfn main() {}\n";
    for path in ["src/main.rs", "src/bin/tool/main.rs"] {
        assert_eq!(Found::of(path, src).lines(TEST_HOME), vec![3], "{path}");
    }
}

#[test]
fn a_tests_declaration_outside_a_wiring_file_fails() {
    let src = "pub struct A;\n#[cfg(test)]\nmod tests;\n";
    assert_eq!(Found::of("src/a.rs", src).count(TEST_HOME), 1);
    assert_eq!(Found::of("src/bin/tool.rs", src).count(TEST_HOME), 1);
    let nested = "mod a {\n    #[cfg(test)]\n    mod tests;\n}\n";
    assert_eq!(Found::of("src/lib.rs", nested).count(TEST_HOME), 1);
}

#[test]
fn a_test_module_takes_the_name_tests() {
    let cases = [
        "#[cfg(test)]\nmod helpers;\n",
        "#[cfg(test)]\nmod order_test;\n",
        "#[cfg(all(test, feature = \"coin\"))]\nmod coin;\n",
    ];
    for src in cases {
        assert_eq!(Found::of("src/lib.rs", src).count(TEST_HOME), 1, "{src}");
    }
}

#[test]
fn a_test_outside_a_tests_module_fails() {
    let cases = [
        "pub mod a;\n#[test]\nfn t() {}\n",
        "pub mod a;\n#[intg_test]\nasync fn t() {}\n",
        "pub mod a;\n#[rstest]\nfn t() {}\n",
        "pub mod a;\nmod foo {\n#[tokio::test]\nasync fn t() {}\n}\n",
    ];
    for src in cases {
        assert_eq!(Found::of("src/lib.rs", src).count(TEST_HOME), 1, "{src}");
    }
    assert_eq!(Found::of("src/lib.rs", "pub mod a;\n#[test]\nfn t() {}\n").lines(TEST_HOME), vec![3]);
}

#[test]
fn a_test_inside_a_tests_module_is_home() {
    let src = "#[test]\nfn t() {}\n";
    assert!(Found::of("src/a/tests.rs", src).is_empty());
    let inline = "#[cfg(test)]\nmod tests {\n    #[test]\n    fn t() {}\n}\n";
    assert_eq!(Found::of("src/a.rs", inline).count(TEST_HOME), 1);
}

#[test]
fn a_test_in_a_test_confined_file_is_home() {
    let src = "#[test]\nfn t() {}\nmod inner {\n    #[test]\n    fn u() {}\n}\n";
    assert!(Found::confined("src/foo.rs", src).is_empty());
    assert_eq!(Found::of("src/foo.rs", src).count(TEST_HOME), 2);
}

#[test]
fn a_fixture_module_is_no_test_module() {
    let src = format!("#[cfg(any(test, feature = \"{FIXTURE_FEATURE}\"))]\nmod fixtures;\n");
    assert!(Found::of("src/lib.rs", &src).is_empty());
}

#[test]
fn a_test_file_lives_in_a_tests_module() {
    assert_eq!(Found::of("src/order_test.rs", "pub fn f() {}\n").lines(TEST_HOME), vec![1]);
    assert!(Found::of("src/a/tests/order_test.rs", "pub fn f() {}\n").is_empty());
}

#[test]
fn every_cargo_integration_target_fails() {
    for path in ["tests/flow.rs", "tests/flow/main.rs"] {
        assert_eq!(Found::of(path, "fn t() {}\n").lines(TEST_HOME), vec![1], "{path}");
    }
    assert!(Found::of("tests/common/mod.rs", "pub fn f() {}\n").is_empty());
}

#[test]
fn a_tests_module_directory_is_no_cargo_target() {
    assert!(Found::of("src/tests/flow.rs", "fn t() {}\n").is_empty());
}

#[test]
fn everything_inside_a_tests_module_is_free() {
    let src = "mod inner {\n    #[cfg(test)]\n    fn f() {}\n}\n#[cfg(test)]\nmod x {}\nmod y;\n";
    for path in ["src/a/tests.rs", "src/a/tests/fills.rs", "src/tests/mod.rs"] {
        assert!(Found::of(path, src).is_empty(), "{path}");
    }
}

#[test]
fn a_directive_exempts_the_module_below_it() {
    let src = "pub struct A;\n// lint:allow(test-home) the macro needs the module inline\n#[cfg(test)]\nmod tests {}\n";
    assert!(Found::of("src/a.rs", src).is_empty());
    let bare = "pub struct A;\n// lint:allow(test-home)\n#[cfg(test)]\nmod tests {}\n";
    assert_eq!(Found::of("src/a.rs", bare).count(TEST_HOME), 1);
}

#[test]
fn a_directive_on_the_first_line_exempts_a_test_file() {
    let src = "// lint:allow(test-home) a generator writes this file\npub fn f() {}\n";
    assert!(Found::of("src/order_test.rs", src).is_empty());
}
