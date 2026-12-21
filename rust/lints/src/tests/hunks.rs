use crate::*;

#[test]
fn parse_diff_extracts_added_ranges() {
    let diff = "diff --git a/rust/src/a.rs b/rust/src/a.rs\n\
                --- a/rust/src/a.rs\n\
                +++ b/rust/src/a.rs\n\
                @@ -10,2 +12,3 @@ fn f() {\n\
                +a\n+b\n+c\n\
                @@ -20 +25 @@ fn g() {\n\
                +d\n\
                @@ -30,2 +40,0 @@ fn h() {\n\
                -e\n-f\n";
    let files = Diff::parse(diff).files();
    assert_eq!(files, vec![("rust/src/a.rs".to_string(), vec![12..15, 25..26])]);
}
