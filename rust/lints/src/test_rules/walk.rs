use std::mem;

use proc_macro2::{LineColumn, Span};
use syn::spanned::Spanned;
use syn::visit::{self, Visit};
use syn::{Attribute, Ident, ImplItem, ImplItemFn, Item, ItemFn, ItemMod, Macro};

use super::{FIXTURE_FEATURE, TEST_CFG, TEST_HOME, TEST_IGNORE, TestCode};
use crate::Violation;

/// The feature a `test-cfg` finding names when it shows how to gate part of
/// a suite.
const SUITE_FEATURE: &str = "slow";

/// One pass over a parsed file. It reports test modules and stray tests, `cfg`
/// predicates that name `test`, and ignored tests, and records attribute lines.
pub(super) struct Walk<'src> {
    lines: Vec<&'src str>,
    wiring: bool,
    test: bool,
    depth: usize,
    found: Vec<Violation>,
    attributes: Vec<(usize, usize)>,
}

impl<'src> Walk<'src> {
    pub(super) fn new(src: &'src str, wiring: bool, test: bool) -> Self {
        Self {
            lines: src.lines().collect(),
            wiring,
            test,
            depth: 0,
            found: Vec::new(),
            attributes: Vec::new(),
        }
    }

    pub(super) fn found(&self) -> &[Violation] {
        &self.found
    }

    /// The line span of every attribute, less a last line it shares with code.
    pub(super) fn attributes(&self) -> &[(usize, usize)] {
        &self.attributes
    }

    fn lines(&self) -> &[&'src str] {
        &self.lines
    }

    fn wiring(&self) -> bool {
        self.wiring
    }

    fn test(&self) -> bool {
        self.test
    }

    fn test_mut(&mut self) -> &mut bool {
        &mut self.test
    }

    fn depth(&self) -> usize {
        self.depth
    }

    fn depth_mut(&mut self) -> &mut usize {
        &mut self.depth
    }

    fn found_mut(&mut self) -> &mut Vec<Violation> {
        &mut self.found
    }

    fn attributes_mut(&mut self) -> &mut Vec<(usize, usize)> {
        &mut self.attributes
    }

    fn home(&mut self, module: &ItemMod) {
        let name = module.ident.to_string();
        let message = match (&module.content, name.as_str()) {
            (Some(_), _) => format!(
                "`{name}` is an inline test module. Move its body to `tests.rs` beside the folder's `mod.rs`, and declare `#[cfg(test)] mod tests;` there"
            ),
            (None, "tests") if self.wiring() && self.depth() == 0 => return self.suite(module),
            (None, "tests") => "`mod tests;` sits outside a `lib.rs` or `mod.rs`. Make this module a directory, and declare its tests at the top of its `mod.rs`. A binary builds no test harness, so move a binary's tests into its library".to_string(),
            (None, _) => format!(
                "`{name}` is a test module not named `tests`. Fold it into the folder's `tests` module, or gate a shared fixture with `#[cfg(any(test, feature = \"{FIXTURE_FEATURE}\"))]`"
            ),
        };
        self.report(module.mod_token.span.start().line, module.span().end().line, TEST_HOME, message);
    }

    /// The one gate a suite takes is a bare `#[cfg(test)]`. A feature gate
    /// goes on a module inside `tests`.
    fn suite(&mut self, module: &ItemMod) {
        let bare = module.attrs.iter().any(TestCode::bare);
        let extra = module
            .attrs
            .iter()
            .find(|attr| attr.path().is_ident("cfg") && !TestCode::bare(attr));
        match extra {
            Some(attr) => self.report(
                attr.pound_token.span.start().line,
                attr.bracket_token.span.close().end().line,
                TEST_CFG,
                format!(
                    "`{}` gates the suite. Declare a bare `#[cfg(test)] mod tests;`, and gate a module inside `tests`, such as `#[cfg(feature = \"{SUITE_FEATURE}\")] mod {SUITE_FEATURE};`",
                    self.source(attr)
                ),
            ),
            None if !bare => self.report(
                module.mod_token.span.start().line,
                module.mod_token.span.start().line,
                TEST_CFG,
                "`mod tests;` lacks `#[cfg(test)]`, so the suite compiles into every build. Declare `#[cfg(test)] mod tests;`".to_string(),
            ),
            None => {}
        }
    }

