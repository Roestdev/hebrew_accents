/// Tonic/stress relation — linguistic/metrical concept.
///
/// Describes which syllable bears the stress relative to the marked syllable.
/// This is INDEPENDENT from visual [`MarkPlacement`].
///
/// See: https://en.wikipedia.org/wiki/Tiberian_cantillation
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub(crate) enum StressPosition {
    /// Mark sits directly on the stressed syllable
    #[default]
    Impositive,
    /// Mark is on a syllable preceding the stressed one
    Prepositive,
    /// Mark is on a syllable following the stressed one
    Postpositive,
    /// Used for PseudoAccents
    NotApplicable,
}

// impl StressPosition {
//     pub(crate) const fn to_public(self) -> Option<CantillationMarkStressPosition> {
//         match self {
//             StressPosition::Impositive => Some(CantillationMarkStressPosition::Impositive),
//             StressPosition::Postpositive => Some(CantillationMarkStressPosition::Postpositive),
//             StressPosition::Prepositive => Some(CantillationMarkStressPosition::Prepositive),
//             StressPosition::NotApplicable => None,
//         }
//     }
// }

#[cfg(test)]
mod test_usage {
    use crate::CantillationMarkStressPosition;

    use super::*;
    const ALL: [StressPosition; 4] = [
        StressPosition::Impositive,
        StressPosition::Prepositive,
        StressPosition::Postpositive,
        StressPosition::NotApplicable,
    ];

    #[test]
    fn test_usage_in_option_pattern() {
        // StressPosition often wrapped in Option for public API
        let opt_pos: Option<StressPosition> = Some(StressPosition::Impositive);
        let none_opt: Option<StressPosition> = None;

        assert!(opt_pos.is_some());
        assert_eq!(opt_pos.unwrap(), StressPosition::Impositive);
        assert!(none_opt.is_none());
    }

    #[test]
    fn test_usage_with_public_stress_position() {
        for internal in ALL.iter().copied() {
            let public = internal.into();

            // Should always produce valid Option<CantillationMarkStressPosition>
            match public {
                Some(p) => {
                    // Valid public stress position
                    assert!(matches!(
                        p,
                        CantillationMarkStressPosition::Impositive
                            | CantillationMarkStressPosition::Prepositive
                            | CantillationMarkStressPosition::Postpositive
                    ));
                }
                None => {
                    // Only NotApplicable produces None
                    assert_eq!(internal, StressPosition::NotApplicable);
                }
            }
        }
    }
}

#[cfg(test)]
mod test_derivable_traits {
    use super::*;

    const COUNT: usize = match StressPosition::Impositive {
        StressPosition::Impositive
        | StressPosition::Prepositive
        | StressPosition::Postpositive
        | StressPosition::NotApplicable => 4,
    };
    const ALL: [StressPosition; COUNT] = [
        StressPosition::Impositive,
        StressPosition::Prepositive,
        StressPosition::Postpositive,
        StressPosition::NotApplicable,
    ];

    // helper, used to test Copy trait
    fn take_ownership(value: StressPosition) -> StressPosition {
        value
    }

    // The trait bound itself is part of the (internal) API contract.
    #[test]
    fn trait_bounds_hold() {
        fn assert_traits<T: std::fmt::Debug + Clone + Copy + PartialEq + Eq + std::hash::Hash>() {}
        assert_traits::<StressPosition>();
    }

    /// Derived Debug prints the bare variant name.
    #[test]
    fn debug_prints_variant_name() {
        assert_eq!(format!("{:?}", StressPosition::Impositive), "Impositive");
        assert_eq!(format!("{:?}", StressPosition::Prepositive), "Prepositive");
        assert_eq!(
            format!("{:?}", StressPosition::Postpositive),
            "Postpositive"
        );
        assert_eq!(
            format!("{:?}", StressPosition::NotApplicable),
            "NotApplicable"
        );
    }

    #[test]
    fn debug_pretty_print_variant_name() {
        assert_eq!(format!("{:#?}", StressPosition::Impositive), "Impositive");
        assert_eq!(
            format!("{:#?}", StressPosition::NotApplicable),
            "NotApplicable"
        );
    }

    // Clone only
    #[test]
    fn stress_position_is_clone() {
        fn requires_clone<T: Clone>(_: T) {}
        fn requires_clone_via_generic<T: Clone>(v: T) -> T {
            v.clone()
        }

        requires_clone(StressPosition::Postpositive);
        // Clone works through a generic bound:
        let cloned = requires_clone_via_generic(StressPosition::Impositive);
        assert_eq!(cloned, StressPosition::Impositive);
    }

    // Copy only
    #[test]
    fn copy_semantics_allow_reuse_after_by_value_use() {
        let original = StressPosition::Impositive;

        // Pass by value: would move a non-Copy type.
        let returned = take_ownership(original);

        // Original is still usable afterwards
        // — proof that a copy, not a move, happened.
        assert_eq!(original, StressPosition::Impositive);
        assert_eq!(returned, original);
    }

    // Clone and Copy
    #[test]
    fn clone_and_copy_semantics() {
        let original = StressPosition::Prepositive;
        let copied = original; // Copy: moved AND original still valid
        let cloned = original.clone();
        assert_eq!(copied, original);
        assert_eq!(cloned, original);
    }

    #[test]
    fn clone_produces_equal_value() {
        for position in ALL {
            let cloned = position.clone();
            assert_eq!(cloned, position);
            // And since it's Copy, the "moved" original is still usable:
            let copied = position;
            assert_eq!(copied, position);
        }
    }

    // PartialEq
    #[test]
    fn eq_holds_for_identical_variants() {
        for position in ALL {
            assert_eq!(position, position);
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

    // Hash
    use std::collections::hash_map::DefaultHasher;
    use std::collections::HashSet;
    use std::hash::{Hash, Hasher};

    /// Helper: hash one value into a u64.
    fn hash_of(value: &StressPosition) -> u64 {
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
        for position in ALL {
            set.insert(position);
            set.insert(position); // duplicate ignored
        }

        assert_eq!(set.len(), COUNT);
        for position in ALL {
            assert!(set.contains(&position));
        }
    }

    #[test]
    fn works_as_hash_map_key() {
        use std::collections::HashMap;

        let mut counts: HashMap<StressPosition, usize> = HashMap::new();
        for position in ALL {
            *counts.entry(position).or_insert(0) += 1;
            *counts.entry(position).or_insert(0) += 1;
        }

        assert_eq!(counts.len(), COUNT);
        for position in ALL {
            assert_eq!(counts[&position], 2);
        }
    }
    // Default
    #[test]
    fn default_is_impositive() {
        assert_eq!(StressPosition::default(), StressPosition::Impositive);
        let defaulted: StressPosition = Default::default();
        assert_eq!(defaulted, StressPosition::Impositive);
    }
}
