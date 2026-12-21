use std::collections::HashSet;
use std::ops::Range;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::{Diff, LintsError, shape};

pub type Target = (String, Option<Vec<Range<usize>>>);

/// A manifest is no source file, but `test-harness` reads one a diff touches.
const PATHSPECS: &[&str] = &["*.rs", "*.ts", "*.tsx", "*.mts", "Cargo.toml", "*/Cargo.toml"];

/// A rule that does not apply under a path. `crates/client` is Leptos: a file
/// holds the component and the types it renders, and `view!` fills a props
/// struct field by field. `free-function` skips `benches`, where
/// `criterion_group!` takes a path to a bare `fn`; it does not skip the Leptos
/// crate, where only `#[component]` itself is exempt.
const SCOPED_OUT: &[(&str, &[&str])] = &[
    (shape::ONE_TYPE_PER_FILE, &["crates/client"]),
    (shape::PUB_FIELD, &["crates/client"]),
    (shape::FREE_FUNCTION, &["benches"]),
];

/// The checkout the linter reads, and the layout it knows about.
pub struct Repo {
    root: PathBuf,
}

impl Repo {
    pub fn open() -> Result<Self, LintsError> {
        Ok(Self {
            root: PathBuf::from(Self::git(None, &["rev-parse", "--show-toplevel"])?.trim()),
        })
    }

    #[must_use]
    pub fn root(&self) -> &Path {
        &self.root
    }

    pub fn changed_files(&self, base: Option<&str>) -> Result<Vec<Target>, LintsError> {
        let base = self.resolve_base(base)?;
        let merge_base = Self::git(Some(self.root()), &["merge-base", &base, "HEAD"])
            .map(|out| out.trim().to_string())
            .unwrap_or(base);
        let mut diff_args = vec![
            "diff",
            merge_base.as_str(),
            "--unified=0",
            "--no-color",
            "--diff-filter=ACMR",
            "--",
        ];
        diff_args.extend(PATHSPECS);
        let diff = Self::git(Some(self.root()), &diff_args)?;
        let created = self.created_files(&merge_base)?;
        let mut targets = Self::merge_targets(Diff::parse(&diff).files(), &created);
        let mut untracked_args = vec!["ls-files", "--others", "--exclude-standard", "--"];
        untracked_args.extend(PATHSPECS);
        let untracked = Self::git(Some(self.root()), &untracked_args)?;
        targets.extend(untracked.lines().map(|path| (path.to_string(), None)));
        Ok(targets)
    }

    /// A path the PR created: added, copied, or renamed into place. A rename
    /// carries a file to a new name, and the PR answers for what arrives there —
    /// promoting `foo.rs` to `foo/mod.rs` is how logic reaches a wiring file.
    fn created_files(&self, merge_base: &str) -> Result<HashSet<String>, LintsError> {
        let mut args = vec![
            "diff",
            merge_base,
            "--name-only",
            "--no-color",
            "--diff-filter=ACR",
            "--",
        ];
        args.extend(PATHSPECS);
        Ok(Self::git(Some(self.root()), &args)?
            .lines()
            .map(str::to_string)
            .collect())
    }

    /// A rename with no edit produces no hunk, so the diff alone never names the
    /// file. Every created path is a target, whether or not an edit rode along.
    pub(crate) fn merge_targets(parsed: Vec<(String, Vec<Range<usize>>)>, created: &HashSet<String>) -> Vec<Target> {
        let mut targets = parsed
            .into_iter()
            .map(|(path, ranges)| if created.contains(&path) { (path, None) } else { (path, Some(ranges)) })
            .collect::<Vec<Target>>();
        let mut moved = created
            .iter()
            .filter(|path| !targets.iter().any(|(seen, _)| seen == *path))
            .collect::<Vec<&String>>();
        moved.sort();
        targets.extend(moved.into_iter().map(|path| (path.clone(), None)));
        targets
    }

    fn resolve_base(&self, requested: Option<&str>) -> Result<String, LintsError> {
        if let Some(base) = requested {
            return Ok(base.to_string());
        }
        for candidate in ["origin/main", "main"] {
            if Self::git(Some(self.root()), &["rev-parse", "--verify", "--quiet", &format!("{candidate}^{{commit}}")])
                .is_ok()
            {
                return Ok(candidate.to_string());
            }
        }
        Err(LintsError::NoBase)
    }

    pub fn tracked_files(&self) -> Result<Vec<String>, LintsError> {
        let mut args = vec!["ls-files", "--"];
        args.extend(PATHSPECS);
        Ok(Self::git(Some(self.root()), &args)?
            .lines()
            .map(str::to_string)
            .collect())
    }

    #[must_use]
    pub fn excluded(path: &str) -> bool {
        path.contains("/generated/")
            || path.starts_with("target/")
            || path.contains("/target/")
            || path.contains("node_modules/")
            || path.starts_with("docs/")
            || path.starts_with("dist/")
            || path.starts_with(".claude/")
    }

    #[must_use]
    pub fn scoped_out(rule: &str, path: &str) -> bool {
        SCOPED_OUT
            .iter()
            .filter(|(scoped, _)| *scoped == rule)
            .flat_map(|(_, prefixes)| prefixes.iter())
            .any(|prefix| path == *prefix || path.starts_with(&format!("{prefix}/")))
    }

    fn git(root: Option<&Path>, args: &[&str]) -> Result<String, LintsError> {
        let mut command = Command::new("git");
        if let Some(root) = root {
            command.arg("-C").arg(root);
        }
        command.args(args);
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
        Ok(String::from_utf8_lossy(&output.stdout).into_owned())
    }
}
