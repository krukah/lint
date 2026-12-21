use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::process::Command;

use super::{Harness, Manifest, Package};
use crate::{LintsError, Violation};

/// Every Cargo package in the repository, deepest directory first, so the
/// first package that holds a path is the one that owns it.
pub struct Packages(Vec<Package>);

impl Packages {
    #[must_use]
    pub fn new(mut packages: Vec<Package>) -> Self {
        packages.sort_by_key(|package| std::cmp::Reverse(package.dir().len()));
        Self(packages)
    }

    /// Reads every manifest git tracks or would track, and hands each Rust
    /// file to the package that owns it.
    pub fn load(root: &Path) -> Result<Self, LintsError> {
        let manifests = Self::listed(root, &["Cargo.toml", "*/Cargo.toml"])?
            .into_iter()
            .filter_map(|path| std::fs::read_to_string(root.join(&path)).ok().map(|src| (path, src)))
            .filter(|(_, src)| Manifest::parse(src).table("package").is_some())
            .map(|(path, src)| (Self::dir_of(&path).to_string(), src))
            .collect::<Vec<_>>();
        let shells = Self::new(
            manifests
                .iter()
                .map(|(dir, src)| Package::new(dir, src, Vec::new()))
                .collect(),
        );
        let sources = Self::listed(root, &["*.rs"])?;
        let owned = sources.iter().filter_map(|path| shells.locate(path)).fold(
            HashMap::<&str, Vec<String>>::new(),
            |mut owned, (owner, relative)| {
                owned.entry(owner.dir()).or_default().push(relative.to_string());
                owned
            },
        );
        Ok(Self::new(
            shells
                .0
                .iter()
                .map(|shell| {
                    Package::new(
                        shell.dir(),
                        shell.manifest().src(),
                        owned.get(shell.dir()).cloned().unwrap_or_default(),
                    )
                })
                .collect(),
        ))
    }

    #[must_use]
    pub fn locate<'path>(&self, path: &'path str) -> Option<(&Package, &'path str)> {
        self.0
            .iter()
            .find_map(|package| package.relative(path).map(|relative| (package, relative)))
    }

    /// `test-harness` over every package, or over the packages that own one
    /// of `touched`. Each finding names the package's manifest.
    #[must_use]
    pub fn harness(&self, root: &Path, touched: Option<&[String]>) -> Vec<(String, Violation)> {
        self.chosen(touched)
            .into_iter()
            .flat_map(|package| Self::judge(root, package))
            .collect()
    }

    /// Every file, from the repository root, that only a test-confined module
    /// declares, in every package or in the packages that own one of `touched`.
    #[must_use]
    pub fn confined(&self, root: &Path, touched: Option<&[String]>) -> HashSet<String> {
        self.chosen(touched)
            .into_iter()
            .flat_map(|package| Self::confined_in(root, package))
            .collect()
    }

    fn chosen(&self, touched: Option<&[String]>) -> Vec<&Package> {
        let owners = touched.map(|paths| {
            paths
                .iter()
                .filter_map(|path| self.locate(path))
                .map(|(package, _)| package.dir())
                .collect::<HashSet<_>>()
        });
        self.0
            .iter()
            .filter(|package| owners.as_ref().is_none_or(|owners| owners.contains(package.dir())))
            .collect()
    }

    fn judge(root: &Path, package: &Package) -> Vec<(String, Violation)> {
        let dir = root.join(package.dir());
        let read = |relative: &str| std::fs::read_to_string(dir.join(relative)).ok();
        Harness::new(package, &read)
            .check()
            .into_iter()
            .map(|violation| (package.manifest_path(), violation))
            .collect()
    }

    fn confined_in(root: &Path, package: &Package) -> Vec<String> {
        let dir = root.join(package.dir());
        let read = |relative: &str| std::fs::read_to_string(dir.join(relative)).ok();
        package
            .confined(&read)
            .iter()
            .map(|relative| package.full_path(relative))
            .collect()
    }

    fn dir_of(path: &str) -> &str {
        path.rsplit_once('/').map_or("", |(dir, _)| dir)
    }

    fn listed(root: &Path, pathspecs: &[&str]) -> Result<Vec<String>, LintsError> {
        let mut command = Command::new("git");
        command
            .arg("-C")
            .arg(root)
            .args(["ls-files", "--cached", "--others", "--exclude-standard", "--"])
            .args(pathspecs);
        let output = match command.output() {
            Ok(output) => output,
            Err(source) => {
                return Err(LintsError::CommandSpawnFailed {
                    command: Box::new(command),
                    source,
                });
            }
        };
        if !output.status.success() {
            return Err(LintsError::CommandFailed {
                command: Box::new(command),
                output,
            });
        }
        Ok(String::from_utf8_lossy(&output.stdout)
            .lines()
            .filter(|path| !path.contains("/target/"))
            .map(str::to_string)
            .collect())
    }
}
