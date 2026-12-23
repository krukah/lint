use std::iter::successors;

use tree_sitter::{Node, Point};

use crate::{Directive, Language, Place, Violation};

pub const BLANK_LINE: &str = "blank-line";

/// The nearest of these around a blank line decides it: a `block` is a function
/// body, and the rest lay out items or hold text a formatter must not touch.
const SCOPES: &[&str] = &[
    "block",
    "declaration_list",
    "source_file",
    "token_tree",
    "macro_definition",
    "string_literal",
    "raw_string_literal",
    "line_comment",
    "block_comment",
];

const BLOCKS: &[&str] = &[
    "function_item",
    "impl_item",
    "trait_item",
    "struct_item",
    "enum_item",
    "union_item",
    "mod_item",
];

impl Language {
    /// Judges every function body and every pair of neighbouring items in the file.
    pub fn blank_line(self, src: &str) -> Vec<Violation> {
        if self != Self::Rust || Directive::heads(src, BLANK_LINE) {
            return Vec::new();
        }
        self.parse(src)
            .map(|tree| {
                Self::blank_inside(tree.root_node(), src)
                    .into_iter()
                    .chain(Self::blank_missing(tree.root_node(), src))
                    .collect()
            })
            .unwrap_or_default()
    }

    fn blank_inside(root: Node, src: &str) -> Vec<Violation> {
        src.lines()
            .enumerate()
            .filter(|(_, line)| line.trim().is_empty())
            .filter_map(|(row, _)| Self::blank_scope(root, row).map(|body| (row, body)))
            .filter(|(row, body)| !Self::blank_separates(*body, *row) && !Self::blank_allowed(*body, src))
            .map(|(row, _)| {
                Violation::new(
                    row + 1,
                    row + 1,
                    BLANK_LINE,
                    "A blank line inside a function body. Cuddle the statements, or split the function".to_string(),
                )
            })
            .collect()
    }

    /// The function body whose own statements surround this row, if one does.
    fn blank_scope(root: Node, row: usize) -> Option<Node> {
        let start = Point::new(row, 0);
        successors(root.descendant_for_point_range(start, start), Node::parent)
            .find(|node| SCOPES.contains(&node.kind()))
            .filter(|node| node.kind() == "block")
    }

    /// An item declared inside a body is still a block, and a blank line may
    /// set one apart.
    fn blank_separates(body: Node, row: usize) -> bool {
        let mut cursor = body.walk();
        let items = body
            .named_children(&mut cursor)
            .filter(|child| !Self::blank_trivia(*child))
            .collect::<Vec<_>>();
        items
            .windows(2)
            .filter(|pair| pair[0].bottom() < row && row < pair[1].top())
            .any(|pair| pair.iter().any(|item| BLOCKS.contains(&item.kind())))
    }

    fn blank_missing(node: Node, src: &str) -> Vec<Violation> {
        let mut cursor = node.walk();
        let children = node.named_children(&mut cursor).collect::<Vec<_>>();
        let items = children
            .iter()
            .copied()
            .filter(|child| !Self::blank_trivia(*child))
            .collect::<Vec<_>>();
        let laid_out = matches!(node.kind(), "source_file" | "declaration_list");
        items
            .windows(2)
            .filter(|_| laid_out)
            .filter(|pair| Self::blank_required(pair[0], pair[1]))
            .filter(|pair| !Self::blank_between(pair[0], pair[1], src) && !Self::blank_allowed(pair[1], src))
            .map(|pair| {
                Violation::new(
                    pair[1].top() + 1,
                    pair[1].top() + 1,
                    BLANK_LINE,
                    "No blank line above this item. Set every block apart from the one before it".to_string(),
                )
            })
            .chain(children.iter().flat_map(|child| Self::blank_missing(*child, src)))
            .collect()
    }

    /// Signatures and one-line bodies may cuddle; so may a run of associated
    /// types and constants, up to the first function.
    fn blank_required(above: Node, below: Node) -> bool {
        let function = matches!(below.kind(), "function_item" | "function_signature_item");
        let associated = matches!(above.kind(), "type_item" | "associated_type" | "const_item")
            && above.parent().is_some_and(|list| list.kind() == "declaration_list")
            && above
                .parent()
                .and_then(|list| list.parent())
                .is_some_and(|owner| matches!(owner.kind(), "impl_item" | "trait_item"));
        let closed = Self::blank_block(above) && above.top() < above.bottom();
        (closed && (function || Self::blank_block(below))) || (associated && function)
    }

    fn blank_block(item: Node) -> bool {
        BLOCKS.contains(&item.kind())
            && item
                .child_by_field_name("body")
                .is_some_and(|body| body.kind() != "ordered_field_declaration_list")
    }

    fn blank_between(above: Node, below: Node, src: &str) -> bool {
        src.lines()
            .take(below.top())
            .skip(above.bottom() + 1)
            .any(|line| line.trim().is_empty())
    }

    /// A directive above the item, or above any item that holds it.
    fn blank_allowed(node: Node, src: &str) -> bool {
        successors(Some(node), Node::parent)
            .flat_map(|held| {
                successors(held.prev_named_sibling(), Node::prev_named_sibling)
                    .take_while(|above| Self::blank_trivia(*above))
            })
            .filter_map(|above| above.utf8_text(src.as_bytes()).ok())
            .any(|text| Directive::grants(text, BLANK_LINE))
    }

    fn blank_trivia(node: Node) -> bool {
        matches!(node.kind(), "attribute_item" | "inner_attribute_item" | "line_comment" | "block_comment")
    }
}
