//! This module defines all errors that can be returned by:
//! - [`SentenceContext::new`][new] - Input validation
//! - [`SentenceContext::try_derive_context`][derive] - Context derivation
//! - [`Tier::try_from`][tier] - Numeric conversion
//!
//! [new]: crate::SentenceContext::new
//! [derive]: crate::SentenceContext::try_derive_context
//! [tier]: crate::Tier::try_from

use thiserror::Error;

/// Error types for Hebrew sentence validation and context derivation.
/// # Example
///
/// ```rust
/// use hebrew_accents::{SentenceContext, Context, SentenceContextError};
///
/// // Empty sentence error
/// let result = SentenceContext::new("", Context::Prosaic);
/// assert!(matches!(result, Err(SentenceContextError::EmptySentence)));
///
/// // Final form at start error
/// let result = SentenceContext::new("ךדבר", Context::Prosaic);
/// assert!(matches!(result, Err(SentenceContextError::StartsWithFinalForm(c)) if c == 'ך'));
/// ```
///
/// # Error Categories
///
/// ## Input Validation Errors
///
/// | Variant | Triggered When |
/// |---------|----------------|
/// | `EmptySentence` | Input is empty |
/// | `InvalidCharacter` | Contains characters outside the allowed set |
/// | `MultipleLines` | Input contains newline characters |
/// | `SentenceTooLong` | Input exceeds maximum character limit |
/// | `StartsWithNonConsonant` | First character is not a Hebrew consonant |
/// | `StartsWithFinalForm` | First char is a final-form letter (ך, ם, ן, ף, ץ) |
///
/// ## Context Derivation Errors
///
/// | Variant | Triggered When |
/// |---------|----------------|
/// | `AmbiguousData` | Contradictory accent evidence for context derivation |
/// | `InsufficientData` | Insufficient accent evidence for context derivation |
///
/// Context derivation examines the cantillation accents of a sentence and
/// classifies it as prosaic or poetic. Two outcomes prevent a verdict:
///
/// - **AmbiguousData**: Both prose-exclusive and poetry-exclusive accents found
/// - **InsufficientData**: Only shared/common accents present (e.g. Atnach, Silluq)
///
/// (See [`SentenceContext::try_derive_context()`][derive] for implementation details.)
///
/// # Allowed Characters
///
/// The following character types are permitted in valid Hebrew sentences:
///
/// - **Hebrew Unicode Block** *(U+0590 .. U+05FF)*: Consonants, niqqud, cantillation marks
/// - **Meteg Layout Characters** *(Unicode 15.0, Section 9.1)*:
///   - CGJ: Combining Grapheme Joiner *(U+034F)*
///   - ZWNJ: Zero Width Non-Joiner *(U+200C)*
///   - ZWJ: Zero Width Joiner *(U+200D)*
/// - **Space-like Characters**:
///   - SPACE *(U+0020)*
///   - NO-BREAK SPACE *(U+00A0)*
///   - ZERO WIDTH SPACE *(U+200B)*
///   - THIN SPACE *(U+2009)*
///   - MEDIUM MATHEMATICAL SPACE *(U+205F)*
///   - IDEOGRAPHIC SPACE *(U+3000)*
/// - **Bidi Control Characters**:
///   - LRM: Left-to-Right Mark *(U+200E)*
///   - RLM: Right-to-Left Mark *(U+200F)*
/// - **Punctuation**:
///   - Vertical Bar *(U+007C)* - Alternative Paseq representation
///   - Colon *(U+003A)* - Alternative Sof Pasuq representation
///   - Hyphen-minus *(U+002D)* - Alternative Maqqaph representation
///
#[derive(Error, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SentenceContextError {
    /// Character outside the allowed set was encountered.
    ///
    /// The invalid character and its position in the sentence are reported.
    ///
    /// # Valid Characters
    ///
    /// See [module-level documentation][self] for the complete list.
    ///
    /// # Example
    ///
    /// ```
    /// use hebrew_accents::{SentenceContext, Context, SentenceContextError};
    ///
    /// let result = SentenceContext::new("שלוםabc", Context::Prosaic);
    ///
    /// // Note: idx is a byte index, not a character index
    /// assert!(matches!(result, Err(SentenceContextError::InvalidCharacter(c, idx))
    ///                  if c == 'a' && idx == 8));
    /// ```
    #[error("Invalid character '{}' at index {}: only Hebrew, Meteg Layout Control Characters, Vertical Bar and whitespace allowed", .0, .1)]
    InvalidCharacter(char, usize),

    /// The sentence was empty
    ///
    /// # Example
    ///
    /// ```rust
    /// use hebrew_accents::{SentenceContext, Context, SentenceContextError};
    ///
    /// let result = SentenceContext::new("", Context::Prosaic);
    /// assert_eq!(result, Err(SentenceContextError::EmptySentence));
    ///
    /// let valid = SentenceContext::new("שלום", Context::Prosaic);
    /// assert!(valid.is_ok());
    /// ```
    #[error("Sentence cannot be empty")]
    EmptySentence,

    /// Sentence contains too many characters.
    ///
    /// The first field is the maximum allowed length; the second is the actual character count.
    ///
    /// # Example
    ///
    /// ```rust
    /// use hebrew_accents::{SentenceContext, Context, SentenceContextError};
    ///
    /// let long_text: String = "א".repeat(7_001);
    /// let result = SentenceContext::new(long_text, Context::Prosaic);
    /// assert!(matches!(result, Err(SentenceContextError::SentenceTooLong(max, actual))
    ///                  if max < actual));
    /// ```
    #[error("Sentence contains too many characters; allowed: '{}', actual: '{}'", .0, .1)]
    SentenceTooLong(usize, usize),

    /// Input contained newline characters.
    ///
    /// Sentences must be a single-line only. Multiple lines require separate [new][crate::SentenceContext::new] instances.
    /// Hebrew accents are used within the context of one single verse.
    ///
    /// # Example
    ///
    /// ```
    /// use hebrew_accents::{SentenceContext, Context, SentenceContextError};
    ///
    /// let multi_line = "שלום\nעולם";
    /// let result = SentenceContext::new(multi_line, Context::Prosaic);
    /// assert_eq!(result, Err(SentenceContextError::MultipleLines));
    /// ```
    #[error("Sentence must be a single line")]
    MultipleLines,

    /// The first character is not a valid Hebrew consonant.
    ///
    /// The first character is inspected as-is: leading whitespace,
    /// niqqud, punctuation, or control characters are all rejected.
    ///
    /// # Resolution
    ///
    /// Ensure the sentence begins with a normal Hebrew consonant
    /// (e.g. trim leading whitespace before constructing).
    ///
    /// # Example
    ///
    /// ```
    /// use hebrew_accents::{SentenceContext, Context, SentenceContextError};
    ///
    /// // Invalid: starts with niqqud (Sheva)
    /// let result = SentenceContext::new("\u{05B0}שלום", Context::Prosaic);
    /// assert!(matches!(result, Err(SentenceContextError::StartsWithNonConsonant(c))
    ///                  if c == '\u{05B0}'));
    ///
    /// // Invalid: leading whitespace is rejected, not skipped
    /// let result = SentenceContext::new(" שלום", Context::Prosaic);
    /// assert!(matches!(result, Err(SentenceContextError::StartsWithNonConsonant(' '))));
    ///
    /// // Valid: consonant at start
    /// let valid = SentenceContext::new("שׁלוֹם", Context::Prosaic);
    /// assert!(valid.is_ok());
    /// ```
    #[error("Sentence must start with a Hebrew consonant, found '{}'", .0)]
    StartsWithNonConsonant(char),

    /// The first character is a final-form letter (ך, ם, ן, ף, ץ).
    ///
    /// Final-form letters (also called "sofit" letters) are valid only within a sentence,
    /// never at the beginning.
    ///
    /// # Final Form Letters
    ///
    /// | Normal | Final | Unicode |
    /// |--------|-------|---------|
    /// | כ | ך | U+05DA |
    /// | מ | ם | U+05DE |
    /// | נ | ן | U+05E0 |
    /// | פ | ף | U+05E3 |
    /// | צ | ץ | U+05E5 |
    ///
    /// # Example
    ///
    /// ```
    /// use hebrew_accents::{SentenceContext, Context, SentenceContextError};
    ///
    /// let result = SentenceContext::new("ךדבר", Context::Prosaic);
    /// assert!(matches!(result, Err(SentenceContextError::StartsWithFinalForm('ך'))));
    ///
    /// // Valid: final form in the middle
    /// let valid = SentenceContext::new("מלך", Context::Prosaic);
    /// assert!(valid.is_ok());
    /// ```
    #[error("Final-form letter '{}' cannot appear at sentence start", .0)]
    StartsWithFinalForm(char),

    /// Ambiguous Cantillation Symbol(s) found for context determination.
    ///
    /// # Example
    ///
    /// ```rust
    /// use hebrew_accents::{SentenceContext, Context, SentenceContextError};
    ///
    /// let result = SentenceContext::new("סאלה֔ים אמ֘ר אל֥י דוּ־י֑חד", Context::Prosaic);
    /// let stc = result.unwrap();
    ///
    /// // try_derive_context() on an instance of a SentenceContext, only looks at the sentence part
    /// assert_eq!(stc.try_derive_context(), Err(SentenceContextError::AmbiguousData));
    /// ```
    #[error("Conflicting prose and poetic accents detected; context is ambiguous")]
    AmbiguousData,

    /// Insufficient Cantillation Symbol(s) found for context determination.
    ///
    /// # Example
    ///
    /// ```rust
    /// use hebrew_accents::{SentenceContext, Context, SentenceContextError};
    ///
    /// let result = SentenceContext::new("דבר", Context::Prosaic);
    /// let stc = result.unwrap();
    /// assert_eq!(stc.try_derive_context(), Err(SentenceContextError::InsufficientData));
    /// ```
    #[error("No distinguishing prose or poetic accents detected; context is undetermined")]
    InsufficientData,
}

