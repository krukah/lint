use std::ops::Range;

use tree_sitter::Node;

use crate::{Block, Directive, Language, Violation};

pub const HAPPY_PATH_LOG: &str = "happy-path-log";

const MESSAGE: &str = "An INFO log on the happy path adds no signal. Record a metric or a span attribute instead, or keep an audit line with `// lint:allow(happy-path-log) <reason>`";

const INFO_MACROS: &[&str] = &["info", "tracing::info", "log::info"];

const INFO_MACRO_ROOTS: &[&str] = &["tracing", "log"];

/// Macros that take the level as their first token, as in `flog!(info, ..)`.
const LEVELED_MACROS: &[&str] = &["flog"];

/// Attributes that emit a line at INFO, as `#[stopwatch]` emits its timing.
const INFO_ATTRIBUTES: &[&str] = &["stopwatch"];

const INFO_METHODS: &[&str] = &["log", "info"];

/// Path prefixes whose TypeScript the rule judges. The empty prefix judges every path.
const TS_ROOTS: &[&str] = &[""];

const TS_SKIPPED_SUFFIXES: &[&str] = &[".spec.ts", ".test.ts", ".fixture.ts"];

const TS_SKIPPED_DIRS: &[&str] = &["scripts"];

impl Language {
    /// Flags each INFO emit whose first line `changed` holds. `None` judges the whole file.
    pub fn happy_path_log(self, path: &str, src: &str, changed: Option<&[Range<usize>]>) -> Vec<Violation> {
        if !self.logs_at(path) {
            return Vec::new();
        }
        let Some(tree) = self.parse(src) else {
            return Vec::new();
        };
        let lines = src.lines().collect::<Vec<_>>();
        let mut found = Vec::new();
        let mut cursor = tree.root_node().walk();
        let mut stack = vec![tree.root_node()];
        while let Some(node) = stack.pop() {
            if self.emits_info(node, src) && Self::log_added(node, changed) && !Self::log_allowed(node, &lines) {
                found.push(Violation::new(
                    node.start_position().row + 1,
                    node.end_position().row + 1,
                    HAPPY_PATH_LOG,
                    MESSAGE.to_string(),
                ));
            }
            stack.extend(node.children(&mut cursor));
        }
        found.sort_by_key(Violation::line);
        found
    }

    fn logs_at(self, path: &str) -> bool {
        let (dirs, file) = path.rsplit_once('/').unwrap_or(("", path));
        let mut parts = dirs.split('/');
        match self {
            Self::Rust => {
                file != "tests.rs"
                    && !file.ends_with("_test.rs")
                    && !parts.any(|part| part == "tests" || part == "benches")
            }
            Self::TypeScript | Self::Tsx => {
                TS_ROOTS.iter().any(|root| path.starts_with(root))
                    && !TS_SKIPPED_SUFFIXES.iter().any(|end| path.ends_with(end))
                    && !parts.any(|part| TS_SKIPPED_DIRS.contains(&part))
            }
        }
    }

    fn emits_info(self, node: Node, src: &str) -> bool {
        match self {
            Self::Rust => Self::rust_info(node, src) && !Block::in_test_scope(node, src),
            Self::TypeScript | Self::Tsx => Self::ts_info(node, src),
        }
    }

    fn rust_info(node: Node, src: &str) -> bool {
        match node.kind() {
            "macro_invocation" => Self::info_macro(node, src),
            "attribute_item" => Self::names_info_attribute(Self::log_text(node, src)),
            "identifier" => Self::info_tokens(node, src),
            _ => false,
        }
    }

    /// `info!(..)`, `tracing::info!(..)`, `log::info!(..)`, and a leveled macro led by `info`.
    fn info_macro(node: Node, src: &str) -> bool {
        let Some(name) = node.child_by_field_name("macro") else {
            return false;
        };
        let name = Self::log_text(name, src).trim_start_matches("::");
        let arguments = Self::log_children(node).find(|child| child.kind() == "token_tree");
        INFO_MACROS.contains(&name) || (Self::names_leveled(name) && Self::leads_with_info(arguments, src))
    }

