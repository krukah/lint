use std::collections::HashSet;
use std::path::Path;

use super::{FILE_RULES, Packages, TEST_HARNESS, TestFile};
use crate::{Language, LintsError, Violation};

/// The test-layout rules one run asks for, and the packages they read. A run
/// that asks for none loads nothing.
pub struct TestLayout {
    packages: Option<Packages>,
    confined: HashSet<String>,
    files: bool,
    harness: bool,
}

impl TestLayout {
    /// `touched` names the paths a diff reaches; `None` reads every package.
    pub fn load<F>(root: &Path, wanted: F, touched: Option<&[String]>) -> Result<Self, LintsError>
    where
        F: Fn(&str) -> bool,
    {
        let files = FILE_RULES.iter().any(|rule| wanted(rule));
        let harness = wanted(TEST_HARNESS);
        let packages = (files || harness).then(|| Packages::load(root)).transpose()?;
        let confined = packages
            .as_ref()
            .filter(|_| files)
            .map(|packages| packages.confined(root, touched))
            .unwrap_or_default();
        Ok(Self {
            packages,
            confined,
            files,
            harness,
        })
    }

    fn packages(&self) -> Option<&Packages> {
        self.packages.as_ref()
    }

    fn confined(&self) -> &HashSet<String> {
        &self.confined
    }

    fn wants_files(&self) -> bool {
        self.files
    }

    fn wants_harness(&self) -> bool {
        self.harness
    }

    /// `test-home`, `test-cfg` and `test-ignore` on one file the run reads.
    #[must_use]
    pub fn file(&self, path: &str, src: &str) -> Vec<Violation> {
        self.packages()
            .filter(|_| self.wants_files() && Language::for_path(path) == Some(Language::Rust))
            .and_then(|packages| packages.locate(path))
            .map(|(package, relative)| {
                TestFile::new(relative, src, self.confined().contains(path))
                    .parent(package.parent(relative))
                    .check()
            })
            .unwrap_or_default()
    }

    /// `test-harness` on every package, or on the packages that own one of
    /// `touched`, a manifest included.
    #[must_use]
    pub fn harness(&self, root: &Path, touched: Option<&[String]>) -> Vec<(String, Violation)> {
        self.packages()
            .filter(|_| self.wants_harness())
            .map(|packages| packages.harness(root, touched))
            .unwrap_or_default()
    }
}