    fn stray(&mut self, function: &ItemFn) {
        let line = function.sig.ident.span().start().line;
        self.report(
            line,
            line,
            TEST_HOME,
            format!(
                "`{}` is a test outside a `tests` module. Move it into the folder's `tests` module",
                function.sig.ident
            ),
        );
    }

    fn ignored(&mut self, name: &Ident, attr: &Attribute) {
        self.report(
            attr.pound_token.span.start().line,
            attr.bracket_token.span.close().end().line,
            TEST_IGNORE,
            format!(
                "`{name}` is an ignored test, and a test that never runs proves nothing. Fix it, delete it, or move the benchmark out of the suite"
            ),
        );
    }

    fn branched(&mut self, span: Span) {
        let line = span.start().line;
        self.report(
            line,
            line,
            TEST_CFG,
            "`cfg!` branches on `test`. A test build must run the code a release build runs".to_string(),
        );
    }

    fn gated(&mut self, attr: &Attribute) {
        self.report(
            attr.pound_token.span.start().line,
            attr.bracket_token.span.close().end().line,
            TEST_CFG,
            format!(
                "`{}` gates code on `test`, and only `#[cfg(test)] mod tests;` may. Gate a shared fixture with `#[cfg(any(test, feature = \"{FIXTURE_FEATURE}\"))]`, or move the item into `tests`",
                self.source(attr)
            ),
        );
    }

    /// The attribute as written, on one line.
    fn source(&self, attr: &Attribute) -> String {
        let start = attr.pound_token.span.start();
        let end = attr.bracket_token.span.close().end();
        (start.line..=end.line)
            .map(|line| self.piece(line, start, end))
            .collect::<Vec<_>>()
            .join(" ")
            .replace("( ", "(")
            .replace(" )", ")")
    }

    /// The part of one line that falls between two positions.
    fn piece(&self, line: usize, start: LineColumn, end: LineColumn) -> String {
        let text = self.lines().get(line - 1).copied().unwrap_or_default();
        let from = if line == start.line { start.column } else { 0 };
        let to = if line == end.line { end.column } else { text.chars().count() };
        text.chars()
            .skip(from)
            .take(to.saturating_sub(from))
            .collect::<String>()
            .trim()
            .to_string()
    }

    /// Whether code follows `end` on its line, as when an item shares the line
    /// with its attribute.
    fn trailed(&self, end: LineColumn) -> bool {
        let rest = self
            .lines()
            .get(end.line - 1)
            .map(|text| text.chars().skip(end.column).collect::<String>())
            .unwrap_or_default();
        !rest.trim().is_empty() && !rest.trim().starts_with("//")
    }

    fn report(&mut self, start: usize, end: usize, rule: &'static str, message: String) {
        self.found_mut().push(Violation::new(start, end, rule, message));
    }

    /// Everything a closure visits is test code.
    fn confined<F>(&mut self, visit: F)
    where
        F: FnOnce(&mut Self),
    {
        let outer = mem::replace(self.test_mut(), true);
        visit(self);
        *self.test_mut() = outer;
    }

    fn nested<F>(&mut self, visit: F)
    where
        F: FnOnce(&mut Self),
    {
        *self.depth_mut() += 1;
        visit(self);
        *self.depth_mut() -= 1;
    }

