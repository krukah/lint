use std::ops::Range;

/// The lines a unified diff adds, by file. A file whose hunks only delete
/// adds nothing and drops out.
pub struct Diff {
    files: Vec<(String, Vec<Range<usize>>)>,
}

impl Diff {
    #[must_use]
    pub fn parse(diff: &str) -> Self {
        let mut files: Vec<(String, Vec<Range<usize>>)> = Vec::new();
        let mut current: Option<usize> = None;
        for line in diff.lines() {
            if let Some(path) = line.strip_prefix("+++ b/") {
                files.push((path.to_string(), Vec::new()));
                current = Some(files.len() - 1);
            } else if line.starts_with("+++ ") {
                current = None;
            } else if line.starts_with("@@")
                && let Some(index) = current
                && let Some(range) = Self::hunk(line)
            {
                files[index].1.push(range);
            }
        }
        files.retain(|(_, ranges)| !ranges.is_empty());
        Self { files }
    }

    #[must_use]
    pub fn files(self) -> Vec<(String, Vec<Range<usize>>)> {
        self.files
    }

    fn hunk(line: &str) -> Option<Range<usize>> {
        let added = line.split_whitespace().find(|token| token.starts_with('+'))?;
        let added = added.strip_prefix('+')?;
        let (start, count) = match added.split_once(',') {
            Some((start, count)) => (start.parse().ok()?, count.parse().ok()?),
            None => (added.parse().ok()?, 1),
        };
        if count == 0 {
            return None;
        }
        Some(start..start + count)
    }
}
