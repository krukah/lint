use std::collections::HashSet;
use std::path::Path;

use super::{Manifest, ModTree};

/// A Cargo package: the directory that holds its manifest, the manifest, and
/// every Rust file it owns, each as a path from that directory.
pub struct Package {
    dir: String,
    manifest: Manifest,
    files: Vec<String>,
}

impl Package {
    /// `dir` is the path from the repository root; the root itself is `""`.
    #[must_use]
    pub fn new(dir: &str, manifest: &str, files: Vec<String>) -> Self {
        Self {
            dir: dir.to_string(),
            manifest: Manifest::parse(manifest),
            files,
        }
    }

    #[must_use]
    pub fn dir(&self) -> &str {
        &self.dir
    }

    #[must_use]
    pub fn manifest(&self) -> &Manifest {
        &self.manifest
    }

    #[must_use]
    pub fn manifest_path(&self) -> String {
        self.full_path("Cargo.toml")
    }

    #[must_use]
    pub fn files(&self) -> &[String] {
        &self.files
    }

    #[must_use]
    pub fn name(&self) -> &str {
        self.manifest()
            .table("package")
            .and_then(|package| package.get("name"))
            .unwrap_or_default()
    }

    #[must_use]
    pub fn has(&self, relative: &str) -> bool {
        self.files().iter().any(|file| file == relative)
    }

    /// Whether `foo.rs` has a `foo/` directory that holds a module besides
    /// the `tests` suite.
    #[must_use]
    pub fn parent(&self, relative: &str) -> bool {
        let Some(stem) = relative.strip_suffix(".rs") else {
            return false;
        };
        self.files()
            .iter()
            .filter_map(|file| file.strip_prefix(stem)?.strip_prefix('/'))
            .any(|inner| inner != "tests.rs" && !inner.starts_with("tests/"))
    }

    /// Every file Cargo builds as a crate root: a target path the manifest
    /// names, or a file Cargo finds by itself.
    #[must_use]
    pub fn roots(&self) -> Vec<String> {
        let declared = ["lib", "bin", "bench", "test", "example"]
            .into_iter()
            .flat_map(|name| self.manifest().tables(name))
            .filter_map(|table| table.get("path"))
            .map(|path| path.trim_start_matches("./").to_string());
        let found = self.files().iter().filter(|file| Self::root(file)).cloned();
        declared.chain(found).collect()
    }

    /// Every file that only a test-confined module declares. `read` takes a
    /// path from the package directory.
    pub fn confined(&self, read: &dyn Fn(&str) -> Option<String>) -> HashSet<String> {
        ModTree::new(self, read).confined(self.roots())
    }

    /// The path below this package's directory, when it sits there.
    #[must_use]
    pub fn relative<'path>(&self, path: &'path str) -> Option<&'path str> {
        if self.dir().is_empty() {
            return Some(path);
        }
        path.strip_prefix(self.dir()).and_then(|rest| rest.strip_prefix('/'))
    }

    /// The path from the repository root.
    #[must_use]
    pub fn full_path(&self, relative: &str) -> String {
        if self.dir().is_empty() {
            relative.to_string()
        } else {
            format!("{}/{relative}", self.dir())
        }
    }

    fn root(file: &str) -> bool {
        match file.split('/').collect::<Vec<_>>().as_slice() {
            ["src", "lib.rs" | "main.rs"] | ["src", "bin", _, "main.rs"] => true,
            ["src", "bin", file] | ["benches" | "examples", file] => {
                Path::new(file).extension().is_some_and(|ext| ext == "rs")
            }
            _ => false,
        }
    }
}
