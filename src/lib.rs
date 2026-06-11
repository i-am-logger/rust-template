//! Library crate for `my-project`.
//!
//! Keeping the logic in a library (with a thin `main.rs` binary on top) makes
//! it unit-testable, gives `cargo test --doc` something to run, and lets other
//! crates depend on it. Replace this placeholder with your own API.

/// Build a greeting for `name`.
///
/// ```
/// assert_eq!(my_project::greeting("world"), "Hello, world!");
/// ```
pub fn greeting(name: &str) -> String {
    format!("Hello, {name}!")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn greets() {
        assert_eq!(greeting("Ada"), "Hello, Ada!");
    }
}
