//! A simple Hello World program demonstrating idiomatic Rust structure.

use std::io::{stdout, BufWriter};

use ferris_says::say;
use unicode_width::UnicodeWidthStr;

/// Entry point for the application.
///
/// Prints a greeting message using the `ferris_says` crate.
///
/// # Errors
///
/// Returns an error if writing to stdout fails.
fn main() -> std::io::Result<()> {
    let stdout = stdout();
    let message = hello_rust::greet();
    let width = message.width();

    let mut writer = BufWriter::new(stdout.lock());
    say(&message, width, &mut writer)?;
    Ok(())
}
