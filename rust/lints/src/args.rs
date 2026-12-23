use clap::Parser;
use clap::builder::PossibleValuesParser;

use crate::RULES;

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
    pub fn base(&self) -> Option<&str> {
        self.base.as_deref()
    }

    pub fn all(&self) -> bool {
        self.all
    }

    pub fn only(&self) -> &[String] {
        &self.only
    }

    pub fn census(&self) -> bool {
        self.census
    }

    pub fn paths(&self) -> &[String] {
        &self.paths
    }

    pub fn selected(path: &str, prefixes: &[String]) -> bool {
        prefixes.is_empty()
            || prefixes.iter().any(|prefix| {
                let prefix = prefix.trim_end_matches('/');
                path == prefix || path.starts_with(&format!("{prefix}/"))
            })
    }

    /// Whether this run reports `rule`: every rule, unless `--only` narrows it.
    pub fn reports(&self, rule: &str) -> bool {
        self.only().is_empty() || self.only().iter().any(|only| only == rule)
    }
}
