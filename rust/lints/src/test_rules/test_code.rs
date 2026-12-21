use proc_macro2::{Delimiter, Span, TokenStream, TokenTree};
use syn::parse::Parser;
use syn::punctuated::Punctuated;
use syn::{Attribute, Expr, Lit, Meta, Path, Token};

/// The last path segment of an attribute that makes a function a test.
const MARKS: &[&str] = &["test", "rstest", "bench"];

/// A last path segment ending here marks a test too, as `#[db_test]` does.
const MARK_SUFFIX: &str = "_test";

/// The feature that, beside `test`, gates a shared fixture.
pub const FIXTURE_FEATURE: &str = "fixtures";

/// The one judge of test code. It reads test marks, `cfg` predicates, and
/// paths, so every rule that asks "is this a test" gets the same answer.
pub struct TestCode;

impl TestCode {
    /// `#[test]`, `#[tokio::test]`, `#[db_test]`, `#[rstest]`.
    #[must_use]
    pub fn marks(attr: &Attribute) -> bool {
        Self::marking(attr.path())
    }

    /// A test mark, or a `cfg` that holds only when `test` does.
    #[must_use]
    pub fn confines(attrs: &[Attribute]) -> bool {
        attrs.iter().any(|attr| Self::marks(attr) || Self::requires(attr))
    }

    /// A `cfg` that holds only when `test` does: `any(test, feature = "x")`
    /// holds without it, `all(test, feature = "x")` does not.
    #[must_use]
    pub fn requires(attr: &Attribute) -> bool {
        attr.path().is_ident("cfg") && attr.parse_args::<Meta>().is_ok_and(|meta| Self::requires_test(&meta))
    }

    /// `#[cfg(test)]` and nothing else.
    #[must_use]
    pub fn bare(attr: &Attribute) -> bool {
        attr.path().is_ident("cfg")
            && attr
                .parse_args::<Meta>()
                .is_ok_and(|meta| matches!(&meta, Meta::Path(path) if path.is_ident("test")))
    }

    /// A `cfg` or `cfg_attr` predicate that names `test` anywhere, `not(test)`
    /// included.
    #[must_use]
    pub fn mentions(attr: &Attribute) -> bool {
        Self::condition(attr).is_some_and(|meta| Self::names_test(&meta))
    }

    /// `cfg(any(test, feature = "fixtures"))`: the gate on a shared fixture.
    #[must_use]
    pub fn fixture(attr: &Attribute) -> bool {
        Self::condition(attr).is_some_and(|meta| Self::is_fixture(&meta))
    }

    /// `#[ignore]`, or a `cfg_attr` that writes it.
    #[must_use]
    pub fn ignores(attr: &Attribute) -> bool {
        attr.path().is_ident("ignore")
            || Self::cfg_attr(attr)
                .iter()
                .skip(1)
                .any(|part| part.path().is_ident("ignore"))
    }

    /// The predicate tokens of a `cfg!` invocation name `test`.
    #[must_use]
    pub fn branches(tokens: TokenStream) -> bool {
        syn::parse2::<Meta>(tokens).is_ok_and(|meta| Self::names_test(&meta))
    }

    /// The `cfg` of every `cfg!(..)` that names `test` inside macro tokens.
    pub fn branches_in(tokens: TokenStream) -> Vec<Span> {
        let trees = tokens.into_iter().collect::<Vec<_>>();
        trees
            .windows(3)
            .filter_map(Self::branching_triple)
            .chain(trees.iter().filter_map(Self::group).flat_map(TestCode::branches_in))
            .collect()
    }

    /// Macro tokens that hold a test mark, such as a `macro_rules!` body that
    /// writes `#[test] fn`.
    pub fn marks_in(tokens: TokenStream) -> bool {
        let trees = tokens.into_iter().collect::<Vec<_>>();
        trees.windows(2).any(Self::marked_pair) || trees.iter().filter_map(Self::group).any(TestCode::marks_in)
    }

    /// The text of one outer attribute puts what it marks in test scope: a
    /// test mark, or a `cfg` that names `test` or a test feature. Comment and
    /// shape rules read this.
    pub fn scopes(text: &str) -> bool {
        (text.contains("test") || text.contains("bench"))
            && Attribute::parse_outer
                .parse_str(text)
                .is_ok_and(|attrs| attrs.iter().any(TestCode::scoping))
    }

    /// The path from a package root sits in a `tests` module, as `tests.rs`
    /// or below a `tests/` directory. Cargo's own `tests/` counts.
    #[must_use]
    pub fn in_tests(relative: &str) -> bool {
        relative
            .rsplit_once('/')
            .map_or(relative, |(dirs, _)| dirs)
            .split('/')
            .any(|part| part == "tests")
            || relative.rsplit('/').next() == Some("tests.rs")
    }

