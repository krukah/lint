use std::fmt;
use std::process::{Command, Output};

/// Why the binary stopped before it could report.
#[derive(thiserror::Error)]
pub enum LintsError {
    #[error("cannot run {command:?}: {source}")]
    CommandSpawnFailed {
        command: Box<Command>,
        #[source]
        source: std::io::Error,
    },
    #[error("{command:?} failed: {}", String::from_utf8_lossy(&.output.stderr).trim())]
    CommandFailed { command: Box<Command>, output: Output },
    #[error("neither origin/main nor main resolves; pass --base <ref>")]
    NoBase,
}

// `fn main` prints a returned error with `Debug`; show the message instead.
impl fmt::Debug for LintsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self, f)
    }
}