/// Error types for accent group level conversion.
#[derive(Error, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TierError {
    /// Invalid Tier value provided (must be 1-4).
    ///
    /// This error occurs when converting from raw numeric values to [`crate::Tier`].
    /// Valid range is 1-4 corresponding to Tier1-Tier4.
    ///
    /// # Example
    ///
    /// ```
    /// use hebrew_accents::{Tier, TierError};
    /// use std::convert::TryFrom;
    ///
    /// let result = Tier::try_from(5u8);
    /// assert!(matches!(result, Err(TierError::InvalidTier(number)) if number == 5));
    /// ```
    ///
    /// # Valid Range
    ///
    /// | Value | Tier  | Note |
    /// |-------|-------|------|
    /// | 1     | Tier1 | |
    /// | 2     | Tier2 | |
    /// | 3     | Tier3 | |
    /// | 4     | Tier4 | Does not exist in Poetry context |
    #[error("Invalid Tier value: {} (valid range: 1-4)", .0)]
    InvalidTier(u8),
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Tier;

    // ============================================================
    // DISPLAY FORMATTING — SentenceContextError
    // ============================================================

    #[test]
    fn test_invalid_character_formatting() {
        let err = SentenceContextError::InvalidCharacter('@', 5);

        assert_eq!(
            err.to_string(),
            "Invalid character '@' at index 5: only Hebrew, Meteg Layout Control Characters, Vertical Bar and whitespace allowed"
        );
        assert_eq!(err, SentenceContextError::InvalidCharacter('@', 5));

        // Different index should not be equal
        assert_ne!(err, SentenceContextError::InvalidCharacter('@', 6));

        // Different char should not be equal
        assert_ne!(err, SentenceContextError::InvalidCharacter('$', 5));
    }

    #[test]
    fn test_empty_sentence_formatting() {
        let err = SentenceContextError::EmptySentence;
        assert_eq!(err.to_string(), "Sentence cannot be empty");
        assert_eq!(err, SentenceContextError::EmptySentence);
    }

    #[test]
    fn test_multiple_lines_formatting() {
        let err = SentenceContextError::MultipleLines;
        assert_eq!(err.to_string(), "Sentence must be a single line");
        assert_eq!(err, SentenceContextError::MultipleLines);
    }

    #[test]
    fn test_starts_with_non_consonant_formatting() {
        let sheva = '\u{05B0}'; // Sheva (U+05B0)
        let err = SentenceContextError::StartsWithNonConsonant(sheva);

        assert_eq!(
            err.to_string(),
            "Sentence must start with a Hebrew consonant, found '\u{05B0}'"
        );
        assert_eq!(err, SentenceContextError::StartsWithNonConsonant('\u{05B0}'));

        // Test with space (valid space char mid-sentence, but not a consonant)
        let space_err = SentenceContextError::StartsWithNonConsonant(' ');
        assert_eq!(
            space_err.to_string(),
            "Sentence must start with a Hebrew consonant, found ' '"
        );
    }

    #[test]
    fn test_starts_with_final_form_formatting() {
        let finals = ['ך', 'ם', 'ן', 'ף', 'ץ'];

        for &final_char in &finals {
            let err = SentenceContextError::StartsWithFinalForm(final_char);
            let expected = format!(
                "Final-form letter '{}' cannot appear at sentence start",
                final_char
            );

            assert_eq!(err.to_string(), expected);
            assert_eq!(err, SentenceContextError::StartsWithFinalForm(final_char));
        }
    }

    #[test]
    fn test_sentence_too_long_formatting() {
        let err = SentenceContextError::SentenceTooLong(1000, 1500);
        let expected = "Sentence contains too many characters; allowed: '1000', actual: '1500'";

        assert_eq!(err.to_string(), expected);
        assert_eq!(err, SentenceContextError::SentenceTooLong(1000, 1500));

        // Different limits should not be equal
        assert_ne!(err, SentenceContextError::SentenceTooLong(1000, 2000));
        assert_ne!(err, SentenceContextError::SentenceTooLong(500, 1500));
    }

    #[test]
    fn test_error_messages_contain_meaningful_info() {
        // InvalidCharacter should include the character and index
        let msg = SentenceContextError::InvalidCharacter('!', 42).to_string();
        assert!(msg.contains('!'));
        assert!(msg.contains("42"));

        // StartsWithFinalForm should include the character
        let msg = SentenceContextError::StartsWithFinalForm('ם').to_string();
        assert!(msg.contains('ם'));

        // Every variant renders a non-empty, sensible message
        let errors = [
            SentenceContextError::InvalidCharacter('x', 0),
            SentenceContextError::EmptySentence,
            SentenceContextError::MultipleLines,
            SentenceContextError::StartsWithNonConsonant(' '),
            SentenceContextError::StartsWithFinalForm('ץ'),
            SentenceContextError::AmbiguousData,
            SentenceContextError::InsufficientData,
            SentenceContextError::SentenceTooLong(7000, 7001),
        ];
        for e in errors {
            let s = e.to_string();
            assert!(s.len() > 5, "suspiciously short message: {s:?}");
        }
    }

    // ============================================================
    // DISPLAY FORMATTING — TierError
    // ============================================================

    #[test]
    fn test_tier_error_formatting() {
        let err = TierError::InvalidTier(5);
        assert_eq!(err.to_string(), "Invalid Tier value: 5 (valid range: 1-4)");
        assert_eq!(err, TierError::InvalidTier(5));
    }

    #[test]
    fn test_all_invalid_values_render() {
        for val in [0u8, 5, 10, 255] {
            let err = TierError::InvalidTier(val);
            assert!(err.to_string().contains(&val.to_string()));
        }
    }

    #[test]
    fn equality_against_real_conversion_failure() {
        let err = Tier::try_from(42u8).unwrap_err();
        assert_eq!(err, TierError::InvalidTier(42));
        assert_ne!(err, TierError::InvalidTier(43));
    }
}

