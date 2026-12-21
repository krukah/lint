use super::{Item, Scan};
use crate::{Language, Violation};

pub const ONE_TYPE_PER_FILE: &str = "one-type-per-file";
pub const FREE_FUNCTION: &str = "free-function";
pub const PUB_FIELD: &str = "pub-field";
pub const FORWARDING_CLOSURE: &str = "forwarding-closure";
pub const TYPE_HINT: &str = "type-hint";
pub const INLINE_BOUND: &str = "inline-bound";
pub const FIELD_ACCESS: &str = "field-access";

impl Language {
    /// Judges every declaration in the file. A diff that reaches any line of a
    /// file answers for all of it.
    pub fn shape(self, path: &str, src: &str) -> Vec<Violation> {
        self.declarations(path, src).iter().map(Violation::from).collect()
    }

    fn declarations(self, path: &str, src: &str) -> Vec<Item> {
        let stem = Self::stem(path);
        match self {
            Self::Rust => self
                .parse(src)
                .map(|tree| Scan::new(tree.root_node(), src).report(stem))
                .unwrap_or_default(),
            Self::TypeScript | Self::Tsx => Vec::new(),
        }
    }

    fn stem(path: &str) -> &str {
        path.rsplit('/').next().unwrap_or_default().trim_end_matches(".rs")
    }
}
