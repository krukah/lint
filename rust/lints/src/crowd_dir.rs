use std::path::Path;

use crate::{Directive, Language, Violation};

pub const ONE_FILE_DIRECTORY: &str = "one-file-directory";

impl Violation {
    /// A module directory holding a single `.rs` file adds a level the name of
    /// the file already carries. Fires on the lone file, so any PR that touches
    /// it answers for the directory. Cargo layout directories (`src`, `bin`,
    /// `tests`, `benches`, `examples`) are not module directories and never count.
    #[must_use]
    pub fn crowding(root: &Path, path: &str, src: &str) -> Option<Self> {
        if Language::for_path(path) != Some(Language::Rust) {
            return None;
        }
        if Directive::heads(src, ONE_FILE_DIRECTORY) {
            return None;
        }
        let full = root.join(path);
        let dir = full.parent()?;
        let file = full.file_name()?.to_str()?.to_string();
        let mut companions = 0usize;
        for entry in std::fs::read_dir(dir).ok()? {
            let entry = entry.ok()?;
            if entry.file_type().ok()?.is_dir() {
                return None;
            }
            if entry.file_name().to_string_lossy().ends_with(".rs") {
                companions += 1;
            }
        }
        if companions != 1 {
            return None;
        }
        let owner = dir.extension().is_none() && Self::sibling(dir);
        if !(owner || file == "mod.rs") {
            return None;
        }
        let name = dir.file_name()?.to_str()?.to_string();
        Some(Self::new(
            1,
            1,
            ONE_FILE_DIRECTORY,
            format!(
                "`{file}` is the only file in `{name}/`. Collapse the directory: move the file up beside `{name}.rs`, or fold a lone `mod.rs` into `{name}.rs`"
            ),
        ))
    }

    /// `foo/` is a module directory when `foo.rs` declares it from beside it.
    fn sibling(dir: &Path) -> bool {
        dir.parent()
            .map(|parent| parent.join(format!("{}.rs", dir.file_name().unwrap_or_default().to_string_lossy())))
            .as_deref()
            .is_some_and(Path::exists)
    }
}