#[cfg(test)]
mod trait_tests {
    use super::*;
    use std::collections::HashSet;
    use std::hash::{DefaultHasher, Hash, Hasher};

    fn get_hash<T: Hash>(t: &T) -> u64 {
        let mut s = DefaultHasher::new();
        t.hash(&mut s);
        s.finish()
    }

    // ============================================================
    // std::error::Error
    // ============================================================

    #[test]
    fn both_enums_implement_std_error() {
        fn assert_error<E: std::error::Error>(_: &E) {}
        assert_error(&SentenceContextError::EmptySentence);
        assert_error(&TierError::InvalidTier(6));
    }

    // ============================================================
    // Debug
    // ============================================================

    #[test]
    fn debug_output_contains_variant() {
        let dbg = format!("{:?}", TierError::InvalidTier(8));
        assert!(dbg.contains("InvalidTier"), "unexpected Debug output: {dbg}");

        assert_eq!(
            format!("{:?}", SentenceContextError::InvalidCharacter('a', 100)),
            "InvalidCharacter('a', 100)"
        );
        assert_eq!(
            format!("{:?}", SentenceContextError::EmptySentence),
            "EmptySentence"
        );
        assert_eq!(
            format!("{:?}", SentenceContextError::SentenceTooLong(7, 6)),
            "SentenceTooLong(7, 6)"
        );
        assert_eq!(
            format!("{:?}", SentenceContextError::MultipleLines),
            "MultipleLines"
        );
        assert_eq!(
            format!("{:?}", SentenceContextError::StartsWithNonConsonant('a')),
            "StartsWithNonConsonant('a')"
        );
        assert_eq!(
            format!("{:?}", SentenceContextError::StartsWithFinalForm('ך')),
            "StartsWithFinalForm('ך')"
        );
        assert_eq!(
            format!("{:?}", SentenceContextError::AmbiguousData),
            "AmbiguousData"
        );
        assert_eq!(
            format!("{:?}", SentenceContextError::InsufficientData),
            "InsufficientData"
        );
    }

