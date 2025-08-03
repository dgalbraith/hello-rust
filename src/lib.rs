//! Library for hello-rust: provides greeting utilities.

/// Returns the classic "Hello, world!" message.
///
/// # Examples
///
/// ```
/// assert_eq!(hello_rust::greet(), "Hello, world!");
/// ```
pub fn greet() -> String {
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
