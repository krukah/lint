use std::iter::from_fn;

use tree_sitter::Node;

/// The file-level `anyhow` signals every node in a scan shares, since each
/// one reads the whole file rather than one AST position.
#[derive(Clone, Copy)]
pub(super) struct Imports {
    /// A `use anyhow;` or `use anyhow::…;` declaration.
    anyhow: bool,
    /// Anyhow's `Result` named in a `use anyhow::…;` declaration, bare or braced.
    result: bool,
    /// The word `anyhow` appears anywhere in the file.
    mentioned: bool,
}

impl Imports {
    /// Reads every `use` declaration from the tree, however rustfmt wrapped
    /// it. `mentioned` is the floor for "could this file call anyhow's
    /// `.context`": the trait reaches a call site only through an import or
    /// a qualified spelling, so a file that never writes the word cannot.
    pub(super) fn of(root: Node<'_>, src: &str) -> Self {
        let arguments = Self::use_declarations(root)
            .filter_map(|declaration| declaration.child_by_field_name("argument"))
            .collect::<Vec<_>>();
        Self {
            anyhow: arguments.iter().any(|argument| Self::names_anyhow(*argument, src)),
            result: arguments
                .iter()
                .any(|argument| Self::names_anyhow_result(*argument, src)),
            mentioned: src.contains("anyhow"),
        }
    }

    pub(super) fn anyhow(self) -> bool {
        self.anyhow
    }

    pub(super) fn result(self) -> bool {
        self.result
    }

    pub(super) fn mentioned(self) -> bool {
        self.mentioned
    }

    fn use_declarations(root: Node<'_>) -> impl Iterator<Item = Node<'_>> {
        let mut stack = vec![root];
        from_fn(move || {
            while let Some(node) = stack.pop() {
                stack.extend(
                    (0..node.named_child_count())
                        .rev()
                        .filter_map(|index| node.named_child(index)),
                );
                if node.kind() == "use_declaration" {
                    return Some(node);
                }
            }
            None
        })
    }

    /// `use anyhow;`, `use anyhow::X;`, `use anyhow::X as Y;`, or `use anyhow::{…};`.
    fn names_anyhow(argument: Node<'_>, src: &str) -> bool {
        let text = Self::text(argument, src);
        text == "anyhow" || text.starts_with("anyhow::")
    }

    /// `use anyhow::Result;`, or `Result` as one name in `use anyhow::{…};`.
    /// An alias (`Result as R`) leaves the bare name free for another type.
    fn names_anyhow_result(argument: Node<'_>, src: &str) -> bool {
        match argument.kind() {
            "scoped_identifier" => Self::text(argument, src) == "anyhow::Result",
            "scoped_use_list" => {
                argument
                    .child_by_field_name("path")
                    .is_some_and(|path| Self::text(path, src) == "anyhow")
                    && argument
                        .child_by_field_name("list")
                        .is_some_and(|list| Self::lists_result(list, src))
            }
            _ => false,
        }
    }

    fn lists_result(list: Node<'_>, src: &str) -> bool {
        (0..list.named_child_count())
            .filter_map(|index| list.named_child(index))
            .any(|name| name.kind() == "identifier" && Self::text(name, src) == "Result")
    }

    fn text<'src>(node: Node<'_>, src: &'src str) -> &'src str {
        node.utf8_text(src.as_bytes()).unwrap_or_default()
    }
}
