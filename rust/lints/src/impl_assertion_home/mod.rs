//! `impl-assertion-home`: a trait-relation assertion outside the crate's `src/impls.rs`.
mod rule;

pub use rule::*;

#[cfg(test)]
mod tests;
