//! A simple Hello World program demonstrating idiomatic Rust structure.

use ferris_says::say;
use std::io::{stdout, BufWriter};

/// Entry point for the application.
///
/// Prints a greeting message using the `ferris_says` crate.
///
/// # Errors
///
/// Returns an error if writing to stdout fails.
fn main() -> std::io::Result<()> {
    let stdout = stdout();
    let message = greet();
    let width = message.chars().count();

    let mut writer = BufWriter::new(stdout.lock());
    say(&message, width, &mut writer)?;
    Ok(())
}

/// Returns the classic "Hello, world!" message.
///
/// # Examples
///
/// ```
/// assert_eq!(greet(), "Hello, world!");
/// ```
fn greet() -> String {
    String::from("Hello, world!")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_greet() {
        assert_eq!(greet(), "Hello, world!");
    }
}
