use std::collections::HashSet;

use syn::{Expr, Item, ItemMod, Lit, Meta};

use super::{Package, Probe, TestCode};

/// The module tree a crate root declares, followed file by file through
/// `mod x;` and `#[path]`, whatever `cfg` gates each module.
pub(super) struct ModTree<'pkg> {
    package: &'pkg Package,
    read: &'pkg dyn Fn(&str) -> Option<String>,
}

impl<'pkg> ModTree<'pkg> {
    pub(super) fn new(package: &'pkg Package, read: &'pkg dyn Fn(&str) -> Option<String>) -> Self {
        Self { package, read }
    }

    fn package(&self) -> &'pkg Package {
        self.package
    }

    fn read(&self) -> &'pkg dyn Fn(&str) -> Option<String> {
        self.read
    }

    /// A test in any file of the tree, or a macro body that writes one.
    pub(super) fn has_tests(&self, root: &str) -> bool {
        let mut queue = vec![root.to_string()];
        let mut seen = HashSet::new();
        while let Some(path) = queue.pop() {
            let fresh = seen.insert(path.clone());
            let Some(file) = self.parse(&path).filter(|_| fresh) else {
                continue;
            };
            if Probe::holds_tests(&file) {
                return true;
            }
            queue.extend(
                self.children(&path, &file.items, false)
                    .into_iter()
                    .map(|(child, _)| child),
            );
        }
        false
    }

    /// Every file that only a test-confined module declares, directly or
    /// through its ancestors. A file any other path also reaches is not one.
    pub(super) fn confined(&self, roots: Vec<String>) -> HashSet<String> {
        let mut queue = roots.into_iter().map(|root| (root, false)).collect::<Vec<_>>();
        let mut seen = HashSet::new();
        while let Some((path, confined)) = queue.pop() {
            let fresh = seen.insert((path.clone(), confined));
            let Some(file) = self.parse(&path).filter(|_| fresh) else {
                continue;
            };
            queue.extend(self.children(&path, &file.items, confined));
        }
        let open = seen
            .iter()
            .filter(|(_, confined)| !confined)
            .map(|(path, _)| path.clone())
            .collect::<HashSet<_>>();
        seen.into_iter()
            .filter(|(path, confined)| *confined && !open.contains(path))
            .map(|(path, _)| path)
            .collect()
    }

    fn parse(&self, path: &str) -> Option<syn::File> {
        (self.read())(path).and_then(|src| syn::parse_file(&src).ok())
    }

    /// A `lib.rs`, `main.rs` or `mod.rs` declares modules beside itself; any
    /// other `a.rs` declares them in `a/`.
    fn children(&self, path: &str, items: &[Item], confined: bool) -> Vec<(String, bool)> {
        let (base, name) = path.rsplit_once('/').unwrap_or(("", path));
        let dir = match name {
            "lib.rs" | "main.rs" | "mod.rs" => base.to_string(),
            _ => path.trim_end_matches(".rs").to_string(),
        };
        self.declared(items, base, &dir, confined)
    }

    fn declared(&self, items: &[Item], base: &str, dir: &str, confined: bool) -> Vec<(String, bool)> {
        items
            .iter()
            .filter_map(|item| match item {
                Item::Mod(module) => Some(module),
                _ => None,
            })
            .flat_map(|module| self.files(module, base, dir, confined))
            .collect()
    }

    fn files(&self, module: &ItemMod, base: &str, dir: &str, confined: bool) -> Vec<(String, bool)> {
        let confined = confined || TestCode::confines(&module.attrs);
        let name = module.ident.to_string();
        let name = name.trim_start_matches("r#");
        let inner = Self::join(dir, name);
        match (&module.content, Self::path_attr(module)) {
            (Some((_, items)), _) => self.declared(items, &inner, &inner, confined),
            (None, Some(path)) => vec![(Self::join(base, &path), confined)],
            (None, None) => [format!("{inner}.rs"), Self::join(&inner, "mod.rs")]
                .into_iter()
                .filter(|candidate| self.package().has(candidate))
                .take(1)
                .map(|file| (file, confined))
                .collect(),
        }
    }

    fn path_attr(module: &ItemMod) -> Option<String> {
        module
            .attrs
            .iter()
            .filter(|attr| attr.path().is_ident("path"))
            .find_map(|attr| match &attr.meta {
                Meta::NameValue(pair) => match &pair.value {
                    Expr::Lit(literal) => match &literal.lit {
                        Lit::Str(text) => Some(text.value()),
                        _ => None,
                    },
                    _ => None,
                },
                _ => None,
            })
    }

    fn join(dir: &str, name: &str) -> String {
        if dir.is_empty() { name.to_string() } else { format!("{dir}/{name}") }
    }
}
