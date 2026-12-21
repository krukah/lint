//! Rules that judge every tracked file on every run, touched or not.
mod pass;

pub use pass::*;

#[cfg(test)]
mod tests;
