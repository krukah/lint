use std::ops::Range;

use tree_sitter::Node;

use crate::{Language, Violation};

pub const IMPL_ASSERTION_HOME: &str = "impl-assertion-home";

const MESSAGE: &str =
    "Trait-relation assertions live in the crate's `src/impls.rs`, one grid per crate. Move this assertion there";

const ASSERTIONS: &[&str] = &[
    "assert_impl_all",
    "assert_impl_any",
    "assert_impl_one",
    "assert_not_impl_all",
    "assert_not_impl_any",
];

/// The one file per crate that holds every trait-relation assertion.
const HOME: &str = "src/impls.rs";

/// Repo-relative directory prefixes whose Rust files the rule judges. Empty, so the rule
/// is inert until a repo lists its crates.
pub const ASSERTION_ROOTS: &[&str] = &[];

impl Language {
    /// Flags each trait-relation assertion under `ASSERTION_ROOTS`.
    #[must_use]
    pub fn impl_assertion_home(self, path: &str, src: &str, changed: Option<&[Range<usize>]>) -> Vec<Violation> {
        self.impl_assertion_home_in(ASSERTION_ROOTS, path, src, changed)
    }

    /// Flags each trait-relation assertion outside `src/impls.rs` whose line `changed` holds,
    /// in a file under one of `roots`. `None` judges the file.
    pub fn impl_assertion_home_in(
        self,
        roots: &[&str],
        path: &str,
        src: &str,
        changed: Option<&[Range<usize>]>,
    ) -> Vec<Violation> {
        let rooted = roots.iter().any(|root| path.starts_with(root));
        if self != Self::Rust || !rooted || Self::assertion_home(path) {
            return Vec::new();
        }
        let Some(tree) = self.parse(src) else {
            return Vec::new();
        };
        let mut found = Vec::new();
        let mut cursor = tree.root_node().walk();
        let mut stack = vec![tree.root_node()];
        while let Some(node) = stack.pop() {
            if Self::asserts_impl(node, src) && Self::assertion_added(node, changed) {
                found.push(Violation::new(
                    node.start_position().row + 1,
                    node.end_position().row + 1,
                    IMPL_ASSERTION_HOME,
                    MESSAGE.to_string(),
                ));
            }
            stack.extend(node.children(&mut cursor));
        }
        found.sort_by_key(Violation::line);
        found
    }

    /// A crate's `src/impls.rs`, whether the crate sits in a subdirectory or at the root.
    fn assertion_home(path: &str) -> bool {
        path == HOME
            || path
                .strip_suffix(HOME)
                .is_some_and(|crate_dir| crate_dir.ends_with('/'))
    }

    fn asserts_impl(node: Node, src: &str) -> bool {
        match node.kind() {
            "macro_invocation" => node
                .child_by_field_name("macro")
                .and_then(|name| name.utf8_text(src.as_bytes()).ok())
                .and_then(|name| name.rsplit("::").next())
                .is_some_and(|last| ASSERTIONS.contains(&last)),
            "identifier" => Self::assertion_tokens(node, src),
            _ => false,
        }
    }

    /// The same call as raw tokens, inside the body of another macro such as `cfg_if!`.
    fn assertion_tokens(node: Node, src: &str) -> bool {
        let in_tokens = node.parent().is_some_and(|parent| parent.kind() == "token_tree");
        let called = node.next_sibling().is_some_and(|next| next.kind() == "!");
        in_tokens
            && called
            && node
                .utf8_text(src.as_bytes())
                .is_ok_and(|name| ASSERTIONS.contains(&name))
    }

    fn assertion_added(node: Node, changed: Option<&[Range<usize>]>) -> bool {
        let line = node.start_position().row + 1;
        changed.is_none_or(|ranges| ranges.iter().any(|range| range.contains(&line)))
    }
}
