use std::iter::successors;
use std::ops::Range;

use tree_sitter::Node;

use crate::{Directive, Language, Violation};

pub const STRINGLY_ERROR: &str = "stringly-error";

/// The language's two string types, as the syntax tree names them. Every other string type
/// (`&'a str`, `Arc<str>`, `Cow<str>`, `Vec<String>`) is built from one of these.
const STRINGLY: [(&str, &str); 2] = [("type_identifier", "String"), ("primitive_type", "str")];

impl Language {
    /// Judges every variant of an enum that derives `Error`. With `changed`, only a variant on a
    /// changed line, so a PR answers for the variants it writes and not the ones it found.
    #[must_use]
    pub fn stringly_error(self, src: &str, changed: Option<&[Range<usize>]>) -> Vec<Violation> {
        if self != Self::Rust {
            return Vec::new();
        }
        let Some(tree) = self.parse(src) else {
            return Vec::new();
        };
        let mut found = Vec::new();
        let mut cursor = tree.root_node().walk();
        let mut stack = vec![tree.root_node()];
        while let Some(node) = stack.pop() {
            if node.kind() == "enum_item" && Self::derives_error(node, src) {
                found.extend(Self::stringly_variants(node, src, changed));
            }
            stack.extend(node.children(&mut cursor));
        }
        found
    }

    fn derives_error(item: Node, src: &str) -> bool {
        Self::above(item)
            .filter(|above| above.kind() == "attribute_item")
            .filter_map(|above| above.utf8_text(src.as_bytes()).ok())
            .any(|attribute| {
                attribute.contains("derive")
                    && attribute
                        .split(|c: char| !c.is_alphanumeric() && c != ':' && c != '_')
                        .any(|word| word == "Error" || word.ends_with("::Error"))
            })
    }

    fn stringly_variants(item: Node, src: &str, changed: Option<&[Range<usize>]>) -> Vec<Violation> {
        let name = Self::text_of(item.child_by_field_name("name"), src);
        let Some(body) = item.child_by_field_name("body") else {
            return Vec::new();
        };
        let mut cursor = body.walk();
        body.named_children(&mut cursor)
            .filter(|variant| variant.kind() == "enum_variant")
            .filter(|variant| Self::touched(*variant, changed))
            .filter(|variant| Self::carries_a_string(*variant, src))
            .filter(|variant| !Self::allowed(*variant, item, src))
            .map(|variant| {
                Violation::new(
                    variant.start_position().row + 1,
                    variant.end_position().row + 1,
                    STRINGLY_ERROR,
                    format!(
                        "`{name}::{}` carries a message string. Carry the typed value the message was built from, or give each case its own variant",
                        Self::text_of(variant.child_by_field_name("name"), src)
                    ),
                )
            })
            .collect()
    }

    fn carries_a_string(variant: Node, src: &str) -> bool {
        let Some(fields) = variant.child_by_field_name("body") else {
            return false;
        };
        let mut cursor = fields.walk();
        fields
            .named_children(&mut cursor)
            .filter_map(|field| match field.kind() {
                "field_declaration" => field.child_by_field_name("type"),
                "line_comment" | "block_comment" | "attribute_item" => None,
                _ => Some(field),
            })
            .any(|ty| Self::names_a_string(ty, src))
    }

    /// Walks the type's own nodes, so a path segment such as the `str` in
    /// `std::str::Utf8Error` is an identifier and never matches.
    fn names_a_string(ty: Node, src: &str) -> bool {
        let mut cursor = ty.walk();
        let mut stack = vec![ty];
        while let Some(node) = stack.pop() {
            let text = node.utf8_text(src.as_bytes()).unwrap_or_default();
            if STRINGLY.contains(&(node.kind(), text)) {
                return true;
            }
            stack.extend(node.children(&mut cursor));
        }
        false
    }

    fn touched(variant: Node, changed: Option<&[Range<usize>]>) -> bool {
        let (start, end) = (variant.start_position().row + 1, variant.end_position().row + 1);
        changed.is_none_or(|ranges| ranges.iter().any(|r| r.start <= end && start < r.end))
    }

    /// A directive above the variant, or above its enum, exempts it.
    fn allowed(variant: Node, item: Node, src: &str) -> bool {
        [variant, item].into_iter().any(|node| {
            Self::above(node)
                .filter(|above| matches!(above.kind(), "line_comment" | "block_comment"))
                .filter_map(|above| above.utf8_text(src.as_bytes()).ok())
                .any(|text| Directive::grants(text.trim(), STRINGLY_ERROR))
        })
    }

    fn above(node: Node) -> impl Iterator<Item = Node> {
        successors(node.prev_sibling(), Node::prev_sibling)
            .take_while(|above| matches!(above.kind(), "attribute_item" | "line_comment" | "block_comment"))
    }

    fn text_of<'src>(node: Option<Node>, src: &'src str) -> &'src str {
        node.and_then(|node| node.utf8_text(src.as_bytes()).ok()).unwrap_or("?")
    }
}
