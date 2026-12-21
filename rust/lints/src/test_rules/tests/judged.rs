use std::collections::HashMap;

use crate::Violation;
use crate::test_rules::{Harness, Package};

/// What `test-harness` finds in one package, built from a manifest and its
/// files.
pub(super) struct Judged(Vec<Violation>);

impl Judged {
    pub(super) fn of(manifest: &str, files: &[(&str, &str)]) -> Self {
        let sources = files
            .iter()
            .map(|(path, src)| (path.to_string(), src.to_string()))
            .collect::<HashMap<_, _>>();
        let package = Package::new("rust/a", manifest, sources.keys().cloned().collect());
        let read = |path: &str| sources.get(path).cloned();
        Self(Harness::new(&package, &read).check())
    }

    pub(super) fn lines(&self) -> Vec<usize> {
        let Self(found) = self;
        found.iter().map(Violation::line).collect()
    }

    pub(super) fn is_empty(&self) -> bool {
        let Self(found) = self;
        found.is_empty()
    }
}
