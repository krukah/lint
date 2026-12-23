use std::collections::HashSet;
use std::ops::Range;

use crate::{Block, Directive, Entry, Language, MAX_DOC_CODE_RATIO, MIN_RATIO_CODE_LINES, Violation};

impl Language {
    pub fn lint_source(self, src: &str) -> Vec<Violation> {
        self.lint_source_ranges(src, None)
    }

    pub fn lint_source_ranges(self, src: &str, changed: Option<&[Range<usize>]>) -> Vec<Violation> {
        self.lint_file("", src, changed)
    }

    pub fn lint_file(self, path: &str, src: &str, changed: Option<&[Range<usize>]>) -> Vec<Violation> {
        let mut violations = self.lint_blocks(src, changed);
        violations.extend(self.complexity(src, changed));
        violations.extend(self.shape(path, src));
        violations.extend(self.stringly_error(src, changed));
        violations.extend(self.anyhow_typed_error(src, changed));
        violations.extend(self.sealed_signature(path, src));
        violations.extend(self.blank_line(src));
        violations.extend(Entry::check(path, src));
        violations.extend(self.check_doc_code_ratio(src));
        violations.extend(self.happy_path_log(path, src, changed));
        violations.sort_by_key(|v| (v.line(), v.rule()));
        violations
    }

    fn lint_blocks(self, src: &str, changed: Option<&[Range<usize>]>) -> Vec<Violation> {
        let blocks = Block::collect(src, self);
        let directives = blocks.iter().map(Directive::parse).collect::<Vec<Option<Directive>>>();
        let mut violations = Vec::new();
        for (index, block) in blocks.iter().enumerate() {
            if let Some(ranges) = changed {
                let touched = ranges
                    .iter()
                    .any(|Range { start, end }| *start <= block.end_line() && block.start_line() < *end);
                if !touched {
                    continue;
                }
            }
            let carried = Block::carried_allows(index, &blocks, &directives);
            block.check(directives[index].as_ref(), &carried, self, &mut violations);
        }
        violations
    }

    fn check_doc_code_ratio(self, src: &str) -> Option<Violation> {
        let blocks = Block::collect(src, self);
        if blocks.iter().any(|block| block.allows_rule("doc-code-ratio")) {
            return None;
        }
        let doc = blocks
            .iter()
            .filter(|block| block.doc() && !block.member_doc())
            .map(|block| block.content().iter().filter(|line| !line.trim().is_empty()).count())
            .sum::<usize>();
        let covered = blocks
            .into_iter()
            .filter(Block::own_line)
            .flat_map(|block| block.start_line()..=block.end_line())
            .collect::<HashSet<_>>();
        let code = src
            .lines()
            .enumerate()
            .filter(|(index, line)| !line.trim().is_empty() && !covered.contains(&(index + 1)))
            .count();
        if code < MIN_RATIO_CODE_LINES {
            return None;
        }
        #[allow(clippy::cast_precision_loss)] // line counts sit far below 2^52
        let ratio = doc as f64 / code as f64;
        (ratio > MAX_DOC_CODE_RATIO).then(|| Violation::new(1, 1, "doc-code-ratio", format!(
                "{doc} doc lines to {code} code lines ({ratio:.2}); the maximum is {MAX_DOC_CODE_RATIO:.2}. Cut prose that restates a signature"
            )))
    }
}
