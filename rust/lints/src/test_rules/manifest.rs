use super::Table;

/// The tables of a Cargo manifest and the keys each sets. It reads one
/// `key = value` per line; a value that spans lines keeps only its first.
pub struct Manifest {
    src: String,
    tables: Vec<Table>,
}

impl Manifest {
    pub fn parse(src: &str) -> Self {
        let mut tables = vec![Table::new("", 0)];
        for (index, line) in src.lines().map(str::trim).enumerate() {
            if let Some(name) = Self::header(line) {
                tables.push(Table::new(name, index + 1));
            } else if let Some((key, value)) = line.split_once('=').filter(|_| !line.starts_with('#')) {
                tables.last_mut().expect("the root table opens the list").push(
                    key.trim().trim_matches('"'),
                    Self::value(value),
                    index + 1,
                );
            }
        }
        Self {
            src: src.to_string(),
            tables,
        }
    }

    #[must_use]
    pub fn src(&self) -> &str {
        &self.src
    }

    /// The first table with this name.
    #[must_use]
    pub fn table(&self, name: &str) -> Option<&Table> {
        self.all_tables().iter().find(|table| table.name() == name)
    }

    /// Every table with this name, as `[[bin]]` repeats.
    pub fn tables<'manifest>(&'manifest self, name: &'manifest str) -> impl Iterator<Item = &'manifest Table> {
        self.all_tables().iter().filter(move |table| table.name() == name)
    }

    fn all_tables(&self) -> &[Table] {
        &self.tables
    }

    fn header(line: &str) -> Option<&str> {
        line.strip_prefix("[[")
            .and_then(|rest| rest.split_once("]]"))
            .or_else(|| line.strip_prefix('[').and_then(|rest| rest.split_once(']')))
            .map(|(name, _)| name.trim())
    }

    /// A quoted string loses its quotes; a bare value loses a trailing comment.
    fn value(raw: &str) -> &str {
        let raw = raw.trim();
        match raw.strip_prefix('"') {
            Some(quoted) => quoted.split('"').next().unwrap_or_default(),
            None => raw.split('#').next().unwrap_or_default().trim(),
        }
    }
}
