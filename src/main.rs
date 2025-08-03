//! A simple Hello World program demonstrating idiomatic Rust structure.

fn main() {
    println!("{}", hello());
}

/// Returns the classic "Hello, world!" message.
///
/// # Examples
///
/// ```
/// assert_eq!(hello(), "Hello, world!");
/// ```
fn hello() -> &'static str {
    "Hello, world!"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_hello() {
        assert_eq!(hello(), "Hello, world!");
    }
}
