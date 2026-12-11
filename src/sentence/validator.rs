use hebrew_unicode_script::{is_hbr_block, is_hbr_consonant_final, is_hbr_consonant_normal};

use crate::SentenceContextError;

const MAX_SENTENCE_LENGTH: usize = 7_000;

/// Validates a Hebrew sentence for proper character composition and structure.
///
/// # First character
///
/// All sentences **MUST** start with normal consonant, and not a final consonant.
///
/// Other characters Bidirectional control marks (LRM, RLM) and zero-width joiners (ZWJ, ZWNJ)
/// are **NOT** permitted at the beginning of a sentence. Place them
/// between words only.
///
/// # Result
///
/// Returns `Ok(())` if the sentence:
/// - Has a valid starting consonant
/// - Contains only:
///   - Hebrew Unicode block characters,
///   - Valid spacing,
///   - Meteg layout marks
///   - Alternative Paseq (ASCII Vertical bar)
///   - Alternative SofPasuq (ASCII Colon)
///   - Alternative Maqqaph (ASCII Hyphen-minus)
/// - Doesn't exceed the maximum length
/// - Contains only a single line (no newlines)
///
/// Returns an Error if the conditions are not met
pub(crate) fn validate_sentence(s: &str) -> Result<(), SentenceContextError> {
    // Check for empty sentence
    if s.is_empty() {
        return Err(SentenceContextError::EmptySentence);
    }

    // Max length check
    let char_count = s.chars().count();
    if char_count > MAX_SENTENCE_LENGTH {
        return Err(SentenceContextError::SentenceTooLong(
            MAX_SENTENCE_LENGTH,
            char_count,
        ));
    }

    // Newline check (handles all Unicode line separators)
    if s.contains(|c: char| {
        matches!(
            c,
            '\n' |      // LF - Line Feed (Unix/Linux/macOS)
            '\r' |      // CR - Carriage Return (Classic Mac)
            '\u{000C}' |   // FF (Form Feed) - Page breaks, printers
            '\u{000B}' |   // VT (Vertical Tab)	- Legacy terminals
            '\u{0085}' |   // NEL - Next Line (EBCDIC/IBM)
            '\u{2028}' |   // LS - Line Separator (Unicode)
            '\u{2029}' // PS - Paragraph Separator (Unicode)
        )
    }) {
        return Err(SentenceContextError::MultipleLines);
    }

    let mut rest = s.char_indices();
    let (_, first_char) = rest.next().expect("emptiness checked above");

    // First character is final form
    if is_hbr_consonant_final(first_char) {
        return Err(SentenceContextError::StartsWithFinalForm(first_char));
    }
    // First character is not a consonant
    if !is_hbr_consonant_normal(first_char) {
        return Err(SentenceContextError::StartsWithNonConsonant(first_char));
    }
    // Validate all other characters in the sentence
    for (idx, c) in rest {
        if !is_valid_hebrew_char(c) {
            return Err(SentenceContextError::InvalidCharacter(c, idx));
        }
    }

    Ok(())
}

/// Checks if a character is valid within Hebrew text.
///
/// Accepts:
/// - Hebrew Unicode block (U+0590–U+05FF), **except** the ones marked as 'NOT USED'
/// - A selection of whitespace like characters
/// - A selection of bidi
/// - A selection of whitespace like characters
/// - A selection of whitespace like characters
/// - Meteg layout control characters
/// - Alternative Paseq (ASCII pipe)
/// - Alternative SofPasuq (ASCII Colon)
/// - Alternative Maqqaph (ASCII ASCII Hyphen-minus)
fn is_valid_hebrew_char(c: char) -> bool {
    is_hbr_block(c)
        || is_permitted_space_char(c)
        || is_permitted_bidi_char(c)
        || is_meteg_layout_char(c)
        || is_paseq_alternative_char(c)
        || is_sof_pasuq_alternative_char(c)
        || is_maqqaph_alternative_char(c)
}

/// Space-like characters (whitespace or bidirectional control marks)
/// the list is deliberate and closed
fn is_permitted_space_char(c: char) -> bool {
    matches!(
        c,
        '\u{0020}' |  // SPACE
        '\u{00A0}' |  // NO-BREAK SPACE
        '\u{200B}' |  // ZERO WIDTH SPACE (accidental web copy)
        '\u{2009}' |  // THIN SPACE
        '\u{205F}' |  // MEDIUM MATHEMATICAL SPACE
        '\u{3000}' // IDEOGRAPHIC SPACE
    )
}

fn is_permitted_bidi_char(c: char) -> bool {
    matches!(
        c,
        '\u{200E}' |  // LEFT-TO-RIGHT MARK
        '\u{200F}' // RIGHT-TO-LEFT MARK
    )
}

