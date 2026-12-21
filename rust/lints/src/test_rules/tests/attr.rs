use syn::Attribute;
use syn::parse::Parser;

/// One outer attribute, parsed from its text.
pub(super) struct Attr;

impl Attr {
    pub(super) fn parse(text: &str) -> Attribute {
        Attribute::parse_outer.parse_str(text).expect("parses").remove(0)
    }
}
