use std::ops::Range;

use tree_sitter::Node;

use super::RULE;
use crate::Violation;

/// One place in the source that names an open-set `anyhow` error: a
/// signature, a type, a macro call, or a context call. A nested finding never
/// merges with its enclosing one, so each site answers for itself.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Finding {
    line: usize,
    end_line: usize,
    message: &'static str,
}

impl From<Finding> for Violation {
    fn from(finding: Finding) -> Self {
        Self::new(finding.line(), finding.end_line(), RULE, finding.message().to_string())
    }
}

impl Finding {
    pub(super) fn new(node: Node<'_>, message: &'static str) -> Self {
        Self {
            line: node.start_position().row + 1,
            end_line: node.end_position().row + 1,
            message,
        }
    }

    fn line(&self) -> usize {
        self.line
    }

    fn end_line(&self) -> usize {
        self.end_line
    }

    fn message(&self) -> &'static str {
        self.message
    }

    /// A diff that reaches no line of this finding leaves it alone. Existing
    /// call sites stay silent until someone edits them.
    pub(super) fn touched(&self, changed: Option<&[Range<usize>]>) -> bool {
        changed.is_none_or(|ranges| ranges.iter().any(|range| self.overlaps(range)))
    }

    fn overlaps(&self, range: &Range<usize>) -> bool {
        range.start <= self.end_line() && self.line() < range.end
    }
}
