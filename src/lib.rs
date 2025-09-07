#![deny(missing_docs)]

//! A library for finding the widest line in a string.
//!
//! This crate provides functionality to measure the display width of lines
//! in a string and return the width of the widest line.

use string_width::string_width;

/// Returns the width of the widest line in the given string.
///
/// This function splits the input string by newlines and measures the display
/// width of each line using the `string-width` crate, which properly handles:
/// - Unicode characters (including wide characters like CJK)
/// - ANSI escape codes (colors, formatting)
/// - Zero-width characters
///
/// # Arguments
///
/// * `string` - The input string to analyze
///
/// # Returns
///
/// The width (in columns) of the widest line in the string. Returns 0 for empty strings.
///
/// # Examples
///
/// ```
/// use widest_line::widest_line;
///
/// // Basic usage
/// let text = "Hello\nWorld!\nThis is a longer line";
/// assert_eq!(widest_line(text), 21);
///
/// // Handles Unicode properly
/// let unicode = "Hello\n世界"; // "世界" is 4 columns wide
/// assert_eq!(widest_line(unicode), 5);
///
/// // Handles ANSI escape codes
/// let colored = "Normal\n\x1b[31mRed text\x1b[0m";
/// assert_eq!(widest_line(colored), 8); // ANSI codes don't count
///
/// // Empty string
/// assert_eq!(widest_line(""), 0);
/// ```
pub fn widest_line(string: &str) -> usize {
    string.lines().map(string_width).max().unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;

    #[rstest]
    #[case("a", 1)]
    #[case("a\nbe", 2)]
    #[case("古\n\u{001B}[1m@\u{001B}[22m", 2)]
    #[case("", 0)]
    #[case("Hello\nWorld!\nThis is a longer line", 21)]
    #[case("Single line", 11)]
    #[case("Short\nMedium line\nThis is the longest line in the test", 36)]
    // Additional edge cases
    #[case("\n\n\n", 0)] // Only newlines
    #[case("line1\n", 5)] // Trailing newline
    #[case("\nline2", 5)] // Leading newline
    #[case("tab\there", 7)] // Tab characters
    #[case("emoji 🦀", 8)] // Emoji (2 columns wide)
    #[case("世界", 4)] // CJK characters (2 columns each)
    #[case("Hello\n世界\nWorld", 5)] // Mixed Unicode
    fn test_widest_line(#[case] input: &str, #[case] expected: usize) {
        assert_eq!(widest_line(input), expected);
    }
}
