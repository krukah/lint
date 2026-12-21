use std::collections::HashSet;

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
fn an_opt_in_rule_gates_nothing() {
    let none = HashSet::new();
    let asked = HashSet::from(["forwarding-closure"]);
    assert!(!Args::enforced("forwarding-closure", &none));
    assert!(Args::enforced("forwarding-closure", &asked));
}

#[test]
fn every_other_rule_gates_every_file_a_pr_touches() {
    let none = HashSet::new();
    RULES
        .iter()
        .filter(|rule| !OPT_IN_RULES.contains(rule))
        .for_each(|rule| assert!(Args::enforced(rule, &none)));
}

#[test]
fn only_narrows_a_run_and_enables_what_it_names() {
    let plain = Args::parse_from(["lints"]);
    assert!(plain.reports("long-comment"));
    assert!(!plain.reports("test-home"));
    let only = Args::parse_from(["lints", "--only", "test-home"]);
    assert!(only.reports("test-home"));
    assert!(!only.reports("long-comment"));
    let enabled = Args::parse_from(["lints", "--enable", "test-home"]);
    assert!(enabled.reports("test-home") && enabled.reports("long-comment"));
}
