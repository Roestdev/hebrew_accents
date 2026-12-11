use crate::CantillationMarkPlacement;

/// Canonical position representation for Hebrew cantillation marks.
///
/// Encodes both spatial positions (above/below × left/center/right)
/// and special semantic markers (Maqqaf, Sof Pasuq, Paseq).
///
/// ## Usage
/// - **Grid positions (0-4)**: Standard placement relative to base consonant
/// - **Special positions (5-7)**: Semantic overrides that bypass normal grid
///
/// ## Notes
/// The position `BelowLeft` is not used by any accent!
///
/// All values are compile-time constants in static registries.
/// No heap allocation or runtime construction required.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(u8)]
pub(crate) enum MarkPlacement {
    /// Above the baseline, left of the consonant
    AboveLeft = 0,
    /// Above the baseline, centered on the consonant
    #[default]
    AboveCenter = 1,
    /// Above the baseline, right of the consonant
    AboveRight = 2,
    // Below the baseline, left of the consonant
    // BelowLeft = 3,
    /// Below the baseline, centered on the consonant
    BelowCenter = 3,
    /// Below the baseline, right of the consonant
    BelowRight = 4,
    /// End-of-verse marker (Sof Pasuq — ׃)
    SofPasuq = 5,
    /// Inter-word connector (Maqqaf — ֿ)
    Maqqaph = 6,
    /// Visual separator (Paseq — ֊)
    Paseq = 7,
}

// Conversion from internal to public type
impl From<MarkPlacement> for CantillationMarkPlacement {
    fn from(pos: MarkPlacement) -> Self {
        use CantillationMarkPlacement as Public;
        use MarkPlacement as Internal;

        match pos {
            Internal::AboveLeft => Public::AboveLeft,
            Internal::AboveCenter => Public::AboveCenter,
            Internal::AboveRight => Public::AboveRight,
            //Internal::BelowLeft => Public::BelowLeft,
            Internal::BelowCenter => Public::BelowCenter,
            Internal::BelowRight => Public::BelowRight,
            Internal::SofPasuq => Public::SofPasuq,
            Internal::Maqqaph => Public::Maqqaph,
            Internal::Paseq => Public::Paseq,
        }
    }
}

#[cfg(test)]
mod test_from_trait {
    use super::*;

    #[test]
    fn from_maps_every_priv_mark_placement_to_its_api_type() {
        let expected: [(MarkPlacement, CantillationMarkPlacement); 8] = [
            (
                MarkPlacement::AboveLeft,
                CantillationMarkPlacement::AboveLeft,
            ),
            (
                MarkPlacement::AboveCenter,
                CantillationMarkPlacement::AboveCenter,
            ),
            (
                MarkPlacement::AboveRight,
                CantillationMarkPlacement::AboveRight,
            ),
            (
                MarkPlacement::BelowCenter,
                CantillationMarkPlacement::BelowCenter,
            ),
            (
                MarkPlacement::BelowRight,
                CantillationMarkPlacement::BelowRight,
            ),
            (MarkPlacement::SofPasuq, CantillationMarkPlacement::SofPasuq),
            (MarkPlacement::Maqqaph, CantillationMarkPlacement::Maqqaph),
            (MarkPlacement::Paseq, CantillationMarkPlacement::Paseq),
        ];
        for (priv_category, api_category) in expected {
            assert_eq!(
                CantillationMarkPlacement::from(priv_category),
                api_category,
                "{priv_category:?}"
            );
        }
    }
}

#[cfg(test)]
mod test_derivable_traits {
    use super::*;

    const COUNT: usize = match MarkPlacement::AboveLeft {
        MarkPlacement::AboveLeft
        | MarkPlacement::AboveCenter
        | MarkPlacement::AboveRight
        | MarkPlacement::BelowCenter
        | MarkPlacement::BelowRight
        | MarkPlacement::SofPasuq
        | MarkPlacement::Maqqaph
        | MarkPlacement::Paseq => 8,
    };
    const ALL: [MarkPlacement; COUNT] = [
        MarkPlacement::AboveLeft,
        MarkPlacement::AboveCenter,
        MarkPlacement::AboveRight,
        MarkPlacement::BelowCenter,
        MarkPlacement::BelowRight,
        MarkPlacement::SofPasuq,
        MarkPlacement::Maqqaph,
        MarkPlacement::Paseq,
    ];

    // helper, used to test Copy trait
    fn take_ownership(value: MarkPlacement) -> MarkPlacement {
        value
    }

    // The trait bound itself is part of the (internal) API contract.
    #[test]
    fn trait_bounds_hold() {
        fn assert_traits<T: std::fmt::Debug + Clone + Copy + PartialEq + Eq + std::hash::Hash>() {}
        assert_traits::<MarkPlacement>();
    }

    /// Derived Debug prints the bare variant name.
    #[test]
    fn debug_prints_variant_name() {
        assert_eq!(format!("{:?}", MarkPlacement::AboveLeft), "AboveLeft");
        assert_eq!(format!("{:?}", MarkPlacement::AboveCenter), "AboveCenter");
        assert_eq!(format!("{:?}", MarkPlacement::AboveRight), "AboveRight");
        assert_eq!(format!("{:?}", MarkPlacement::BelowCenter), "BelowCenter");
        assert_eq!(format!("{:?}", MarkPlacement::BelowRight), "BelowRight");
        assert_eq!(format!("{:?}", MarkPlacement::SofPasuq), "SofPasuq");
        assert_eq!(format!("{:?}", MarkPlacement::Maqqaph), "Maqqaph");
        assert_eq!(format!("{:?}", MarkPlacement::Paseq), "Paseq");
    }

