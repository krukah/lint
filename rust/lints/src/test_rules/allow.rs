use std::collections::HashSet;

use crate::Directive;

/// Reads `lint:allow(<rule>) <reason>` out of comment lines. A directive
/// covers the construct below it, across the comments and attributes between.
pub(super) struct Allow<'src> {
    lines: Vec<&'src str>,
    marker: &'static str,
    skipped: HashSet<usize>,
}

impl<'src> Allow<'src> {
    /// `//` comments. The lines an attribute holds may sit between a directive
    /// and its item.
    pub(super) fn rust(src: &'src str, attributes: &[(usize, usize)]) -> Self {
        Self {
            lines: src.lines().collect(),
            marker: "//",
            skipped: attributes.iter().flat_map(|&(start, end)| start..=end).collect(),
        }
    }

    pub(super) fn toml(src: &'src str) -> Self {
        Self {
            lines: src.lines().collect(),
            marker: "#",
            skipped: HashSet::new(),
        }
    }

    fn lines(&self) -> &[&'src str] {
        &self.lines
    }

    fn marker(&self) -> &'static str {
        self.marker
    }

    fn skipped(&self) -> &HashSet<usize> {
        &self.skipped
    }

    /// A directive in the comments directly above `line`, or in the comment
    /// block that opens the file.
    pub(super) fn grants(&self, line: usize, rule: &str) -> bool {
        self.above(line, rule) || self.file(rule)
    }

    fn above(&self, line: usize, rule: &str) -> bool {
        (1..line)
            .rev()
            .take_while(|row| self.skipped().contains(row) || self.comment(*row))
            .any(|row| self.directive(row, rule))
    }

    fn file(&self, rule: &str) -> bool {
        (1..=self.lines().len())
            .take_while(|row| self.comment(*row))
            .any(|row| self.directive(row, rule))
    }

    fn directive(&self, row: usize, rule: &str) -> bool {
        self.comment(row) && Directive::grants(self.text(row).trim_start_matches(self.marker()), rule)
    }

    fn comment(&self, row: usize) -> bool {
        self.text(row).starts_with(self.marker())
    }

    fn text(&self, row: usize) -> &'src str {
        self.lines().get(row - 1).copied().map_or("", str::trim)
    }
}
