// TODO test_impl
use crate::api::AlternateNames;

/// Optional alternate naming for an accent in the BHS
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct InternalAlternateNames {
    /// Hebrew name of the accent
    pub(crate) hebrew_name: &'static str,
    /// Meaning of the Hebrew name
    pub(crate) hebrew_concept: &'static str,
    /// Transliterated according the file `TRANSLITERATION.md`
    pub(crate) english_name: &'static str,
    /// Transliterated according `SBL Academic`
    pub(crate) sbl_academic: &'static str,
}

// Conversion from internal to public type
impl From<InternalAlternateNames> for AlternateNames {
    fn from(privnames: InternalAlternateNames) -> Self {
        AlternateNames {
            hebrew_name: privnames.hebrew_name,
            hebrew_concept: privnames.hebrew_concept,
            english_name: privnames.english_name,
            sbl_academic: privnames.sbl_academic,
        }
    }
}
#[cfg(test)]
mod tests_internal_alternate_names_conversion {
    use super::*;
    // Adjust to your actual module paths if `AlternateNames` is re-exported elsewhere:
    // use crate::AlternateNames;

    #[test]
    fn from_converts_every_field() {
        let internal = InternalAlternateNames {
            hebrew_name: "קַדְמָא",
            hebrew_concept: "antiquity or a former state",
            english_name: "Qadma",
            sbl_academic: "qadmāʾ",
        };

        let public: AlternateNames = AlternateNames::from(internal);

        assert_eq!(public.hebrew_name, "קַדְמָא");
        assert_eq!(public.hebrew_concept, "antiquity or a former state");
        assert_eq!(public.english_name, "Qadma");
        assert_eq!(public.sbl_academic, "qadmāʾ");
    }

    #[test]
    fn from_via_into_is_equivalent() {
        let internal = InternalAlternateNames {
            hebrew_name: "טֶרֶס",
            hebrew_concept: "a boundary or border",
            english_name: "Teres",
            sbl_academic: "ṭeres",
        };

        // The blanket impl guarantees `.into()` matches `.from()` exactly.
        let via_into: AlternateNames = internal.into();
        let via_from = AlternateNames::from(InternalAlternateNames {
            hebrew_name: "טֶרֶס",
            hebrew_concept: "a boundary or border",
            english_name: "Teres",
            sbl_academic: "ṭeres",
        });

        assert_eq!(via_into, via_from);
    }

    #[test]
    fn conversion_is_total_for_arbitrary_values() {
        // Not restricted to table-sourced names — any value converts.
        let weird = InternalAlternateNames {
            hebrew_name: "",
            hebrew_concept: "multi\nline\tvalue",
            english_name: "Ünïcödé Nämé",
            sbl_academic: "ˈweɪərd",
        };

        let public: AlternateNames = AlternateNames::from(weird);

        assert_eq!(public.hebrew_name, "");
        assert_eq!(public.hebrew_concept, "multi\nline\tvalue");
        assert_eq!(public.english_name, "Ünïcödé Nämé");
        assert_eq!(public.sbl_academic, "ˈweɪərd");
    }

    #[test]
    fn converted_value_is_independent() {
        // & str fields mean there is no heap data to share, but the test
        // pins the semantic: converting twice yields equal, standalone values.
        let internal = InternalAlternateNames {
            hebrew_name: "קַרְנֵי פָרָה",
            hebrew_concept: "horns of a cow",
            english_name: "Qarne Pharah",
            sbl_academic: "qarnê pārâ",
        };

        let a: AlternateNames = AlternateNames::from(internal);
        let b: AlternateNames = AlternateNames::from(internal); // internal is Copy

        assert_eq!(a, b);
    }
}

#[cfg(test)]
mod test_for_derived_traits {
    use super::*;

    /// A representative instance plus one differing value per field,
    /// so inequality tests can vary a single field at a time.
    fn sample() -> InternalAlternateNames {
        InternalAlternateNames {
            hebrew_name: "קַדְמָא",
            hebrew_concept: "antiquity or a former state",
            english_name: "Qadma",
            sbl_academic: "qadmāʾ",
        }
    }

    #[test]
    fn debug_output_contains_all_fields() {
        let debug = format!("{:?}", sample());

        assert!(debug.contains("InternalAlternateNames"));
        assert!(debug.contains("hebrew_name"));
        assert!(debug.contains("קַדְמָא"));
        assert!(debug.contains("Qadma"));
        assert!(debug.contains("qadmāʾ"));
    }

    #[test]
    fn clone_is_equal_to_original() {
        let original = sample();
        let cloned = original.clone();

        assert_eq!(cloned, original);
    }

    #[test]
    fn copy_leaves_original_usable() {
        let original = sample();
        let copied = original; // no move — compiles only with Copy

        assert_eq!(copied, original);
        assert_eq!(original, copied);
    }

    #[test]
    fn equality_is_by_field_values() {
        assert_eq!(sample(), sample());

        // Changing ANY single field breaks equality — proves the derived
        // impl compares all four fields, not a subset.
        let base = sample();

        let diff_hebrew = InternalAlternateNames {
            hebrew_name: "אַחֵר",
            ..base
        };
        let diff_concept = InternalAlternateNames {
            hebrew_concept: "other",
            ..base
        };
        let diff_english = InternalAlternateNames {
            english_name: "Other",
            ..base
        };
        let diff_sbl = InternalAlternateNames {
            sbl_academic: "ʾaḥēr",
            ..base
        };

        assert_ne!(diff_hebrew, base);
        assert_ne!(diff_concept, base);
        assert_ne!(diff_english, base);
        assert_ne!(diff_sbl, base);
    }

    #[test]
    fn hash_agrees_with_equality() {
        use std::collections::hash_map::DefaultHasher;
        use std::hash::{Hash, Hasher};

        let hash = |v: &InternalAlternateNames| {
            let mut hasher = DefaultHasher::new();
            v.hash(&mut hasher);
            hasher.finish()
        };

        // Equal values MUST hash equally — the core Hash contract.
        assert_eq!(hash(&sample()), hash(&sample()));
    }

    #[test]
    fn works_in_hash_set() {
        use std::collections::HashSet;

        let mut set = HashSet::new();
        set.insert(sample());
        set.insert(sample()); // equal duplicate — collapses

        assert_eq!(set.len(), 1);
        assert!(set.contains(&sample()));
    }

    #[test]
    fn trait_bounds_hold() {
        fn assert_traits<T: std::fmt::Debug + Clone + Copy + PartialEq + Eq + std::hash::Hash>() {}
        assert_traits::<InternalAlternateNames>();
    }
}