    /// The same emits as raw tokens, inside the body of another macro such as `tokio::select!`.
    fn info_tokens(node: Node, src: &str) -> bool {
        let in_tokens = node.parent().is_some_and(|parent| parent.kind() == "token_tree");
        let bang = node.next_sibling().filter(|next| next.kind() == "!");
        let (Some(bang), true) = (bang, in_tokens) else {
            return false;
        };
        match Self::log_text(node, src) {
            "info" => Self::info_rooted(node, src),
            name if LEVELED_MACROS.contains(&name) => Self::leads_with_info(bang.next_sibling(), src),
            _ => false,
        }
    }

    fn info_rooted(node: Node, src: &str) -> bool {
        node.prev_sibling()
            .filter(|previous| previous.kind() == "::")
            .is_none_or(|path| {
                path.prev_sibling()
                    .is_some_and(|root| INFO_MACRO_ROOTS.contains(&Self::log_text(root, src)))
            })
    }

    fn names_leveled(name: &str) -> bool {
        name.rsplit("::")
            .next()
            .is_some_and(|last| LEVELED_MACROS.contains(&last))
    }

    fn leads_with_info(arguments: Option<Node>, src: &str) -> bool {
        arguments
            .filter(|tree| tree.kind() == "token_tree")
            .and_then(|tree| tree.named_child(0))
            .is_some_and(|first| first.kind() == "identifier" && Self::log_text(first, src) == "info")
    }

    fn names_info_attribute(attribute: &str) -> bool {
        let path = attribute
            .trim_start_matches("#[")
            .trim_end_matches(']')
            .split('(')
            .next()
            .unwrap_or_default()
            .trim();
        path.rsplit("::")
            .next()
            .is_some_and(|last| INFO_ATTRIBUTES.contains(&last))
    }

    /// `logger.log(..)`, `this.logger.info(..)`, `Logger.log(..)`, and `console.log(..)`.
    fn ts_info(node: Node, src: &str) -> bool {
        let callee = node
            .child_by_field_name("function")
            .filter(|callee| node.kind() == "call_expression" && callee.kind() == "member_expression");
        let Some(callee) = callee else {
            return false;
        };
        let method = callee
            .child_by_field_name("property")
            .map(|property| Self::log_text(property, src));
        let owner = callee
            .child_by_field_name("object")
            .map(|object| Self::log_text(object, src));
        method.is_some_and(|method| INFO_METHODS.contains(&method)) && owner.is_some_and(Self::names_logger)
    }

    fn names_logger(owner: &str) -> bool {
        let name = owner
            .rsplit('.')
            .next()
            .unwrap_or(owner)
            .trim_end_matches('?')
            .to_ascii_lowercase();
        name == "console" || name == "log" || name.ends_with("logger")
    }

    fn log_added(node: Node, changed: Option<&[Range<usize>]>) -> bool {
        let line = node.start_position().row + 1;
        changed.is_none_or(|ranges| ranges.iter().any(|range| range.contains(&line)))
    }

    /// A directive, with its reason, in the comments and attributes directly above the emit exempts it.
    fn log_allowed(node: Node, lines: &[&str]) -> bool {
        lines[..node.start_position().row.min(lines.len())]
            .iter()
            .rev()
            .copied()
            .map(str::trim)
            .take_while(|line| line.starts_with("//") || line.starts_with("#["))
            .any(|line| Directive::grants(line, HAPPY_PATH_LOG))
    }

    fn log_children(node: Node) -> impl Iterator<Item = Node> {
        (0..node.child_count()).filter_map(move |index| node.child(index))
    }

    fn log_text<'src>(node: Node, src: &'src str) -> &'src str {
        node.utf8_text(src.as_bytes()).unwrap_or_default()
    }
}