    #[test]
    fn debug_escapes_non_printable_chars() {
        let err = SentenceContextError::InvalidCharacter('\u{200F}', 10); // RLM mark
        let debug_str = format!("{:?}", err);

        assert!(debug_str.contains("InvalidCharacter"));
        assert!(
            debug_str.contains("\\u{200F}") || debug_str.contains("\\u{200f}"),
            "Debug output should contain escaped unicode: {}",
            debug_str
        );
        assert!(debug_str.contains("10"));
    }

    // ============================================================
    // Clone / Copy
    // ============================================================

    #[test]
    fn clone_and_copy_semantics() {
        // SentenceContextError: Copy — original stays usable after assignment
        let original = SentenceContextError::InvalidCharacter('א', 0);
        let copied = original;
        let cloned = original.clone();
        assert_eq!(copied, cloned);
        assert_eq!(cloned, original);

        // TierError: same contract
        let tier = TierError::InvalidTier(3);
        let copied = tier;
        assert_eq!(copied, tier);
        assert_eq!(tier.clone(), tier);
    }

    // ============================================================
    // PartialEq / Eq
    // ============================================================

    #[test]
    fn implements_eq() {
        fn assert_eq_trait<T: Eq>(_: &T) {}
        assert_eq_trait(&SentenceContextError::EmptySentence);
        assert_eq_trait(&TierError::InvalidTier(1));
    }

