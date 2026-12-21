use std::iter::successors;

use tree_sitter::Node;

use crate::{Directive, Language, Violation};

pub const SEALED_SIGNATURE: &str = "sealed-signature";

/// Repo-relative files, or directory prefixes ending in `/`, whose public signatures stay
/// free of std collections. Empty, so the rule is inert until a repo seals a module.
pub const SEALED_PATHS: &[&str] = &[];

const COLLECTIONS: &[&str] = &[
    "Vec",
    "VecDeque",
    "BTreeMap",
    "BTreeSet",
    "HashMap",
    "HashSet",
    "DashMap",
    "DashSet",
    "BinaryHeap",
    "LinkedList",
];

/// Modules whose iterator types (`btree_set::Iter`, `vec::IntoIter`) name a collection.
const COLLECTION_MODULES: &[&str] = &[
    "vec",
    "vec_deque",
    "btree_map",
    "btree_set",
    "hash_map",
    "hash_set",
    "dashmap",
    "binary_heap",
    "linked_list",
];

impl Language {
    /// Judges every public signature in a file under `SEALED_PATHS`.
    #[must_use]
    pub fn sealed_signature(self, path: &str, src: &str) -> Vec<Violation> {
        self.sealed_signature_in(SEALED_PATHS, path, src)
    }

    /// Judges every `pub fn` and `pub type` in a file that `sealed` names, whether or not the
    /// diff touched the line, so a sealed module stays sealed.
    pub fn sealed_signature_in(self, sealed: &[&str], path: &str, src: &str) -> Vec<Violation> {
        if self != Self::Rust || !sealed.iter().any(|entry| Self::sealed_covers(entry, path)) {
            return Vec::new();
        }
        let Some(tree) = self.parse(src) else {
            return Vec::new();
        };
        let mut found = Vec::new();
        let mut cursor = tree.root_node().walk();
        let mut stack = vec![tree.root_node()];
        while let Some(node) = stack.pop() {
            let parts = Self::sealed_parts(node);
            let names = parts.iter().any(|part| Self::sealed_names_collection(*part, src));
            if names && Self::sealed_is_public(node, src) && !Self::sealed_allowed(node, src) {
                found.push(Violation::new(
                    node.start_position().row + 1,
                    node.end_position().row + 1,
                    SEALED_SIGNATURE,
                    "A sealed module's public signature names a std collection. Expose a verb or an opaque iterator, or waive with `// lint:allow(sealed-signature) <reason>`".to_string(),
                ));
            }
            stack.extend(node.children(&mut cursor));
        }
        found.sort_by_key(Violation::line);
        found
    }

    /// The signature parts of a fn, a trait method, or an alias: parameters, return type,
    /// generics, and `where` clause.
    fn sealed_parts(node: Node) -> Vec<Node> {
        let fields: &[&str] = match node.kind() {
            "function_item" | "function_signature_item" => &["type_parameters", "parameters", "return_type"],
            "type_item" => &["type_parameters", "type"],
            _ => return Vec::new(),
        };
        let mut cursor = node.walk();
        let clauses = node
            .children(&mut cursor)
            .filter(|child| child.kind() == "where_clause")
            .collect::<Vec<_>>();
        fields
            .iter()
            .filter_map(|field| node.child_by_field_name(field))
            .chain(clauses)
            .collect()
    }

    /// An entry ending in `/` is a directory prefix; any other entry names one file.
    fn sealed_covers(entry: &str, path: &str) -> bool {
        if entry.ends_with('/') { path.starts_with(entry) } else { path == entry }
    }

    /// A trait method, default body or not, is as public as its trait.
    fn sealed_is_public(item: Node, src: &str) -> bool {
        let owner = item.parent().and_then(|list| list.parent());
        match owner {
            Some(owner) if owner.kind() == "trait_item" => Self::sealed_pub(owner, src),
            _ => Self::sealed_pub(item, src),
        }
    }

    fn sealed_pub(item: Node, src: &str) -> bool {
        let mut cursor = item.walk();
        item.children(&mut cursor)
            .filter(|child| child.kind() == "visibility_modifier")
            .any(|child| child.utf8_text(src.as_bytes()) == Ok("pub"))
    }

    /// A type name, or the module segment of a scoped iterator path, names a collection.
    fn sealed_names_collection(part: Node, src: &str) -> bool {
        let mut cursor = part.walk();
        let mut stack = vec![part];
        while let Some(node) = stack.pop() {
            let text = node.utf8_text(src.as_bytes()).unwrap_or_default();
            if node.kind() == "type_identifier" && COLLECTIONS.contains(&text) {
                return true;
            }
            if node.kind() == "scoped_type_identifier"
                && let Some(path) = node.child_by_field_name("path")
            {
                let module = path.utf8_text(src.as_bytes()).unwrap_or_default();
                if COLLECTION_MODULES.contains(&module.rsplit("::").next().unwrap_or_default()) {
                    return true;
                }
            }
            stack.extend(node.children(&mut cursor));
        }
        false
    }

    fn sealed_allowed(item: Node, src: &str) -> bool {
        successors(item.prev_sibling(), Node::prev_sibling)
            .take_while(|above| matches!(above.kind(), "attribute_item" | "line_comment" | "block_comment"))
            .filter(|above| matches!(above.kind(), "line_comment" | "block_comment"))
            .filter_map(|above| above.utf8_text(src.as_bytes()).ok())
            .any(|text| Directive::grants(text.trim(), SEALED_SIGNATURE))
    }
}
