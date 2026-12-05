// TODO test_derived_traits
// TODO test subject
// TODO test_impl
use crate::api::{Accent, CantillationMarkPlacement, CompoundType, HebrewAccent};
use crate::mark::MarkMetaData;

const SPACE: char = '\u{0020}';
const ALEPH: char = 'א';
const MEM: char = 'ם';
const TAV: char = 'ת';
const PASEQ: char = '\u{05C0}';

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct CantillationSymbol {
    /// Primary UTF-8 code point, the one that is encountered first
    pub(crate) primary_mark: &'static MarkMetaData,
    /// Secondary UTF-8 code point, if applicable
    pub(crate) secondary_mark: Option<&'static MarkMetaData>,
}

// TODO text
/// Displays cantillation symbol
///
/// Pattern conventions:
/// - Single accent: `{char}◌` (1 circle)
/// - Compound + twowords: `◌{sec}◌ _ ◌{primary_symbol}◌` (4 circles, spaced)
/// - Compound + paseq: `{sec} ◌{primary_symbol}◌◌` (3 circles)  
/// - Compound + nopaseq: `{sec}◌{primary_symbol}◌◌` (3 circles)
///
pub(crate) fn display_cantillation_symbol(accent: HebrewAccent) -> String {
    //get primary cantillationmark info
    let primary_symbol = accent.primary_cantillation_mark().symbol;
    let primary_placement = accent.primary_cantillation_mark().placement;
    if accent.compound_type().is_none() {
        // Non-compound: single mark - most common one!
        match primary_placement {
            CantillationMarkPlacement::AboveLeft => {
                // always on the last letter
                format!("{}{}{}{}", ALEPH, MEM, TAV, primary_symbol)
            }
            CantillationMarkPlacement::AboveCenter | CantillationMarkPlacement::BelowCenter => {
                format!("{}{}{}{}", ALEPH, MEM, primary_symbol, TAV)
            }
            CantillationMarkPlacement::AboveRight | CantillationMarkPlacement::BelowRight => {
                //always on the first letter
                format!("{}{}{}{}", ALEPH, primary_symbol, MEM, TAV)
            }
            CantillationMarkPlacement::SofPasuq | CantillationMarkPlacement::Paseq => {
                format!("{}{}{}{}{}", ALEPH, MEM, TAV, SPACE, primary_symbol)
            }
            CantillationMarkPlacement::Maqqaph => {
                format!(
                    "{}{}{}{}{}{}{}",
                    ALEPH, MEM, TAV, primary_symbol, ALEPH, MEM, TAV
                )
            }
        }
    } else {
        // found compound accent, get secondary cantillationmark info
        let secondary_symbol = accent.secondary_cantillation_mark().expect("//TODO").symbol;
        let secondary_placement = accent
            .secondary_cantillation_mark()
            .expect("//TODO")
            .placement;
        let compound_type = accent.compound_type().unwrap();
        match compound_type {
            CompoundType::Standard => {
                // Compound (two marks, one word, no Paseq)
                match secondary_placement {
                    CantillationMarkPlacement::AboveLeft => format!(
                        "{}{}{}{}{}",
                        ALEPH, primary_symbol, MEM, TAV, secondary_symbol
                    ),
                    _ => format!(
                        "{}{}{}{}{}",
                        ALEPH, primary_symbol, MEM, secondary_symbol, TAV
                    ),
                }
            }
            CompoundType::ContainsPaseq => {
                // Position of the primary mark dependant of its stress-position
                // All applicable primary marks are 'Impositive'
                // Position of the secondary mark (=Paseq) is always after the word
                format!(
                    "{}{}{}{}{}{}",
                    ALEPH, MEM, primary_symbol, TAV, SPACE, PASEQ
                )
            }
            CompoundType::CanSpanTwoWords => {
                // all applicable marks are 'Impositive'
                format!(
                    "{}{}{}{}{}{}{}{}{}",
                    ALEPH, MEM, primary_symbol, TAV, SPACE, ALEPH, MEM, secondary_symbol, TAV
                )
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::api::{Accent, HebrewAccent};
    use crate::{PoetryAccent, ProseAccent, PseudoAccent};

    // ── Non-compound: one mark on a placeholder word ────────────────

    /// SofPasuq placement → mark stands after the word: "אםת ׃"
    #[test]
    fn sof_pasuq_mark_follows_the_word() {
        let out = display_cantillation_symbol(HebrewAccent::Pseudo(
            PseudoAccent::SophPasuq, // symbol '׃', placement SofPasuq
        ));
        assert_eq!(out, "אםת ׃");
    }

    /// Paseq placement → same slot as SofPasuq: "אםת ׀"
    #[test]
    fn paseq_mark_follows_the_word() {
        let out = display_cantillation_symbol(HebrewAccent::Pseudo(
            PseudoAccent::Paseq, // symbol '׀', placement Paseq
        ));
        assert_eq!(out, "אםת ׀");
    }

    /// Maqqaph → bridges TWO placeholder words: "אםת־אם"
    #[test]
    fn maqqaph_spans_two_words_without_space() {
        let out = display_cantillation_symbol(HebrewAccent::Pseudo(
            PseudoAccent::Maqqaph, // symbol '־', placement Maqqaph
        ));
        assert_eq!(out, "אםת־אם");
    }

    /// AboveCenter/BelowCenter → mark between ם and ת: "אם֟ת"
    #[test]
    fn center_mark_sits_mid_word() {
        // PazerGadol: '\u{059F}', placement AboveCenter (confirmed in prose tests)
        let out = display_cantillation_symbol(HebrewAccent::Prose(ProseAccent::PazerGadol));
        assert_eq!(out, "אם\u{059F}ת");
    }

    // ── Compounds ───────────────────────────────────────────────────

    /// ContainsPaseq → "אם{primary}ת ׀" — the arm ignores placement
    /// entirely (all applicable primaries are Impositive).
    #[test]
    fn contains_paseq_layout() {
        // Shalshelet: primary '\u{0593}', secondary mark is Paseq
        let out = display_cantillation_symbol(HebrewAccent::Prose(ProseAccent::Shalshelet));
        assert_eq!(out, "אם\u{0593}ת ׀");

        // Legarmeh: primary '\u{05A3}', same arm
        let out = display_cantillation_symbol(HebrewAccent::Prose(ProseAccent::Legarmeh));
        assert_eq!(out, "אם\u{05A3}ת ׀");
    }

    /// Standard compound, secondary mark AboveLeft → mark splits the word
    /// in front: "א{primary}םת{secondary}".
    /// VERIFY: assumes ShenePastin's secondary placement is AboveLeft
    /// (its own tests say "second AboveLeft Postpositive mark"). If your
    /// table says otherwise, move it to the mirror test below.
    #[test]
    fn standard_compound_secondary_above_left() {
        // ShenePastin: primary and secondary are both '\u{05A8}'
        let out = display_cantillation_symbol(HebrewAccent::Prose(ProseAccent::ShenePastin));
        assert_eq!(out, "א\u{05A8}םת\u{05A8}");
    }

    /// CanSpanTwoWords → two full placeholder words separated by SPACE.
    /// The arm hardcodes the layout, so we pin the SHAPE via the accent's
    /// own metadata (its exact codepoints live in the poetry table tests):
    /// "אם{primary}ת אם{secondary}ת"
    #[test]
    fn can_span_two_words_layout() {
        let accent = HebrewAccent::Poetry(PoetryAccent::OlehWeYored);
        let primary = accent.primary_cantillation_mark().symbol;
        let secondary = accent
            .secondary_cantillation_mark()
            .expect("OlehWeYored is CanSpanTwoWords and must carry a secondary mark")
            .symbol;

        let out = display_cantillation_symbol(accent);
        let expected = format!("אם{}ת אם{}ת", primary, secondary);
        assert_eq!(out, expected);
        assert_eq!(out.matches(' ').count(), 1, "exactly one inter-word space");
    }

    // ── Properties over ALL accents ─────────────────────────────────

    /// Guards the two `.expect()` calls in the compound branch:
    /// every compound accent MUST have a secondary mark, or a real
    /// caller would panic at runtime.
    #[test]
    fn every_compound_accent_has_a_secondary_mark() {
        for accent in HebrewAccent::iter() {
            if accent.compound_type().is_some() {
                assert!(
                    accent.secondary_cantillation_mark().is_some(),
                    "{accent:?} is compound but secondary_cantillation_mark() is None"
                );
            }
        }
    }

    /// Non-compound output is a single placeholder word (+ trailing
    /// boundary mark for SofPasuq/Paseq) — never two words.
    #[test]
    fn non_compound_output_shape() {
        for accent in HebrewAccent::iter() {
            if accent.compound_type().is_some() {
                continue;
            }
            let out = display_cantillation_symbol(accent);
            let char_count = out.chars().count();

            assert!(
                char_count == 4 || char_count == 5,
                "{accent:?} produced {char_count} chars: {out:?}"
            );
            if char_count == 5 {
                // 5 chars = 4-letter word + SPACE + boundary mark
                assert_eq!(
                    out.chars().nth(3),
                    Some(SPACE),
                    "{accent:?} 5-char output must be 'word ␣ mark', got {out:?}"
                );
            }
            assert!(
                !out.contains("\u{05C0}") || char_count == 5,
                "{accent:?} non-compound output must not embed a paseq"
            );
        }
    }

    /// Compound output ALWAYS contains the placeholder consonants.
    #[test]
    fn output_always_contains_placeholder_word() {
        for accent in HebrewAccent::iter() {
            let out = display_cantillation_symbol(accent);
            assert!(out.contains(ALEPH), "{accent:?} missing aleph: {out:?}");
            assert!(out.contains(MEM), "{accent:?} missing mem: {out:?}");
            assert!(out.contains(TAV), "{accent:?} missing tav: {out:?}");
        }
    }
}

#[cfg(test)]
mod cantillation_symbol_tests {
    use super::*;
    use crate::accent::PSEUDO_ACCENT_TABLE;
    use crate::api::PseudoAccent;

    /// Build a CantillationSymbol from a pseudo-accent's table entry.
    /// (Pseudo-accents conveniently have no secondary marks, keeping
    /// the sample instances simple; entries from the prose/poetry tables
    /// work identically if needed.)
    fn sym(accent: PseudoAccent) -> CantillationSymbol {
        let entry = &PSEUDO_ACCENT_TABLE[accent.as_index()];
        CantillationSymbol {
            primary_mark: entry.cantillation_symbol.primary_mark,
            secondary_mark: entry.cantillation_symbol.secondary_mark,
        }
    }

    #[test]
    fn debug_output_shows_both_fields() {
        let s = sym(PseudoAccent::SophPasuq);

        let debug = format!("{s:?}");
        assert!(debug.contains("CantillationSymbol"));
        assert!(debug.contains("primary_mark"));
        assert!(debug.contains("secondary_mark"));
        assert!(debug.contains("None")); // pseudo-accents carry no secondary
    }

    #[test]
    fn clone_is_equal_to_original() {
        let original = sym(PseudoAccent::Maqqaph);
        let cloned = original.clone();

        assert_eq!(cloned, original);
    }

    #[test]
    fn copy_leaves_original_usable() {
        let original = sym(PseudoAccent::Paseq);
        let copied = original; // compiles only with Copy

        assert_eq!(copied, original);
        assert_eq!(original, copied);
    }

    #[test]
    fn equality_follows_field_data() {
        assert_eq!(sym(PseudoAccent::SophPasuq), sym(PseudoAccent::SophPasuq));

        // Different accents → different primary metadata → not equal
        assert_ne!(sym(PseudoAccent::SophPasuq), sym(PseudoAccent::Maqqaph));
        assert_ne!(sym(PseudoAccent::Maqqaph), sym(PseudoAccent::Paseq));
    }

    #[test]
    fn equality_compares_referenced_data_not_pointers() {
        // Derived PartialEq on &'static T fields dereferences and
        // compares the POINTED-TO values. Two structs pointing at the
        // same table entry are equal regardless of construction path.
        let a = sym(PseudoAccent::SophPasuq);
        let b = sym(PseudoAccent::SophPasuq);

        assert_eq!(a, b);
        // And the pointers genuinely alias the same static entry:
        assert!(std::ptr::eq(a.primary_mark, b.primary_mark));
    }

    #[test]
    fn hash_agrees_with_equality() {
        use std::collections::hash_map::DefaultHasher;
        use std::hash::{Hash, Hasher};

        let hash = |v: &CantillationSymbol| {
            let mut hasher = DefaultHasher::new();
            v.hash(&mut hasher);
            hasher.finish()
        };

        // Equal values MUST hash equally — the core Hash contract.
        assert_eq!(
            hash(&sym(PseudoAccent::SophPasuq)),
            hash(&sym(PseudoAccent::SophPasuq))
        );
        assert_eq!(
            hash(&sym(PseudoAccent::Maqqaph)),
            hash(&sym(PseudoAccent::Maqqaph))
        );
    }

    #[test]
    fn works_in_hash_set() {
        use std::collections::HashSet;

        let mut set = HashSet::new();
        set.insert(sym(PseudoAccent::SophPasuq));
        set.insert(sym(PseudoAccent::Maqqaph));
        set.insert(sym(PseudoAccent::SophPasuq)); // duplicate collapses

        assert_eq!(set.len(), 2);
        assert!(set.contains(&sym(PseudoAccent::SophPasuq)));
        assert!(set.contains(&sym(PseudoAccent::Maqqaph)));
        assert!(!set.contains(&sym(PseudoAccent::Paseq)));
    }

    // #[test]
    // fn secondary_mark_none_for_all_pseudo_accents() {
    //     for accent in PseudoAccent::ALL {
    //         assert_eq!(
    //             sym(accent).secondary_mark,
    //             None,
    //             "{accent:?} unexpectedly carries a secondary mark"
    //         );
    //     }
    // }
}
