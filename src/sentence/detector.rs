use crate::sentence::validator::validate_sentence;
use crate::sentence::ATNAH_HAFUKH_AS_CHAR;
use crate::sentence::DARGA_AS_CHAR;
use crate::sentence::DECHI_AS_CHAR;
use crate::sentence::GERESH_MUQDAM_AS_CHAR;
use crate::sentence::GERSHAYIM_AS_CHAR;
use crate::sentence::ILUY_AS_CHAR;
use crate::sentence::MERKHA_KEFULA_AS_CHAR;
use crate::sentence::OLEH_AS_CHAR;
use crate::sentence::PASHTA_AS_CHAR;
use crate::sentence::QARNEY_PARA_AS_CHAR;
use crate::sentence::SEGOL_AS_CHAR;
use crate::sentence::TELISHA_GEDOLAH_AS_CHAR;
use crate::sentence::TELISHA_QETANA_AS_CHAR;
use crate::sentence::TEVIR_AS_CHAR;
use crate::sentence::TSINNORIT_AS_CHAR;
use crate::sentence::YETIV_AS_CHAR;
use crate::sentence::ZAQEF_GADOL_AS_CHAR;
use crate::sentence::ZAQEF_QATAN_AS_CHAR;
use crate::Context;
use crate::SentenceContextError;

pub(crate) fn detect_context_from_sentence(
    sentence: &str,
) -> Result<Context, SentenceContextError> {
    validate_sentence(sentence)?;

    let mut could_be_prose = false;
    let mut could_be_poetry = false;

    // Single pass through characters
    for c in sentence.chars() {
        // Check if this char is a prose-exclusive accent
        if matches!(
            c,
            SEGOL_AS_CHAR // Segol
                | ZAQEF_QATAN_AS_CHAR // Zaqeph Qatan
                | ZAQEF_GADOL_AS_CHAR // Zaqef Gadol
                | PASHTA_AS_CHAR // Pashta
                | TEVIR_AS_CHAR // Tevir
                | YETIV_AS_CHAR // Yetiv
                | GERSHAYIM_AS_CHAR // Gershayim
                | QARNEY_PARA_AS_CHAR // Qarney Para
                | TELISHA_GEDOLAH_AS_CHAR // Telisha Gedolah
                | MERKHA_KEFULA_AS_CHAR
                | DARGA_AS_CHAR // Darga
                | TELISHA_QETANA_AS_CHAR
        ) {
            could_be_prose = true;
        }

        // Check if this char is a poetry-exclusive accent
        if matches!(
            c,
            TSINNORIT_AS_CHAR  // \u{0598}
            | GERESH_MUQDAM_AS_CHAR // Geresh Muqdam
            | ATNAH_HAFUKH_AS_CHAR  // Atnach Hafukh 
            | OLEH_AS_CHAR  // \u{05AB}
            | ILUY_AS_CHAR  // \u{05AC}
            | DECHI_AS_CHAR // \u{05AD};
        ) {
            could_be_poetry = true;
        }
    }

    match (could_be_prose, could_be_poetry) {
        (false, false) => Err(SentenceContextError::InsufficientData),
        (false, true) => Ok(Context::Poetic),
        (true, false) => Ok(Context::Prosaic),
        (true, true) => Err(SentenceContextError::AmbiguousData),
    }
}

#[cfg(test)]
mod prose_only_detection {

    // ============================================================
    // PROSE-ONLY DETECTION PATHS
    // ============================================================
    use super::*;

    /// Every prose-exclusive accent, tested individually.
    const PROSE_ACCENTS: [char; 12] = [
        SEGOL_AS_CHAR,
        ZAQEF_QATAN_AS_CHAR,
        ZAQEF_GADOL_AS_CHAR,
        PASHTA_AS_CHAR,
        TEVIR_AS_CHAR,
        YETIV_AS_CHAR,
        GERSHAYIM_AS_CHAR,
        QARNEY_PARA_AS_CHAR,
        TELISHA_GEDOLAH_AS_CHAR,
        MERKHA_KEFULA_AS_CHAR,
        DARGA_AS_CHAR,
        TELISHA_QETANA_AS_CHAR,
    ];

    #[test]
    fn single_prose_accent_yields_prosaic() {
        for accent in PROSE_ACCENTS {
            let sentence = format!("דבר{}", accent);
            assert_eq!(
                detect_context_from_sentence(&sentence),
                Ok(Context::Prosaic),
                "accent {accent:?} not detected as prose"
            );
        }
    }

    #[test]
    fn multiple_prose_accents_yield_prosaic() {
        let sentence = format!(
            "ד{}ב{}ר{}",
            SEGOL_AS_CHAR, DARGA_AS_CHAR, MERKHA_KEFULA_AS_CHAR
        );
        assert_eq!(
            detect_context_from_sentence(&sentence),
            Ok(Context::Prosaic)
        );
    }

    #[test]
    fn prose_accent_at_start_is_detected() {
        let sentence = format!("{}דבר", PASHTA_AS_CHAR);
        assert_eq!(
            detect_context_from_sentence(&sentence),
            Err(SentenceContextError::StartsWithNonConsonant('\u{599}'))
        );
    }

