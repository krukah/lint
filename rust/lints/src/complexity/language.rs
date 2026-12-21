use std::ops::Range;

use super::Unit;
use super::branch::Branch;
use crate::{Language, Violation};

pub const MAX_COMPLEXITY: usize = 15;

pub const RULE: &str = "branch-complexity";

const RUST_UNITS: &[&str] = &["function_item", "closure_expression"];

const TS_UNITS: &[&str] = &[
    "function_declaration",
    "generator_function_declaration",
    "function_expression",
    "generator_function",
    "arrow_function",
    "method_definition",
];

impl Language {
    /// Scores every unit in `src`, reporting only the ones a diff reaches.
    /// Pass `None` to score the whole file.
    pub fn complexity(self, src: &str, changed: Option<&[Range<usize>]>) -> Vec<Violation> {
        self.units(src)
            .into_iter()
            .filter(Unit::over_limit)
            .filter(|unit| unit.touched(changed))
            .map(Violation::from)
            .collect()
    }

    pub fn units(self, src: &str) -> Vec<Unit> {
        self.parse(src)
            .map(|tree| Branch::new(tree.root_node(), src, self).units())
            .map(Unit::by_line)
            .unwrap_or_default()
    }

    pub(super) fn unit_kinds(self) -> &'static [&'static str] {
        match self {
            Self::Rust => RUST_UNITS,
            Self::TypeScript | Self::Tsx => TS_UNITS,
        }
    }
}
