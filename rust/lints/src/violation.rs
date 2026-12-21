#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Violation {
    line: usize,
    end_line: usize,
    rule: &'static str,
    message: String,
}

impl Violation {
    #[must_use]
    pub fn new(line: usize, end_line: usize, rule: &'static str, message: String) -> Self {
        Self {
            line,
            end_line,
            rule,
            message,
        }
    }

    #[must_use]
    pub fn line(&self) -> usize {
        self.line
    }

    #[must_use]
    pub fn end_line(&self) -> usize {
        self.end_line
    }

    #[must_use]
    pub fn rule(&self) -> &'static str {
        self.rule
    }

    #[must_use]
    pub fn message(&self) -> &str {
        &self.message
    }

    /// The message as a GitHub Actions workflow command carries it.
    #[must_use]
    pub fn escaped(&self) -> String {
        self.message()
            .replace('%', "%25")
            .replace('\r', "%0D")
            .replace('\n', "%0A")
    }
}
