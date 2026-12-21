use std::ops::Range;

use super::Imports;
use super::Scan;
use crate::{Language, Violation};

pub const RULE: &str = "anyhow-typed-error";

impl Language {
    /// Flags open-set `anyhow` typing in a signature, a type, an expression
    /// path, a macro call, or a context call. With `changed`, only a finding
    /// on a changed line.
    pub fn anyhow_typed_error(self, src: &str, changed: Option<&[Range<usize>]>) -> Vec<Violation> {
        if self != Self::Rust {
            return Vec::new();
        }
        let Some(tree) = self.parse(src) else {
            return Vec::new();
        };
        let root = tree.root_node();
        Scan::new(root, src, Imports::of(root, src))
            .findings()
            .into_iter()
            .filter(|finding| finding.touched(changed))
            .map(Into::into)
            .collect()
    }
}
