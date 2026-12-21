use std::iter::successors;

use tree_sitter::Node;

use super::Finding;
use super::Imports;
use super::RULE;
use crate::Directive;

const OPEN_RESULT: &str =
    "names `anyhow::Result<_>`, an open error set. Carry a `thiserror` enum a caller can match on instead";
const OPEN_ERROR_TYPE: &str =
    "names `anyhow::Error`, an open error set. Carry a `thiserror` enum a caller can match on instead";
const OPEN_MACRO: &str = "builds an error through anyhow's open-set macro. Construct a `thiserror` variant instead";
const OPEN_CONTEXT: &str =
    "attaches anyhow context to an open-set error. Carry the detail in a `thiserror` variant instead";

/// A node carrying the source and the file's own `anyhow` imports, which
/// disambiguate a bare `bail!`/`ensure!`/`anyhow!`/`Result<_>` from a crate
/// that defines a lookalike under the same name.
#[derive(Clone, Copy)]
pub(super) struct Scan<'src> {
    node: Node<'src>,
    src: &'src str,
    imports: Imports,
}

impl<'src> Scan<'src> {
    pub(super) fn new(node: Node<'src>, src: &'src str, imports: Imports) -> Self {
        Self { node, src, imports }
    }

    fn node(self) -> Node<'src> {
        self.node
    }

    fn src(self) -> &'src str {
        self.src
    }

    fn imports(self) -> Imports {
        self.imports
    }

    pub(super) fn findings(self) -> Vec<Finding> {
        self.finding()
            .into_iter()
            .chain(self.children().flat_map(Scan::findings))
            .collect()
    }

    fn finding(self) -> Option<Finding> {
        let (node, message) = self.category()?;
        (!self.allowed()).then(|| Finding::new(node, message))
    }

    fn category(self) -> Option<(Node<'src>, &'static str)> {
        match self.kind() {
            "generic_type" => self.open_result(),
            "scoped_type_identifier" | "scoped_identifier" => self.open_error_type(),
            "macro_invocation" => self.open_macro(),
            "call_expression" => self.open_context(),
            _ => None,
        }
    }

    /// `anyhow::Result<_>`, or bare `Result<_>` in a file that imports
    /// anyhow's `Result`, with exactly one generic argument: the implicit
    /// `anyhow::Error` default. A second argument means the caller supplied
    /// their own error type, so the alias is just generic sugar. No argument
    /// at all never parses as this node kind.
    fn open_result(self) -> Option<(Node<'src>, &'static str)> {
        let path = self.field("type")?;
        let args = self.field("type_arguments")?;
        (self.names_anyhow_result(path) && args.node().named_child_count() == 1).then_some((self.node(), OPEN_RESULT))
    }

    fn names_anyhow_result(self, path: Self) -> bool {
        match path.kind() {
            "scoped_type_identifier" => path.text() == "anyhow::Result",
            "type_identifier" => self.imports().result() && path.text() == "Result",
            _ => false,
        }
    }

    /// `anyhow::Error` as a type, or as the head of an expression path such
    /// as `anyhow::Error::from`, whose inner node reads exactly that. A `use`
    /// names the type without typing anything, so it stays silent.
    fn open_error_type(self) -> Option<(Node<'src>, &'static str)> {
        (self.text() == "anyhow::Error" && !self.imported()).then_some((self.node(), OPEN_ERROR_TYPE))
    }

    fn imported(self) -> bool {
        successors(self.node().parent(), Node::parent).any(|node| node.kind() == "use_declaration")
    }

    /// A bare macro name counts only in a file that imports `anyhow`; the
    /// house `ensure!` in `public-api` is a closed-set lookalike several
    /// anyhow-free crates re-export under the same name.
    fn open_macro(self) -> Option<(Node<'src>, &'static str)> {
        let name = self.field("macro")?.text();
        let qualified = matches!(name, "anyhow::anyhow" | "anyhow::bail" | "anyhow::ensure");
        let bare = self.imports().anyhow() && matches!(name, "anyhow" | "bail" | "ensure");
        (qualified || bare).then_some((self.node(), OPEN_MACRO))
    }

    /// Gated on `imports.mentioned` so a same-named, non-anyhow method
    /// (telemetry's own span-building `.context`) stays silent in a file
    /// that never writes `anyhow`. The finding sits on the method name, not
    /// the call's receiver chain, which carries every earlier link.
    fn open_context(self) -> Option<(Node<'src>, &'static str)> {
        if !self.imports().mentioned() {
            return None;
        }
        let function = self.field("function")?;
        if function.kind() != "field_expression" {
            return None;
        }
        let field = function.node().child_by_field_name("field")?;
        let method = self.at(field).text();
        let args = self.field("arguments")?.node().named_child_count();
        (matches!(method, "context" | "with_context") && args >= 1).then_some((field, OPEN_CONTEXT))
    }

    /// A directive above this node or any ancestor exempts it, walking past
    /// an attribute like `#[traced]` to reach a directive sitting above it.
    fn allowed(self) -> bool {
        successors(Some(self.node()), Node::parent).any(|node| {
            Self::above(node)
                .filter(|above| matches!(above.kind(), "line_comment" | "block_comment"))
                .filter_map(|above| above.utf8_text(self.src().as_bytes()).ok())
                .any(|text| Directive::grants(text.trim(), RULE))
        })
    }

    /// The attributes and comments directly before a node, nearest first.
    fn above(node: Node<'src>) -> impl Iterator<Item = Node<'src>> {
        successors(node.prev_sibling(), Node::prev_sibling)
            .take_while(|above| matches!(above.kind(), "attribute_item" | "line_comment" | "block_comment"))
    }

    fn children(self) -> impl Iterator<Item = Self> {
        (0..self.node().named_child_count())
            .filter_map(move |index| self.node().named_child(index))
            .map(move |node| self.at(node))
    }

    fn at(self, node: Node<'src>) -> Self {
        Self::new(node, self.src(), self.imports())
    }

    fn field(self, name: &str) -> Option<Self> {
        self.node().child_by_field_name(name).map(|node| self.at(node))
    }

    fn kind(self) -> &'static str {
        self.node().kind()
    }

    fn text(self) -> &'src str {
        self.node().utf8_text(self.src().as_bytes()).unwrap_or_default()
    }
}
