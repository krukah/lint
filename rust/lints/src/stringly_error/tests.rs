use crate::*;

impl Language {
    fn stringly_messages(self, src: &str) -> Vec<String> {
        self.stringly_error(src, None)
            .into_iter()
            .map(|violation| violation.message().to_string())
            .collect()
    }
}

#[test]
fn every_shape_of_a_message_string_fails_and_a_typed_value_passes() {
    let src = r#"
#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("{0}")]
    Tuple(String),
    #[error("{reason}")]
    Named { reason: String, code: u16 },
    #[error("{0:?}")]
    Optional(Option<String>),
    #[error("{0}")]
    Boxed(Box<str>),
    #[error("{0}")]
    Static(&'static str),
    #[error("{0}")]
    Borrowed(&'a str),
    #[error("{0}")]
    Shared(Arc<str>),
    #[error("{0}")]
    Cow(Cow<'static, str>),
    #[error("{0:?}")]
    Listed(Vec<String>),
    #[error("{0:?}")]
    OptionalStatic(Option<&'static str>),
    #[error("{0}")]
    Typed(Refusal),
    #[error("transport: {0}")]
    Transport(#[from] web::Error),
    #[error("{0}")]
    Utf8(#[from] std::str::Utf8Error),
    #[error("gone")]
    Unit,
}
"#;
    let flagged = Language::Rust.stringly_messages(src);
    for variant in [
        "Tuple",
        "Named",
        "Optional",
        "Boxed",
        "Static",
        "Borrowed",
        "Shared",
        "Cow",
        "Listed",
        "OptionalStatic",
    ] {
        assert!(
            flagged
                .iter()
                .any(|message| message.contains(&format!("Error::{variant}`"))),
            "{variant} must fail: {flagged:?}"
        );
    }
    assert_eq!(flagged.len(), 10, "{flagged:?}");
}

#[test]
fn an_enum_that_is_not_an_error_passes() {
    let src = "#[derive(Debug, Clone)]\npub enum Label {\n    Named(String),\n}\n";
    assert!(Language::Rust.stringly_messages(src).is_empty());
}

#[test]
fn a_directive_above_the_variant_or_the_enum_exempts_it() {
    let variant = "#[derive(Debug, thiserror::Error)]\npub enum E {\n    // lint:allow(stringly-error) the vendor's own text\n    #[error(\"{0}\")]\n    Vendor(String),\n}\n";
    let item = "// lint:allow(stringly-error) a wire mirror\n#[derive(Debug, thiserror::Error)]\npub enum E {\n    #[error(\"{0}\")]\n    Vendor(String),\n}\n";
    assert!(Language::Rust.stringly_messages(variant).is_empty());
    assert!(Language::Rust.stringly_messages(item).is_empty());
}

#[test]
fn a_diff_answers_only_for_the_variants_it_touches() {
    let src = "#[derive(Debug, thiserror::Error)]\npub enum E {\n    #[error(\"{0}\")]\n    Old(String),\n    #[error(\"{0}\")]\n    New(String),\n}\n";
    let touched = Language::Rust.stringly_error(src, Some(std::slice::from_ref(&(6..7))));
    assert_eq!(touched.len(), 1);
    assert!(touched[0].message().contains("E::New`"));
}
