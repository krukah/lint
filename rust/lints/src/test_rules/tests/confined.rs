use std::collections::{HashMap, HashSet};

use crate::test_rules::Package;

const FILES: &[(&str, &str)] = &[
    ("src/lib.rs", "#[cfg(test)]\nmod fixtures;\nmod a;\n"),
    ("src/fixtures.rs", "mod deep;\n"),
    ("src/fixtures/deep.rs", ""),
    ("src/a.rs", "#[cfg(test)]\nmod b {\n    mod c;\n}\nmod open;\n"),
    ("src/a/b/c.rs", ""),
    ("src/a/open.rs", ""),
    ("src/main.rs", "#[path = \"fixtures/deep.rs\"]\nmod shared;\n"),
];

#[test]
fn a_file_only_a_test_module_declares_is_confined() {
    let sources = FILES
        .iter()
        .map(|(path, src)| (path.to_string(), src.to_string()))
        .collect::<HashMap<_, _>>();
    let package = Package::new("rust/a", "[package]\nname = \"a\"\n", sources.keys().cloned().collect());
    let read = |path: &str| sources.get(path).cloned();
    let expected = ["src/fixtures.rs", "src/a/b/c.rs"]
        .into_iter()
        .map(str::to_string)
        .collect::<HashSet<_>>();
    assert_eq!(package.confined(&read), expected);
}
