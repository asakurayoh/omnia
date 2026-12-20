//! French typography, shared by the application and `build.rs` (for the help), so it depends on nothing.

/// Turns the ordinary space before `:` and inside `« »` into a non-breaking one, as the OQLF asks, so a line never
/// breaks there. French texts are written with ordinary spaces; `;`, `!` and `?` take none.
pub fn french(text: &str) -> String {
    text.replace(" :", "\u{a0}:")
        .replace("« ", "«\u{a0}")
        .replace(" »", "\u{a0}»")
}

#[cfg(test)]
mod tests {
    use super::french;

    #[test]
    fn colons_and_quotes_keep_to_their_words() {
        assert_eq!(
            french("Genre : « Nouveau livre »."),
            "Genre\u{a0}: «\u{a0}Nouveau livre\u{a0}»."
        );
    }

    #[test]
    fn other_spaces_stay_ordinary() {
        assert_eq!(french("Prêt? Oui; à 13:52 !"), "Prêt? Oui; à 13:52 !");
    }
}
