use syn::visit::{self, Visit};
use syn::{File, ItemFn, Macro};

use super::TestCode;

/// Looks for one test in a parsed file: a function with a test mark, or
/// macro tokens that write one.
pub(super) struct Probe(bool);

impl Probe {
    pub(super) fn holds_tests(file: &File) -> bool {
        let mut probe = Self(false);
        probe.visit_file(file);
        let Self(found) = probe;
        found
    }
}

impl<'ast> Visit<'ast> for Probe {
    fn visit_item_fn(&mut self, function: &'ast ItemFn) {
        self.0 |= function.attrs.iter().any(TestCode::marks);
        visit::visit_item_fn(self, function);
    }

    fn visit_macro(&mut self, mac: &'ast Macro) {
        self.0 |= TestCode::marks_in(mac.tokens.clone());
    }
}