/// Layout control characters for meteg positioning
fn is_meteg_layout_char(c: char) -> bool {
    matches!(
        c,
        '\u{034F}' |  // COMBINING GRAPHEME JOINER
        '\u{200C}' |  // ZERO WIDTH NON-JOINER
        '\u{200D}' // ZERO WIDTH JOINER
    )
}

/// Alternative Paseq character (ASCII Vertical bar)
fn is_paseq_alternative_char(c: char) -> bool {
    c == '|' // U+007C
}

/// Alternative Sof Pasuq character (ASCII Colon)
fn is_sof_pasuq_alternative_char(c: char) -> bool {
    c == ':' // U+003A
}
/// Alternative maqqaph character (ASCII Hyphen-minus)
fn is_maqqaph_alternative_char(c: char) -> bool {
    c == '-' // U+002D
}

#[cfg(test)]
mod tests {
    use super::*;
    use SentenceContextError::*;

    // A guaranteed-valid normal consonant (U+05D0 ALEF) and final form (U+05DA FINAL KAF).
    const ALEF: char = 'א';
    //const BET: char = 'ב';
    const FINAL_KAF: char = 'ך';
    const QAMATS: char = '\u{05B8}'; // U+05B8 HEBREW POINT QAMATS

    // ============================================================
    // VALID SENTENCES
    // ============================================================

    #[test]
    fn single_consonant_is_valid() {
        assert_eq!(validate_sentence("א"), Ok(()));
    }

    #[test]
    fn plain_word_is_valid() {
        assert_eq!(validate_sentence("אבג"), Ok(()));
    }

    #[test]
    fn sentence_with_spaces_is_valid() {
        assert_eq!(validate_sentence("דבר אל"), Ok(()));
    }

    #[test]
    fn permitted_whitespace_variants_are_valid_mid_string() {
        let s = format!(
            "א{N}ב{T}א{Z}ב{M}א{I}ב",
            N = '\u{00A0}', // NO-BREAK SPACE
            T = '\u{2009}', // THIN SPACE
            Z = '\u{200B}', // ZERO WIDTH SPACE
            M = '\u{205F}', // MEDIUM MATHEMATICAL SPACE
            I = '\u{3000}'  // IDEOGRAPHIC SPACE
        );
        assert_eq!(validate_sentence(&s), Ok(()));
    }

    #[test]
    fn permitted_bidi_marks_are_valid_mid_string() {
        let s = format!("א{}ב{}א", '\u{200E}', '\u{200F}'); // LRM, RLM
        assert_eq!(validate_sentence(&s), Ok(()));
    }

    #[test]
    fn meteg_layout_marks_are_valid_mid_string() {
        let s = format!(
            "א{}ב{}ג{}ד",
            '\u{034F}', // COMBINING GRAPHEME JOINER
            '\u{200C}', // ZWNJ
            '\u{200D}'  // ZWJ
        );
        assert_eq!(validate_sentence(&s), Ok(()));
    }

    #[test]
    fn ascii_alternatives_are_valid_mid_string() {
        // Paseq '|', Sof Pasuq ':', Maqqaph '-'
        assert_eq!(validate_sentence("אב | גד: א-ב"), Ok(()));
    }

    #[test]
    fn vowel_points_and_accents_are_valid_mid_string() {
        // is_hbr_block accepts Hebrew-block chars like niqqud.
        let s = format!("א{Q}ב{Q}א", Q = QAMATS);
        assert_eq!(validate_sentence(&s), Ok(()));
    }

    // ============================================================
    // FIRST CHARACTER RULES
    // ============================================================

    #[test]
    fn empty_sentence_is_rejected() {
        assert!(matches!(validate_sentence(""), Err(EmptySentence)));
    }

    #[test]
    fn leading_final_form_is_rejected() {
        assert!(matches!(
            validate_sentence("ךב"),
            Err(StartsWithFinalForm(FINAL_KAF))
        ));
    }

    #[test]
    fn all_five_final_forms_are_rejected_as_leading_char() {
        for final_char in ['ך', 'ם', 'ן', 'ף', 'ץ'] {
            let s = format!("{final_char}ב");
            assert!(
                matches!(validate_sentence(&s), Err(StartsWithFinalForm(c)) if c == final_char),
                "{final_char:?} accepted as first char"
            );
        }
    }

    #[test]
    fn leading_space_is_rejected() {
        assert!(matches!(
            validate_sentence(" אב"),
            Err(StartsWithNonConsonant(' '))
        ));
    }

    #[test]
    fn leading_bidi_mark_is_rejected() {
        // Doc says LRM/RLM are NOT permitted at the start.
        let s = format!("{}אב", '\u{200F}');
        assert!(matches!(
            validate_sentence(&s),
            Err(StartsWithNonConsonant('\u{200F}'))
        ));
    }

