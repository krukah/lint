/// One `[table]` or `[[array]]` entry of a Cargo manifest, with the line of
/// its header and of each key.
pub struct Table {
    name: String,
    line: usize,
    keys: Vec<(String, String, usize)>,
}

impl Table {
    pub(super) fn new(name: &str, line: usize) -> Self {
        Self {
            name: name.to_string(),
            line,
            keys: Vec::new(),
        }
    }

    fn keys(&self) -> &[(String, String, usize)] {
        &self.keys
    }

    fn keys_mut(&mut self) -> &mut Vec<(String, String, usize)> {
        &mut self.keys
    }

    pub(super) fn push(&mut self, key: &str, value: &str, line: usize) {
        self.keys_mut().push((key.to_string(), value.to_string(), line));
    }

    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    #[must_use]
    pub fn line(&self) -> usize {
        self.line
    }

    #[must_use]
    pub fn get(&self, key: &str) -> Option<&str> {
        self.entry(key).map(|(_, value, _)| value.as_str())
    }

    #[must_use]
    pub fn flag(&self, key: &str) -> Option<bool> {
        self.get(key).and_then(|value| value.parse().ok())
    }

    #[must_use]
    pub fn key_line(&self, key: &str) -> Option<usize> {
        self.entry(key).map(|(_, _, line)| *line)
    }

    fn entry(&self, key: &str) -> Option<&(String, String, usize)> {
        self.keys().iter().find(|(name, _, _)| name == key)
    }
}
