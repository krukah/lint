use crate::*;

struct Scratch;

impl Scratch {
    fn dir(name: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join("lints-crowd-dir").join(name);
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }
}

#[test]
fn a_lone_file_in_a_module_directory_fails() {
    let root = Scratch::dir("lone");
    std::fs::create_dir_all(root.join("a/foo")).unwrap();
    std::fs::write(root.join("a/foo.rs"), "mod bar;\n").unwrap();
    std::fs::write(root.join("a/foo/bar.rs"), "pub struct Bar;\n").unwrap();
    assert!(Violation::crowding(&root, "a/foo/bar.rs", "pub struct Bar;\n").is_some());
}

#[test]
fn a_lone_mod_rs_fails() {
    let root = Scratch::dir("modrs");
    std::fs::create_dir_all(root.join("a/foo")).unwrap();
    std::fs::write(root.join("a/foo/mod.rs"), "pub struct Foo;\n").unwrap();
    assert!(Violation::crowding(&root, "a/foo/mod.rs", "pub struct Foo;\n").is_some());
}

#[test]
fn cargo_layout_directories_never_count() {
    let root = Scratch::dir("cargo");
    std::fs::create_dir_all(root.join("crate/src")).unwrap();
    std::fs::write(root.join("crate/src/lib.rs"), "\n").unwrap();
    assert!(Violation::crowding(&root, "crate/src/lib.rs", "\n").is_none());
}

#[test]
fn a_second_file_or_a_subdirectory_settles_the_directory() {
    let root = Scratch::dir("full");
    std::fs::create_dir_all(root.join("a/foo")).unwrap();
    std::fs::write(root.join("a/foo.rs"), "mod bar;\nmod baz;\n").unwrap();
    std::fs::write(root.join("a/foo/bar.rs"), "\n").unwrap();
    std::fs::write(root.join("a/foo/baz.rs"), "\n").unwrap();
    assert!(Violation::crowding(&root, "a/foo/bar.rs", "\n").is_none());
    let root = Scratch::dir("deep");
    std::fs::create_dir_all(root.join("a/foo/inner")).unwrap();
    std::fs::write(root.join("a/foo.rs"), "mod bar;\n").unwrap();
    std::fs::write(root.join("a/foo/bar.rs"), "\n").unwrap();
    std::fs::write(root.join("a/foo/inner/x.rs"), "\n").unwrap();
    assert!(Violation::crowding(&root, "a/foo/bar.rs", "\n").is_none());
}

#[test]
fn a_directive_on_the_first_line_exempts_the_file() {
    let root = Scratch::dir("allow");
    std::fs::create_dir_all(root.join("a/foo")).unwrap();
    std::fs::write(root.join("a/foo.rs"), "mod bar;\n").unwrap();
    let src = "// lint:allow(one-file-directory) generated bindings land here\npub struct Bar;\n";
    std::fs::write(root.join("a/foo/bar.rs"), src).unwrap();
    assert!(Violation::crowding(&root, "a/foo/bar.rs", src).is_none());
}
