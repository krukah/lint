use std::path::Path;

use super::{Allow, ModTree, Package, TEST_HARNESS, Table};
use crate::Violation;

/// Whether a package builds a test harness exactly where it has tests: a
/// library sets `test = false` when it has none, every binary sets it, and
/// every library sets `doctest = false`.
pub struct Harness<'pkg> {
    package: &'pkg Package,
    read: &'pkg dyn Fn(&str) -> Option<String>,
}

impl<'pkg> Harness<'pkg> {
    /// `read` takes a path from the package directory and returns the file.
    pub fn new(package: &'pkg Package, read: &'pkg dyn Fn(&str) -> Option<String>) -> Self {
        Self { package, read }
    }

    fn package(&self) -> &'pkg Package {
        self.package
    }

    fn read(&self) -> &'pkg dyn Fn(&str) -> Option<String> {
        self.read
    }

    #[must_use]
    pub fn check(&self) -> Vec<Violation> {
        let allow = Allow::toml(self.package().manifest().src());
        self.library()
            .into_iter()
            .chain(self.binaries())
            .filter(|violation| !allow.grants(violation.line(), TEST_HARNESS))
            .collect()
    }

    fn library(&self) -> Vec<Violation> {
        let Some(root) = self.lib_root() else {
            return Vec::new();
        };
        let lib = self.package().manifest().table("lib");
        let line = lib.map_or_else(|| self.package_line(), Table::line);
        let test = lib.and_then(|lib| lib.flag("test"));
        let doctest = lib.and_then(|lib| lib.flag("doctest"));
        let tests = ModTree::new(self.package(), self.read()).has_tests(&root);
        let name = self.package().name();
        let harness = match (tests, test) {
            (false, Some(false)) | (true, None | Some(true)) => None,
            (false, _) => Some(Self::violation(
                line,
                format!(
                    "library `{name}` has no tests in its lib tree but builds a test harness. Set `test = false` under `[lib]`"
                ),
            )),
            (true, Some(false)) => Some(Self::violation(
                lib.and_then(|lib| lib.key_line("test")).unwrap_or(line),
                format!(
                    "library `{name}` sets `test = false`, so the tests in its lib tree never run. Remove `test = false`"
                ),
            )),
        };
        let doctests = (doctest != Some(false)).then(|| {
            Self::violation(line, format!(
                "library `{name}` runs doctests. Set `doctest = false` under `[lib]`, and test behavior in its `tests` module"
            ))
        });
        harness.into_iter().chain(doctests).collect()
    }

    fn binaries(&self) -> Vec<Violation> {
        let declared = self
            .package()
            .manifest()
            .tables("bin")
            .filter(|bin| bin.flag("test") != Some(false))
            .map(|bin| {
                Self::violation(
                    bin.line(),
                    format!(
                        "binary `{}` builds a test harness. Set `test = false` under its `[[bin]]`",
                        bin.get("name").unwrap_or_default()
                    ),
                )
            });
        let implicit = self.implicit_binaries().into_iter().map(|path| {
            Self::violation(self.package_line(), format!(
                "`{path}` is an implicit binary, and it builds a test harness. Declare it under `[[bin]]` with `test = false`"
            ))
        });
        declared.chain(implicit).collect()
    }

    /// Every binary Cargo finds by itself that no `[[bin]]` names.
    fn implicit_binaries(&self) -> Vec<&'pkg str> {
        let autobins = self
            .package()
            .manifest()
            .table("package")
            .and_then(|package| package.flag("autobins"));
        if autobins == Some(false) {
            return Vec::new();
        }
        let declared = self
            .package()
            .manifest()
            .tables("bin")
            .filter_map(|bin| self.bin_path(bin))
            .collect::<Vec<_>>();
        self.package()
            .files()
            .iter()
            .map(String::as_str)
            .filter(|file| Self::discovered(file))
            .filter(|file| !declared.iter().any(|path| path == file))
            .collect()
    }

    fn discovered(file: &str) -> bool {
        match file.split('/').collect::<Vec<_>>().as_slice() {
            ["src", "main.rs"] | ["src", "bin", _, "main.rs"] => true,
            ["src", "bin", stem] => Path::new(stem).extension().is_some_and(|ext| ext == "rs"),
            _ => false,
        }
    }

    /// The file a `[[bin]]` builds: its `path`, or the file Cargo infers
    /// from its `name`.
    fn bin_path(&self, bin: &Table) -> Option<String> {
        if let Some(path) = bin.get("path") {
            return Some(path.trim_start_matches("./").to_string());
        }
        let name = bin.get("name")?;
        let main = (name == self.package().name()).then(|| "src/main.rs".to_string());
        main.into_iter()
            .chain([format!("src/bin/{name}.rs"), format!("src/bin/{name}/main.rs")])
            .find(|path| self.package().has(path))
    }

    fn lib_root(&self) -> Option<String> {
        match self.package().manifest().table("lib") {
            Some(lib) => Some(
                lib.get("path")
                    .unwrap_or("src/lib.rs")
                    .trim_start_matches("./")
                    .to_string(),
            ),
            None => self.package().has("src/lib.rs").then(|| "src/lib.rs".to_string()),
        }
    }

    fn package_line(&self) -> usize {
        self.package().manifest().table("package").map_or(1, Table::line)
    }

    fn violation(line: usize, message: String) -> Violation {
        Violation::new(line, line, TEST_HARNESS, message)
    }
}
