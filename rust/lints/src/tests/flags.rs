use clap::Parser;

use crate::*;

#[test]
fn selected_respects_path_boundaries() {
    let prefixes = vec!["crates".to_string(), "crates/lints/".to_string()];
    assert!(Args::selected("crates/deuce/src/card.rs", &prefixes));
    assert!(Args::selected("crates", &prefixes));
    assert!(Args::selected("crates/lints/src/lib.rs", &prefixes));
    assert!(!Args::selected("crates-old/a.rs", &prefixes));
    assert!(Args::selected("anything/else.rs", &[]));
}

#[test]
fn every_rule_gates_and_only_narrows_the_run() {
    let plain = Args::parse_from(["lints"]);
    RULES.iter().for_each(|rule| assert!(plain.reports(rule), "{rule}"));
    let only = Args::parse_from(["lints", "--only", "test-home"]);
    assert!(only.reports("test-home"));
    assert!(!only.reports("long-comment"));
}
