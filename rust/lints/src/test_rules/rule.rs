pub const TEST_HOME: &str = "test-home";
pub const TEST_CFG: &str = "test-cfg";
pub const TEST_IGNORE: &str = "test-ignore";
pub const TEST_HARNESS: &str = "test-harness";

/// The rules that read one source file. `test-harness` reads a package.
pub const FILE_RULES: &[&str] = &[TEST_HOME, TEST_CFG, TEST_IGNORE];