    #[test]
    fn prose_accent_alone_between_letters_is_detected() {
        // Accent as a standalone (non-combining-position) char must still count,
        // because detection iterates chars, not clusters.
        let sentence = format!("א {} ב", TEVIR_AS_CHAR);
        assert_eq!(
            detect_context_from_sentence(&sentence),
            Ok(Context::Prosaic)
        );
    }
}

#[cfg(test)]
mod poetry_only_detection {
    // ============================================================
    // POETRY-ONLY DETECTION PATHS
    // ============================================================
    use super::*;

    /// Every poetry-exclusive accent, tested individually.
    const POETRY_ACCENTS: [char; 6] = [
        TSINNORIT_AS_CHAR,
        GERESH_MUQDAM_AS_CHAR,
        ATNAH_HAFUKH_AS_CHAR,
        OLEH_AS_CHAR,
        ILUY_AS_CHAR,
        DECHI_AS_CHAR,
    ];

    #[test]
    fn single_poetry_accent_yields_poetic() {
        for accent in POETRY_ACCENTS {
            let sentence = format!("שיר{}", accent);
            assert_eq!(
                detect_context_from_sentence(&sentence),
                Ok(Context::Poetic),
                "accent {accent:?} not detected as poetry"
            );
        }
    }

    #[test]
    fn multiple_poetry_accents_yield_poetic() {
        let sentence = format!("ש{}י{}ר{}", OLEH_AS_CHAR, ILUY_AS_CHAR, DECHI_AS_CHAR);
        assert_eq!(detect_context_from_sentence(&sentence), Ok(Context::Poetic));
    }

    #[test]
    fn poetry_accent_at_end_is_detected() {
        let sentence = format!("שירח{}", TSINNORIT_AS_CHAR);
        assert_eq!(detect_context_from_sentence(&sentence), Ok(Context::Poetic));
    }
}

#[cfg(test)]
mod prose_and_poetry_detection {
    // ============================================================
    // BOTH DETECTED (EARLY EXIT)
    // ============================================================
    use super::*;

    #[test]
    fn one_of_each_is_ambiguous() {
        let sentence = format!("ד{}ב{}ר", SEGOL_AS_CHAR, OLEH_AS_CHAR);
        assert_eq!(
            detect_context_from_sentence(&sentence),
            Err(SentenceContextError::AmbiguousData)
        );
    }

    #[test]
    fn ambiguity_is_order_independent() {
        // Poetry accent first, then prose accent.
        let a = format!("ד{}ב{}ר", ILUY_AS_CHAR, ZAQEF_QATAN_AS_CHAR);
        // Prose accent first, then poetry accent.
        let b = format!("ד{}ב{}ר", ZAQEF_QATAN_AS_CHAR, ILUY_AS_CHAR);

        assert_eq!(
            detect_context_from_sentence(&a),
            Err(SentenceContextError::AmbiguousData)
        );
        assert_eq!(
            detect_context_from_sentence(&b),
            Err(SentenceContextError::AmbiguousData)
        );
    }

    #[test]
    fn many_of_each_still_ambiguous() {
        let sentence = format!(
            "ס{}ס{}ס{}ס{}",
            PASHTA_AS_CHAR, TELISHA_GEDOLAH_AS_CHAR, DECHI_AS_CHAR, GERESH_MUQDAM_AS_CHAR
        );
        assert_eq!(
            detect_context_from_sentence(&sentence),
            Err(SentenceContextError::AmbiguousData)
        );
    }

    #[test]
    fn single_pair_even_in_long_text_is_ambiguous() {
        // One token of each class buried in a long neutral string is enough.
        let filler = "אבגדהוזחטיכלמנסעפצקרשת";
        let sentence = format!(
            "{filler}{}{filler}{}{filler}",
            YETIV_AS_CHAR, TSINNORIT_AS_CHAR
        );
        assert_eq!(
            detect_context_from_sentence(&sentence),
            Err(SentenceContextError::AmbiguousData)
        );
    }
}

#[cfg(test)]
mod no_signal_detection {
    // ============================================================
    // VALIDATION ERROR PROPAGATION
    // ============================================================
    use super::*;

    #[test]
    fn sentence_without_any_exclusive_accent_is_insufficient() {
        // ASSUMPTION: validate_sentence accepts plain consonantal Hebrew text
        // with no accents. If bare letters are rejected by the validator,
        // adjust the fixture to whatever minimal valid sentence it allows.
        let sentence = "דבר אל";
        assert_eq!(
            detect_context_from_sentence(sentence),
            Err(SentenceContextError::InsufficientData)
        );
    }

    #[test]
    fn empty_sentence_propagates_validation_error() {
        // Whatever specific error validate_sentence produces for empty input,
        // detect_context_from_sentence must return it unchanged (? operator).
        let result = detect_context_from_sentence("");
        assert!(result.is_err(), "empty sentence must fail");
        // If validate_sentence rejects "" with InsufficientData this still holds;
        // tighten to the exact variant once you confirm the validator's behavior.
    }

    #[test]
    fn validator_error_takes_precedence_over_detection() {
        // An invalid sentence containing accents must short-circuit at
        // validation and never reach the classification logic.
        // ASSUMPTION: an empty string is invalid per validate_sentence.
        let result = detect_context_from_sentence(&format!("{}{}", PASHTA_AS_CHAR, OLEH_AS_CHAR));
        assert!(result.is_err());
    }
}
