use std::path::Path;

use crate::{Language, Violation};

/// The rules that judge every tracked Rust file, touched or not: today, no trait-relation
/// assertion outside `src/impls.rs`.
pub struct WholeRepo;

/// The extension of a Rust source file.
const RUST: &str = ".rs";

impl WholeRepo {
    /// Reads each path under `root` and judges it.
    #[must_use]
    pub fn read(root: &Path, paths: &[String]) -> Vec<(String, Violation)> {
        Self::scan(paths.iter().filter(|path| path.ends_with(RUST)).filter_map(|path| {
            std::fs::read_to_string(root.join(path))
                .ok()
                .map(|src| (path.clone(), src))
        }))
    }

    /// Judges each `(path, source)` pair whole.
    pub fn scan(files: impl Iterator<Item = (String, String)>) -> Vec<(String, Violation)> {
        let rust = Language::Rust;
        files
            .filter(|(path, _)| path.ends_with(RUST))
            .flat_map(|(path, src)| {
                rust.impl_assertion_home(&path, &src, None)
                    .into_iter()
                    .map(|violation| (path.clone(), violation))
                    .collect::<Vec<_>>()
            })
            .collect()
    }
}