    /// A feature named for tests, such as `db-test`, scopes as `test` does.
    fn scoping(attr: &Attribute) -> bool {
        Self::marks(attr)
            || (attr.path().is_ident("cfg")
                && Self::condition(attr).is_some_and(|meta| Self::names_test(&meta) || Self::names_test_feature(&meta)))
    }

    fn marking(path: &Path) -> bool {
        path.segments
            .last()
            .map(|segment| segment.ident.to_string())
            .is_some_and(|name| MARKS.contains(&name.as_str()) || name.ends_with(MARK_SUFFIX))
    }

    fn marked_pair(pair: &[TokenTree]) -> bool {
        match pair {
            [TokenTree::Punct(pound), TokenTree::Group(group)] => {
                pound.as_char() == '#'
                    && group.delimiter() == Delimiter::Bracket
                    && syn::parse2::<Meta>(group.stream()).is_ok_and(|meta| Self::marking(meta.path()))
            }
            _ => false,
        }
    }

    fn branching_triple(triple: &[TokenTree]) -> Option<Span> {
        match triple {
            [TokenTree::Ident(cfg), TokenTree::Punct(bang), TokenTree::Group(group)] => {
                (cfg == "cfg" && bang.as_char() == '!' && Self::branches(group.stream())).then(|| cfg.span())
            }
            _ => None,
        }
    }

    fn group(tree: &TokenTree) -> Option<TokenStream> {
        match tree {
            TokenTree::Group(group) => Some(group.stream()),
            _ => None,
        }
    }

    /// The predicate of a `cfg`, or the first argument of a `cfg_attr`.
    fn condition(attr: &Attribute) -> Option<Meta> {
        match attr.path() {
            path if path.is_ident("cfg") => attr.parse_args::<Meta>().ok(),
            _ => Self::cfg_attr(attr).into_iter().next(),
        }
    }

    /// The predicate and then the attributes of a `cfg_attr`; empty for any
    /// other attribute.
    fn cfg_attr(attr: &Attribute) -> Vec<Meta> {
        attr.path()
            .is_ident("cfg_attr")
            .then(|| attr.parse_args_with(Punctuated::<Meta, Token![,]>::parse_terminated))
            .and_then(Result::ok)
            .map(|parts| parts.into_iter().collect())
            .unwrap_or_default()
    }

    /// `all(..)` requires test when any part does; `any(..)` only when every
    /// part does; `not(..)` and features never do.
    fn requires_test(meta: &Meta) -> bool {
        match meta {
            Meta::Path(path) => path.is_ident("test"),
            Meta::List(list) if list.path.is_ident("all") => Self::parts(list).iter().any(Self::requires_test),
            Meta::List(list) if list.path.is_ident("any") => {
                let parts = Self::parts(list);
                !parts.is_empty() && parts.iter().all(Self::requires_test)
            }
            _ => false,
        }
    }

    fn names_test(meta: &Meta) -> bool {
        match meta {
            Meta::Path(path) => path.is_ident("test"),
            Meta::List(list) => Self::parts(list).iter().any(Self::names_test),
            Meta::NameValue(_) => false,
        }
    }

    fn names_test_feature(meta: &Meta) -> bool {
        match meta {
            Meta::Path(_) => false,
            Meta::List(list) => Self::parts(list).iter().any(Self::names_test_feature),
            Meta::NameValue(pair) => Self::string(&pair.value).is_some_and(|value| {
                value
                    .split(|c: char| !c.is_alphanumeric() && c != '_')
                    .any(|word| word == "test")
            }),
        }
    }

    fn is_fixture(meta: &Meta) -> bool {
        match meta {
            Meta::List(list) if list.path.is_ident("any") => {
                let parts = Self::parts(list);
                parts.len() == 2
                    && parts.iter().any(|part| part.path().is_ident("test"))
                    && parts.iter().any(Self::is_fixture_feature)
            }
            _ => false,
        }
    }

    fn is_fixture_feature(meta: &Meta) -> bool {
        match meta {
            Meta::NameValue(pair) => {
                pair.path.is_ident("feature") && Self::string(&pair.value).is_some_and(|value| value == FIXTURE_FEATURE)
            }
            _ => false,
        }
    }

    fn string(value: &Expr) -> Option<String> {
        match value {
            Expr::Lit(literal) => match &literal.lit {
                Lit::Str(text) => Some(text.value()),
                _ => None,
            },
            _ => None,
        }
    }

    fn parts(list: &syn::MetaList) -> Vec<Meta> {
        list.parse_args_with(Punctuated::<Meta, Token![,]>::parse_terminated)
            .map(|parts| parts.into_iter().collect())
            .unwrap_or_default()
    }
}
