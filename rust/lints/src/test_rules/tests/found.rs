use crate::Violation;
use crate::test_rules::TestFile;

/// What one source file breaks, judged from its path inside its package.
pub(super) struct Found(Vec<Violation>);

impl Found {
    pub(super) fn of(relative: &str, src: &str) -> Self {
        Self(TestFile::new(relative, src, false).check())
    }

    /// A file that only a test-confined module declares.
    pub(super) fn confined(relative: &str, src: &str) -> Self {
        Self(TestFile::new(relative, src, true).check())
    }

    /// A `foo.rs` whose `foo/` holds a module besides the suite.
    pub(super) fn parent(relative: &str, src: &str) -> Self {
        Self(TestFile::new(relative, src, false).parent(true).check())
    }

    pub(super) fn count(&self, rule: &str) -> usize {
        self.lines(rule).len()
    }

    pub(super) fn lines(&self, rule: &str) -> Vec<usize> {
        self.of_rule(rule).map(Violation::line).collect()
    }

    pub(super) fn messages(&self, rule: &str) -> Vec<String> {
        self.of_rule(rule).map(Violation::message).map(str::to_string).collect()
    }

    fn of_rule<'found>(&'found self, rule: &'found str) -> impl Iterator<Item = &'found Violation> {
        let Self(found) = self;
        found.iter().filter(move |violation| violation.rule() == rule)
    }

    pub(super) fn is_empty(&self) -> bool {
        let Self(found) = self;
        found.is_empty()
    }
}