    fn item_attrs(item: &Item) -> &[Attribute] {
        match item {
            Item::Const(item) => &item.attrs,
            Item::Enum(item) => &item.attrs,
            Item::ExternCrate(item) => &item.attrs,
            Item::Fn(item) => &item.attrs,
            Item::ForeignMod(item) => &item.attrs,
            Item::Impl(item) => &item.attrs,
            Item::Macro(item) => &item.attrs,
            Item::Mod(item) => &item.attrs,
            Item::Static(item) => &item.attrs,
            Item::Struct(item) => &item.attrs,
            Item::Trait(item) => &item.attrs,
            Item::TraitAlias(item) => &item.attrs,
            Item::Type(item) => &item.attrs,
            Item::Union(item) => &item.attrs,
            Item::Use(item) => &item.attrs,
            _ => &[],
        }
    }

    fn impl_item_attrs(item: &ImplItem) -> &[Attribute] {
        match item {
            ImplItem::Const(item) => &item.attrs,
            ImplItem::Fn(item) => &item.attrs,
            ImplItem::Type(item) => &item.attrs,
            ImplItem::Macro(item) => &item.attrs,
            _ => &[],
        }
    }

    /// A test-confined item answers for its own attributes; its body is test
    /// code.
    fn judge<F>(&mut self, attrs: &[Attribute], visit: F)
    where
        F: FnOnce(&mut Self),
    {
        if self.test() || !TestCode::confines(attrs) {
            return visit(self);
        }
        for attr in attrs {
            self.visit_attribute(attr);
        }
        self.confined(visit);
    }
}

impl<'ast> Visit<'ast> for Walk<'_> {
    fn visit_attribute(&mut self, attr: &'ast Attribute) {
        let start = attr.pound_token.span.start().line;
        let close = attr.bracket_token.span.close().end();
        let end = close.line - usize::from(self.trailed(close));
        self.attributes_mut().push((start, end));
        if !self.test() && TestCode::mentions(attr) && !TestCode::fixture(attr) {
            self.gated(attr);
        }
    }

    fn visit_item(&mut self, item: &'ast Item) {
        match item {
            Item::Mod(_) => visit::visit_item(self, item),
            Item::Fn(function) if !self.test() && function.attrs.iter().any(TestCode::marks) => {
                self.stray(function);
                self.judge(&function.attrs, |walk| visit::visit_item(walk, item));
            }
            _ => self.judge(Self::item_attrs(item), |walk| visit::visit_item(walk, item)),
        }
    }

    fn visit_impl_item(&mut self, item: &'ast ImplItem) {
        self.judge(Self::impl_item_attrs(item), |walk| {
            visit::visit_impl_item(walk, item);
        });
    }

    /// A test-confined module, or one named `tests`, answers to `test-home`.
    /// Only the gate on a well-placed `mod tests;` answers to `test-cfg`.
    fn visit_item_mod(&mut self, module: &'ast ItemMod) {
        let home = module.ident == "tests" || TestCode::confines(&module.attrs);
        if home && !self.test() {
            self.home(module);
            self.nested(|walk| walk.confined(|walk| visit::visit_item_mod(walk, module)));
        } else {
            self.nested(|walk| visit::visit_item_mod(walk, module));
        }
    }

    fn visit_item_fn(&mut self, function: &'ast ItemFn) {
        function
            .attrs
            .iter()
            .filter(|attr| TestCode::ignores(attr))
            .for_each(|attr| self.ignored(&function.sig.ident, attr));
        visit::visit_item_fn(self, function);
    }

    fn visit_impl_item_fn(&mut self, method: &'ast ImplItemFn) {
        method
            .attrs
            .iter()
            .filter(|attr| TestCode::ignores(attr))
            .for_each(|attr| self.ignored(&method.sig.ident, attr));
        visit::visit_impl_item_fn(self, method);
    }

    fn visit_macro(&mut self, mac: &'ast Macro) {
        if !self.test() {
            let spans = if mac.path.is_ident("cfg") {
                TestCode::branches(mac.tokens.clone())
                    .then(|| mac.path.span())
                    .into_iter()
                    .collect()
            } else {
                TestCode::branches_in(mac.tokens.clone())
            };
            for span in spans {
                self.branched(span);
            }
        }
        visit::visit_macro(self, mac);
    }
}