    #[test]
    fn debug_pretty_print_variant_name() {
        assert_eq!(format!("{:#?}", MarkPlacement::AboveLeft), "AboveLeft");
        assert_eq!(format!("{:#?}", MarkPlacement::Paseq), "Paseq");
    }

    // Clone only
    #[test]
    fn mark_placement_is_clone() {
        fn requires_clone<T: Clone>(_: T) {}
        fn requires_clone_via_generic<T: Clone>(v: T) -> T {
            v.clone()
        }

        requires_clone(MarkPlacement::BelowRight);
        // Clone works through a generic bound:
        let cloned = requires_clone_via_generic(MarkPlacement::AboveLeft);
        assert_eq!(cloned, MarkPlacement::AboveLeft);
    }

    // Copy only
    #[test]
    fn copy_semantics_allow_reuse_after_by_value_use() {
        let original = MarkPlacement::AboveLeft;

        // Pass by value: would move a non-Copy type.
        let returned = take_ownership(original);

        // Original is still usable afterwards
        // — proof that a copy, not a move, happened.
        assert_eq!(original, MarkPlacement::AboveLeft);
        assert_eq!(returned, original);
    }

    // Clone and Copy
    #[test]
    fn clone_and_copy_semantics() {
        let original = MarkPlacement::BelowCenter;
        let copied = original; // Copy: moved AND original still valid
        let cloned = original.clone();
        assert_eq!(copied, original);
        assert_eq!(cloned, original);
    }

    #[test]
    fn clone_produces_equal_value() {
        for placement in ALL {
            let cloned = placement.clone();
            assert_eq!(cloned, placement);
            // And since it's Copy, the "moved" original is still usable:
            let copied = placement;
            assert_eq!(copied, placement);
        }
    }

    // PartialEq
    #[test]
    fn eq_holds_for_identical_variants() {
        for placement in ALL {
            assert_eq!(placement, placement);
        }
    }

    #[test]
    fn ne_holds_for_distinct_variants() {
        // Every pair of distinct variants must compare unequal.
        for (i, a) in ALL.iter().enumerate() {
            for b in ALL.iter().skip(i + 1) {
                assert_ne!(a, b, "{a:?} must not equal {b:?}");
            }
        }
    }

    // Default
    #[test]
    fn default_is_above_center() {
        assert_eq!(MarkPlacement::default(), MarkPlacement::AboveCenter);
        let defaulted: MarkPlacement = Default::default();
        assert_eq!(defaulted, MarkPlacement::AboveCenter);
    }

    // Hash
    use std::collections::hash_map::DefaultHasher;
    use std::collections::HashSet;
    use std::hash::{Hash, Hasher};

    /// Helper: hash one value into a u64.
    fn hash_of(value: &MarkPlacement) -> u64 {
        let mut hasher = DefaultHasher::new();
        value.hash(&mut hasher);
        hasher.finish()
    }

    #[test]
    fn hash_is_deterministic_for_each_variant() {
        // Same value, hashed twice through separate hashers,
        // must produce identical hashes.
        for value in ALL {
            assert_eq!(
                hash_of(&value),
                hash_of(&value),
                "{value:?} must hash identically on repeated hashing"
            );
        }
    }

    #[test]
    fn equal_values_have_equal_hashes() {
        // The Hash/PartialEq contract: a == b implies hash(a) == hash(b).
        // For Copy unit variants this reduces to hashing each variant twice.
        for value in ALL {
            assert_eq!(hash_of(&value), hash_of(&value.clone()));
        }
    }

    #[test]
    fn different_variants_produce_distinct_hashes() {
        // Not required by the Hash contract (collisions are legal in
        // general), but for a tiny fieldless enum a collision between
        // two variants would make the derived impl suspicious.
        for (i, a) in ALL.iter().enumerate() {
            for b in ALL.iter().skip(i + 1) {
                assert_ne!(
                    hash_of(a),
                    hash_of(b),
                    "derived hash should distinguish {a:?} from {b:?}"
                );
            }
        }
    }

    #[test]
    fn works_in_hash_set() {
        let mut set = HashSet::new();
        for placement in ALL {
            set.insert(placement);
            set.insert(placement); // duplicate ignored
        }

        assert_eq!(set.len(), COUNT);
        for placement in ALL {
            assert!(set.contains(&placement));
        }
    }

    #[test]
    fn works_as_hash_map_key() {
        use std::collections::HashMap;

        let mut counts: HashMap<MarkPlacement, usize> = HashMap::new();
        for placement in ALL {
            *counts.entry(placement).or_insert(0) += 1;
            *counts.entry(placement).or_insert(0) += 1;
        }

        assert_eq!(counts.len(), COUNT);
        for placement in ALL {
            assert_eq!(counts[&placement], 2);
        }
    }
}