    #[test]
    fn equality_and_inequality() {
        assert_eq!(TierError::InvalidTier(0), TierError::InvalidTier(0));
        assert_ne!(TierError::InvalidTier(5), TierError::InvalidTier(255));

        let h_empty = get_hash(&SentenceContextError::EmptySentence);
        let h_multi = get_hash(&SentenceContextError::MultipleLines);
        let h_invalid = get_hash(&SentenceContextError::InvalidCharacter('@', 0));

        assert_ne!(
            h_empty, h_multi,
            "distinct variants should hash differently"
        );
        assert_ne!(
            h_empty, h_invalid,
            "distinct variants should hash differently"
        );
        assert_ne!(
            h_multi, h_invalid,
            "distinct variants should hash differently"
        );

        // Same character at different indices must produce different hashes
        assert_ne!(
            get_hash(&SentenceContextError::InvalidCharacter('@', 0)),
            get_hash(&SentenceContextError::InvalidCharacter('@', 1))
        );
    }

    // ============================================================
    // Hash
    // ============================================================

    #[test]
    fn hash_matches_equality() {
        // Hash contract: a == b implies hash(a) == hash(b)
        assert_eq!(
            get_hash(&SentenceContextError::InvalidCharacter('!', 0)),
            get_hash(&SentenceContextError::InvalidCharacter('!', 0))
        );
        assert_eq!(
            get_hash(&TierError::InvalidTier(1)),
            get_hash(&TierError::InvalidTier(1))
        );

        // Pragmatic guard: with DefaultHasher on this small error space
        // we expect no collisions. Hash does NOT guarantee
        // a != b → hash(a) != hash(b), so treat a failure here as a
        // regression signal, not a contract violation.
        assert_ne!(
            get_hash(&TierError::InvalidTier(1)),
            get_hash(&TierError::InvalidTier(2))
        );
    }

    #[test]
    fn usable_in_hashset() {
        let mut set = HashSet::new();
        set.insert(TierError::InvalidTier(1));
        set.insert(TierError::InvalidTier(1)); // duplicate ignored
        assert_eq!(set.len(), 1);
        assert!(set.contains(&TierError::InvalidTier(1)));

        let mut errs = HashSet::new();
        errs.insert(SentenceContextError::EmptySentence);
        errs.insert(SentenceContextError::MultipleLines);
        errs.insert(SentenceContextError::EmptySentence);
        assert_eq!(errs.len(), 2);
    }
}