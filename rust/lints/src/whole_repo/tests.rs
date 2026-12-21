use crate::*;

#[test]
fn an_unlisted_repo_reports_nothing() {
    let files = [
        ("rust/order/src/store.rs".to_string(), "assert_impl_all!(A: B);\n".to_string()),
        ("web/app.ts".to_string(), "assert_impl_all!(A: B);\n".to_string()),
    ];
    assert!(WholeRepo::scan(files.into_iter()).is_empty());
}
