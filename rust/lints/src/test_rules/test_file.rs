use std::path::Path;

use syn::visit::Visit;

use super::{Allow, TEST_HOME, TestCode, Walk};
use crate::Violation;

/// Where a test that needs a live service belongs, as a finding names it.
const SERVICE_HOME: &str = "a dedicated service-test crate";

/// The test layout of one Rust source file, judged from its path inside its
/// package and from its syntax.
pub struct TestFile<'src> {
    relative: &'src str,
    src: &'src str,
    confined: bool,
    parent: bool,
}

impl<'src> TestFile<'src> {
    /// `relative` is the file's path from its package root, so `src/a.rs`
    /// and `tests/b.rs` tell a module from a cargo integration test.
    /// `confined` marks a file that only a test-confined module declares.
    #[must_use]
    pub fn new(relative: &'src str, src: &'src str, confined: bool) -> Self {
        Self {
            relative,
            src,
            confined,
            parent: false,
        }
    }

    /// Marks a `foo.rs` whose `foo/` holds a module besides the suite. That
    /// makes `foo.rs` the wiring file of the `foo` directory module.
    #[must_use]
    pub fn parent(self, parent: bool) -> Self {
        Self { parent, ..self }
    }

    #[must_use]
    pub fn check(&self) -> Vec<Violation> {
        let Ok(file) = syn::parse_file(self.src()) else {
            return self.placement().into_iter().collect();
        };
        let test = self.confined() || TestCode::in_tests(self.relative());
        let mut walk = Walk::new(self.src(), self.wiring(), test);
        walk.visit_file(&file);
        let allow = Allow::rust(self.src(), walk.attributes());
        self.placement()
            .into_iter()
            .chain(walk.found().iter().cloned())
            .filter(|violation| !allow.grants(violation.line(), violation.rule()))
            .collect()
    }

    fn relative(&self) -> &'src str {
        self.relative
    }

    fn src(&self) -> &'src str {
        self.src
    }

    fn confined(&self) -> bool {
        self.confined
    }

    fn is_parent(&self) -> bool {
        self.parent
    }

    /// A `*_test.rs` file outside a `tests` module, or a target in cargo's
    /// own `tests/` directory.
    fn placement(&self) -> Option<Violation> {
        let message = if self.integration() {
            format!(
                "`{}` is a cargo integration-test target. Move a pure test into the `tests` module of the crate it tests, and a service test into {SERVICE_HOME}",
                self.relative()
            )
        } else if self.relative().ends_with("_test.rs") && !TestCode::in_tests(self.relative()) {
            format!(
                "`{}` is a test file outside a `tests` module. Move its tests into the folder's `tests` module",
                self.name()
            )
        } else {
            return None;
        };
        Some(Violation::new(1, 1, TEST_HOME, message))
    }

    /// Cargo builds `tests/a.rs` and `tests/a/main.rs` as test targets. Every
    /// other file under `tests/` is a module of one.
    fn integration(&self) -> bool {
        match self.relative().split('/').collect::<Vec<_>>().as_slice() {
            ["tests", file] => Path::new(file).extension().is_some_and(|ext| ext == "rs"),
            ["tests", _, "main.rs"] => true,
            _ => false,
        }
    }

    fn wiring(&self) -> bool {
        match self.name() {
            "lib.rs" | "mod.rs" => true,
            "main.rs" => false,
            _ => self.is_parent(),
        }
    }

    fn name(&self) -> &'src str {
        self.relative().rsplit('/').next().unwrap_or_default()
    }
}
