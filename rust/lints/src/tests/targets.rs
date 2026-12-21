use std::collections::HashSet;

use crate::*;

#[test]
fn a_shape_rule_skips_the_leptos_crate() {
    assert!(Repo::scoped_out("one-type-per-file", "crates/client/src/view.rs"));
    assert!(!Repo::scoped_out("one-type-per-file", "crates/deuce/src/card.rs"));
    assert!(!Repo::scoped_out("long-comment", "crates/client/src/view.rs"));
    assert!(!Repo::scoped_out("free-function", "crates/client/src/view.rs"));
    assert!(Repo::scoped_out("free-function", "benches/benchmarks.rs"));
    assert!(!Repo::scoped_out("one-type-per-file", "crates/clientele/src/a.rs"));
}

#[test]
fn a_renamed_file_answers_as_created() {
    let created = HashSet::from(["a/mod.rs".to_string(), "b/mod.rs".to_string(), "c.rs".to_string()]);
    let parsed = vec![
        ("a/mod.rs".to_string(), Vec::from([1..2, 7..8])),
        ("d.rs".to_string(), Vec::from([3..4, 9..10])),
    ];
    let targets = Repo::merge_targets(parsed, &created);
    let whole = targets
        .iter()
        .map(|(path, ranges)| (path.as_str(), ranges.is_none()))
        .collect::<Vec<(&str, bool)>>();
    assert_eq!(whole, vec![("a/mod.rs", true), ("d.rs", false), ("b/mod.rs", true), ("c.rs", true)]);
}

#[test]
fn a_created_file_is_named_once() {
    let created = HashSet::from(["a.rs".to_string()]);
    let targets = Repo::merge_targets(vec![("a.rs".to_string(), Vec::from([1..2, 7..8]))], &created);
    assert_eq!(targets.len(), 1);
    assert!(targets[0].1.is_none());
}

#[test]
fn a_created_file_answers_for_every_line() {
    let created = HashSet::from(["a.rs".to_string()]);
    let targets = Repo::merge_targets(vec![("a.rs".to_string(), Vec::from([1..2, 7..8]))], &created);
    assert!(targets[0].1.is_none());
}
