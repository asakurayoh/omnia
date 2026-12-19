//! Short codes that people read and type: setup tokens and sign-in codes.

use laravel::str;

/// Uppercase letters and digits, without look-alikes (0/O, 1/I/L), so a code is never mistyped.
pub const ALPHABET: &str = "ABCDEFGHJKMNPQRSTUVWXYZ23456789";

/// A random code of `length` characters from [`ALPHABET`].
pub fn generate(length: usize) -> String {
    let mut code = String::with_capacity(length);

    while code.len() < length {
        code.extend(
            str::random(length * 2)
                .chars()
                .map(|character| character.to_ascii_uppercase())
                .filter(|character| ALPHABET.contains(*character))
                .take(length - code.len()),
        );
    }

    code
}

/// A code as someone typed or pasted it: uppercase, without dashes or spaces.
pub fn normalize(input: &str) -> String {
    input
        .chars()
        .filter(char::is_ascii_alphanumeric)
        .map(|character| character.to_ascii_uppercase())
        .collect()
}

/// `code` split into groups of four for display, like `4Q7P-K2ZD-9XWM`.
pub fn grouped(code: &str) -> String {
    code.as_bytes()
        .chunks(4)
        .map(|chunk| String::from_utf8_lossy(chunk))
        .collect::<Vec<_>>()
        .join("-")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn codes_only_use_the_alphabet() {
        let code = generate(64);

        assert_eq!(code.len(), 64);
        assert!(code.chars().all(|character| ALPHABET.contains(character)));
    }

    #[test]
    fn typed_codes_are_normalized() {
        assert_eq!(normalize(" 4q7p-k2zd 9xwm "), "4Q7PK2ZD9XWM");
    }

    #[test]
    fn codes_are_grouped_by_four() {
        assert_eq!(grouped("4Q7PK2ZD9XWM"), "4Q7P-K2ZD-9XWM");
    }
}
