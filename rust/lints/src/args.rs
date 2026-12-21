use std::collections::HashSet;

use clap::Parser;
use clap::builder::PossibleValuesParser;

use crate::{OPT_IN_RULES, RULES};

#[derive(Parser)]
#[command(name = "lints", about = "Diff-scoped house-style linter for Rust and TypeScript")]
pub struct Args {
    /// Base ref to diff against; the merge base with HEAD is used.
    /// Defaults to origin/main, then main.
    #[arg(long)]
    base: Option<String>,

    /// Lint whole files instead of only diff-touched comment blocks
    #[arg(long)]
    all: bool,

    /// Also enforce a rule that is off by default
    #[arg(long = "enable", value_name = "RULE", value_parser = PossibleValuesParser::new(RULES))]
    enable: Vec<String>,

    /// Report only these rules
    #[arg(long = "only", value_name = "RULE", value_parser = PossibleValuesParser::new(RULES))]
    only: Vec<String>,

    /// Report every function's branch complexity instead of linting
    #[arg(long)]
    census: bool,

    /// Restrict linting to these path prefixes
    paths: Vec<String>,
}

impl Args {
    #[must_use]
    pub fn base(&self) -> Option<&str> {
        self.base.as_deref()
    }

    #[must_use]
    pub fn all(&self) -> bool {
        self.all
    }

    #[must_use]
    pub fn enable(&self) -> &[String] {
        &self.enable
    }

    #[must_use]
    pub fn only(&self) -> &[String] {
        &self.only
    }

    #[must_use]
    pub fn census(&self) -> bool {
        self.census
    }

    #[must_use]
    pub fn paths(&self) -> &[String] {
        &self.paths
    }

    #[must_use]
    pub fn selected(path: &str, prefixes: &[String]) -> bool {
        prefixes.is_empty()
            || prefixes.iter().any(|prefix| {
                let prefix = prefix.trim_end_matches('/');
                path == prefix || path.starts_with(&format!("{prefix}/"))
            })
    }

    #[must_use]
    pub fn enforced(rule: &str, enabled: &HashSet<&str>) -> bool {
        !OPT_IN_RULES.contains(&rule) || enabled.contains(rule)
    }

    /// Whether this run reports `rule`: `--only` admits it, and it gates or
    /// `--enable` or `--only` names it.
    pub fn reports(&self, rule: &str) -> bool {
        let enabled = self
            .enable()
            .iter()
            .chain(self.only())
            .map(String::as_str)
            .collect::<HashSet<&str>>();
        (self.only().is_empty() || self.only().iter().any(|only| only == rule)) && Self::enforced(rule, &enabled)
    }
}
