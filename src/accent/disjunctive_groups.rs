use crate::Tier;

/// Full Futato hierarchy classification with prose/poetry distinction.
///
/// **Internal use only**—do not rely on this accenttype publicly as it may change
/// without semver warning. Use [`super::Tier`] instead.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub(crate) enum DisjunctiveGroup {
    ProseTier1, // Fixed variants, no number needed
    ProseTier2,
    ProseTier3,
    ProseTier4,
    PoetryTier1,
    PoetryTier2,
    PoetryTier3, // Max tier differs between systems
}

impl From<DisjunctiveGroup> for Tier {
    fn from(internal: DisjunctiveGroup) -> Tier {
        match internal {
            DisjunctiveGroup::ProseTier1 | DisjunctiveGroup::PoetryTier1 => Tier::Tier1,
            DisjunctiveGroup::ProseTier2 | DisjunctiveGroup::PoetryTier2 => Tier::Tier2,
            DisjunctiveGroup::ProseTier3 | DisjunctiveGroup::PoetryTier3 => Tier::Tier3,
            DisjunctiveGroup::ProseTier4 => Tier::Tier4,
        }
    }
}

#[cfg(test)]
mod test_from_trait {
    use super::*;

    #[test]
    fn from_maps_every_group_to_its_tier() {
        let expected = [
            (DisjunctiveGroup::ProseTier1, Tier::Tier1),
            (DisjunctiveGroup::ProseTier2, Tier::Tier2),
            (DisjunctiveGroup::ProseTier3, Tier::Tier3),
            (DisjunctiveGroup::ProseTier4, Tier::Tier4),
            (DisjunctiveGroup::PoetryTier1, Tier::Tier1),
            (DisjunctiveGroup::PoetryTier2, Tier::Tier2),
            (DisjunctiveGroup::PoetryTier3, Tier::Tier3),
        ];
        for (group, tier) in expected {
            assert_eq!(Tier::from(group), tier, "{group:?}");
        }
    }
}
#[cfg(test)]
mod test_derivable_traits {
    use super::*;

    const COUNT: usize = match DisjunctiveGroup::ProseTier1 {
        DisjunctiveGroup::ProseTier1
        | DisjunctiveGroup::ProseTier2
        | DisjunctiveGroup::ProseTier3
        | DisjunctiveGroup::ProseTier4
        | DisjunctiveGroup::PoetryTier1
        | DisjunctiveGroup::PoetryTier2
        | DisjunctiveGroup::PoetryTier3 => 7,
    };
    const ALL: [DisjunctiveGroup; COUNT] = [
        DisjunctiveGroup::ProseTier1,
        DisjunctiveGroup::ProseTier2,
        DisjunctiveGroup::ProseTier3,
        DisjunctiveGroup::ProseTier4,
        DisjunctiveGroup::PoetryTier1,
        DisjunctiveGroup::PoetryTier2,
        DisjunctiveGroup::PoetryTier3,
    ];

    // helper, used to test Copy trait
    fn take_ownership(value: DisjunctiveGroup) -> DisjunctiveGroup {
        value
    }

    // The trait bound itself is part of the (internal) API contract.
    #[test]
    fn trait_bounds_hold() {
        fn assert_traits<T: std::fmt::Debug + Clone + Copy + PartialEq + Eq + std::hash::Hash>() {}
        assert_traits::<DisjunctiveGroup>();
    }

    /// Derived Debug prints the bare variant name.
    #[test]
    fn debug_prints_variant_name() {
        assert_eq!(format!("{:?}", DisjunctiveGroup::ProseTier1), "ProseTier1");
        assert_eq!(format!("{:?}", DisjunctiveGroup::ProseTier2), "ProseTier2");
        assert_eq!(format!("{:?}", DisjunctiveGroup::ProseTier3), "ProseTier3");
        assert_eq!(format!("{:?}", DisjunctiveGroup::ProseTier4), "ProseTier4");
        assert_eq!(
            format!("{:?}", DisjunctiveGroup::PoetryTier1),
            "PoetryTier1"
        );
        assert_eq!(
            format!("{:?}", DisjunctiveGroup::PoetryTier2),
            "PoetryTier2"
        );
        assert_eq!(
            format!("{:?}", DisjunctiveGroup::PoetryTier3),
            "PoetryTier3"
        );
    }

    #[test]
    fn debug_pretty_print_variant_name() {
        assert_eq!(format!("{:#?}", DisjunctiveGroup::ProseTier1), "ProseTier1");
        assert_eq!(
            format!("{:#?}", DisjunctiveGroup::PoetryTier3),
            "PoetryTier3"
        );
    }

    // Clone only
    #[test]
    fn disjunctive_group_is_clone() {
        fn requires_clone<T: Clone>(_: T) {}
        fn requires_clone_via_generic<T: Clone>(v: T) -> T {
            v.clone()
        }

        requires_clone(DisjunctiveGroup::PoetryTier3);
        // Clone works through a generic bound:
        let cloned = requires_clone_via_generic(DisjunctiveGroup::ProseTier1);
        assert_eq!(cloned, DisjunctiveGroup::ProseTier1);
    }

    // Copy only
    #[test]
    fn copy_semantics_allow_reuse_after_by_value_use() {
        let original = DisjunctiveGroup::ProseTier1;

        // Pass by value: would move a non-Copy type.
        let returned = take_ownership(original);

        // Original is still usable afterwards
        // — proof that a copy, not a move, happened.
        assert_eq!(original, DisjunctiveGroup::ProseTier1);
        assert_eq!(returned, original);
    }

    // Clone and Copy
    #[test]
    fn clone_and_copy_semantics() {
        let original = DisjunctiveGroup::PoetryTier2;
        let copied = original; // Copy: moved AND original still valid
        let cloned = original.clone();
        assert_eq!(copied, original);
        assert_eq!(cloned, original);
    }

    #[test]
    fn clone_produces_equal_value() {
        for group in ALL {
            let cloned = group.clone();
            assert_eq!(cloned, group);
            // And since it's Copy, the "moved" original is still usable:
            let copied = group;
            assert_eq!(copied, group);
        }
    }

    // PartialEq
    #[test]
    fn eq_holds_for_identical_variants() {
        for group in ALL {
            assert_eq!(group, group);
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
    fn hash_of(value: &DisjunctiveGroup) -> u64 {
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
        for group in ALL {
            set.insert(group);
            set.insert(group); // duplicate ignored
        }

        assert_eq!(set.len(), COUNT);
        for group in ALL {
            assert!(set.contains(&group));
        }
    }

    #[test]
    fn works_as_hash_map_key() {
        use std::collections::HashMap;

        let mut counts: HashMap<DisjunctiveGroup, usize> = HashMap::new();
        for group in ALL {
            *counts.entry(group).or_insert(0) += 1;
            *counts.entry(group).or_insert(0) += 1;
        }

        assert_eq!(counts.len(), COUNT);
        for group in ALL {
            assert_eq!(counts[&group], 2);
        }
    }
}
