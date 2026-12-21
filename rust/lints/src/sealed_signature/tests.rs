use super::SEALED_PATHS;
use crate::{Language, Violation};
use std::path::Path;

const SEALED: &[&str] = &["rust/book/src/"];

/// The `novig` monorepo's seal list, kept as a fixture of a populated `SEALED_PATHS`.
const NOVIG_SEALED_PATHS: &[&str] = &[
    "rust/data/src/ledger.rs",
    "rust/data/src/ledger/",
    "rust/matching-engine/src/canon/",
    "rust/matching-engine/src/index/",
    "rust/matching-engine/src/machine/books/",
    "rust/matching-engine/src/machine/leader/movements.rs",
    "rust/matching-engine/src/scan/",
    "rust/matching-engine/src/vault/",
    "rust/order/src/fill/cross.rs",
    "rust/order/src/fill/cross_into_iter.rs",
    "rust/orderbook/src/",
    "rust/risk/src/exposure/",
];

impl Language {
    fn sealed_lines(self, path: &str, src: &str) -> Vec<usize> {
        self.sealed_signature_in(SEALED, path, src)
            .iter()
            .map(Violation::line)
            .collect()
    }
}

#[test]
fn a_sealed_signature_that_names_a_collection_fails() {
    let src = r"
pub fn a() -> Vec<u8> { todo!() }
pub fn b(x: &HashMap<u8, u8>) {}
pub fn c() -> btree_set::Iter<'tick, u8> { todo!() }
pub fn d() -> std::vec::IntoIter<u8> { todo!() }
pub fn e() -> Option<BTreeMap<u8, u8>> { todo!() }
pub type F = VecDeque<u8>;
";
    assert_eq!(Language::Rust.sealed_lines("rust/book/src/a.rs", src), vec![2, 3, 4, 5, 6, 7]);
}

#[test]
fn a_clean_private_or_body_use_passes() {
    let src = r"
pub fn a() -> impl Iterator<Item = u8> { todo!() }
fn b() -> Vec<u8> { todo!() }
pub(crate) fn c() -> Vec<u8> { todo!() }
pub fn d() { let v: Vec<u8> = Vec::new(); }
pub type E = u8;
";
    assert!(Language::Rust.sealed_lines("rust/book/src/a.rs", src).is_empty());
}

#[test]
fn a_waiver_with_a_reason_passes_and_one_without_fails() {
    let src = r"
// lint:allow(sealed-signature) the wire type owns the vector
pub fn a() -> Vec<u8> { todo!() }
// lint:allow(sealed-signature)
pub fn b() -> Vec<u8> { todo!() }
";
    assert_eq!(Language::Rust.sealed_lines("rust/book/src/a.rs", src), vec![5]);
}

#[test]
fn an_unsealed_file_is_ignored() {
    let src = "pub fn a() -> Vec<u8> { todo!() }";
    assert!(Language::Rust.sealed_lines("rust/other/src/a.rs", src).is_empty());
    let real = Language::Rust.sealed_signature("rust/book/src/a.rs", src);
    assert!(real.is_empty());
}

#[test]
fn a_trait_method_and_a_where_clause_are_signatures() {
    let src = r"
pub trait Vault {
    fn a(&self) -> Vec<u8>;
    fn d(&self) -> LinkedList<u8> { todo!() }
}
trait Hidden {
    fn b(&self) -> Vec<u8>;
}
pub fn c<I>(items: I)
where
    I: Iterator<Item = Vec<u8>>,
{
}
";
    assert_eq!(Language::Rust.sealed_lines("rust/book/src/a.rs", src), vec![3, 4, 9]);
}

#[test]
fn an_exact_file_entry_does_not_seal_a_longer_name() {
    let src = "pub fn a() -> Vec<u8> { todo!() }";
    let sealed = ["rust/book/src/a.rs"];
    let hit = Language::Rust.sealed_signature_in(&sealed, "rust/book/src/a.rs", src);
    let miss = Language::Rust.sealed_signature_in(&sealed, "rust/book/src/a.rs_extra.rs", src);
    assert_eq!((hit.len(), miss.len()), (1, 0));
}

#[test]
fn a_populated_seal_list_covers_its_files_and_directories() {
    let src = "pub fn a() -> Vec<u8> { todo!() }";
    let file = Language::Rust.sealed_signature_in(NOVIG_SEALED_PATHS, "rust/order/src/fill/cross.rs", src);
    let nested = Language::Rust.sealed_signature_in(NOVIG_SEALED_PATHS, "rust/orderbook/src/book/side.rs", src);
    let outside = Language::Rust.sealed_signature_in(NOVIG_SEALED_PATHS, "rust/order/src/fill/mod.rs", src);
    assert_eq!((file.len(), nested.len(), outside.len()), (1, 1, 0));
}

#[test]
fn every_sealed_path_exists() {
    // The crate sits at `crates/lints`, so the repository root is two levels up.
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    assert!(SEALED_PATHS.iter().all(|entry| root.join(entry).exists()));
}