    #[test]
    fn leading_zwj_is_rejected() {
        let s = format!("{}אב", '\u{200D}');
        assert!(matches!(
            validate_sentence(&s),
            Err(StartsWithNonConsonant('\u{200D}'))
        ));
    }

    #[test]
    fn leading_vowel_point_is_rejected() {
        let s = format!("{QAMATS}אב");
        assert!(matches!(
            validate_sentence(&s),
            Err(StartsWithNonConsonant(QAMATS))
        ));
    }

    #[test]
    fn leading_ascii_letter_is_rejected() {
        assert!(matches!(
            validate_sentence("abc"),
            Err(StartsWithNonConsonant('a'))
        ));
    }

    // ============================================================
    // INVALID CHARACTERS MID-STRING
    // ============================================================

    #[test]
    fn ascii_letter_mid_string_reports_char_and_byte_index() {
        // Alef occupies bytes 0..2, bet 2..4 — so 'x' sits at byte 4.
        assert!(matches!(
            validate_sentence("אבxב"),
            Err(InvalidCharacter('x', 4))
        ));
    }

    #[test]
    fn ascii_tab_is_invalid() {
        // Tab (U+0009) is not in the permitted space list.
        let s = format!("א\tב");
        assert!(matches!(
            validate_sentence(&s),
            Err(InvalidCharacter('\t', _))
        ));
    }

    #[test]
    fn ascii_punctuation_is_invalid() {
        for c in [',', '.', ';', '!', '?', '"', '\'', '(', ')'] {
            let s = format!("אב{c}");
            assert!(
                matches!(validate_sentence(&s), Err(InvalidCharacter(ch, _)) if ch == c),
                "{c:?} accepted"
            );
        }
    }

    #[test]
    fn latin_characters_are_invalid() {
        assert!(matches!(
            validate_sentence("אבcא"),
            Err(InvalidCharacter('c', 4))
        ));
    }

    #[test]
    fn first_invalid_character_wins() {
        // Multiple invalid chars: the earliest byte index is reported.
        assert!(matches!(
            validate_sentence("אxאy"),
            Err(InvalidCharacter('x', 2))
        ));
    }

    // ============================================================
    // MULTIPLE LINES
    // ============================================================

    #[test]
    fn all_seven_line_break_chars_are_rejected() {
        for c in [
            '\n',       // LF
            '\r',       // CR
            '\u{000B}', // VT
            '\u{000C}', // FF
            '\u{0085}', // NEL
            '\u{2028}', // LS
            '\u{2029}', // PS
        ] {
            let s = format!("א{c}ב");
            assert!(
                matches!(validate_sentence(&s), Err(MultipleLines)),
                "line break {c:?} accepted"
            );
        }
    }

    #[test]
    fn crlf_is_rejected() {
        assert!(matches!(validate_sentence("א\r\nב"), Err(MultipleLines)));
    }

    // ============================================================
    // LENGTH LIMITS
    // ============================================================

    #[test]
    fn exactly_max_length_is_valid() {
        let s: String = std::iter::repeat(ALEF).take(MAX_SENTENCE_LENGTH).collect();
        assert_eq!(validate_sentence(&s), Ok(()));
    }

    #[test]
    fn one_char_over_max_is_too_long() {
        let s: String = std::iter::repeat(ALEF)
            .take(MAX_SENTENCE_LENGTH + 1)
            .collect();
        let result = validate_sentence(&s);
        assert_eq!(
            result,
            Err(SentenceTooLong(
                MAX_SENTENCE_LENGTH,
                MAX_SENTENCE_LENGTH + 1
            ))
        );
    }

    // ============================================================
    // CHECK ORDERING
    // ============================================================

    #[test]
    fn length_check_precedes_line_break_check() {
        // Over-long AND multiline: SentenceTooLong is reported, not MultipleLines.
        let mut s: String = std::iter::repeat(ALEF)
            .take(MAX_SENTENCE_LENGTH + 1)
            .collect();
        s.push('\n');
        assert!(matches!(validate_sentence(&s), Err(SentenceTooLong(_, _))));
    }

    #[test]
    fn line_break_check_precedes_first_char_check() {
        // '\n' as first char is MultipleLines, not StartsWithNonConsonant.
        assert!(matches!(validate_sentence("\nאב"), Err(MultipleLines)));
    }

    #[test]
    fn first_char_check_precedes_body_check() {
        // Final-form start AND invalid char later: first-char error wins.
        assert!(matches!(
            validate_sentence("ךx"),
            Err(StartsWithFinalForm(_))
        ));
    }
}
