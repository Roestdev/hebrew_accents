use crate::api::AccentCategory;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum InternalAccentCategory {
    /// accents that separate words
    Disjunctive,
    /// accents that connect words
    Conjunctive,
}

impl From<InternalAccentCategory> for AccentCategory {
    fn from(internal: InternalAccentCategory) -> Self {
        match internal {
            InternalAccentCategory::Disjunctive => AccentCategory::Disjunctive,
            InternalAccentCategory::Conjunctive => AccentCategory::Conjunctive,
        }
    }
}

#[cfg(test)]
mod test_from_trait {
    use super::*;

    #[test]
    fn from_maps_every_priv_category_to_its_api_category() {
        let expected: [(InternalAccentCategory, AccentCategory); 2] = [
            (
                InternalAccentCategory::Disjunctive,
                AccentCategory::Disjunctive,
            ),
            (
                InternalAccentCategory::Conjunctive,
                AccentCategory::Conjunctive,
            ),
        ];
        for (priv_category, api_category) in expected {
            assert_eq!(
                AccentCategory::from(priv_category),
                api_category,
                "{priv_category:?}"
            );
        }
    }
}

#[cfg(test)]
mod test_derivable_traits {
    use super::*;

    const COUNT: usize = match InternalAccentCategory::Disjunctive {
        InternalAccentCategory::Disjunctive | InternalAccentCategory::Conjunctive => 2,
    };
    const ALL: [InternalAccentCategory; COUNT] = [
        InternalAccentCategory::Disjunctive,
        InternalAccentCategory::Conjunctive,
    ];

    // helper
    fn take_ownership(value: InternalAccentCategory) -> InternalAccentCategory {
        value
    }

    // The trait bound itself is part of the (internal) API contract.
    #[test]
    fn trait_bounds_hold() {
        fn assert_traits<T: std::fmt::Debug + Clone + Copy + PartialEq + Eq + std::hash::Hash>() {}
        assert_traits::<InternalAccentCategory>();
    }

    /// Derived Debug prints the bare variant name.
    #[test]
    fn debug_prints_variant_name() {
        let d = format!("{:?}", InternalAccentCategory::Disjunctive);
        let c = format!("{:?}", InternalAccentCategory::Conjunctive);
        assert_eq!(d, "Disjunctive");
        assert_eq!(c, "Conjunctive");
    }
    #[test]
    fn debug_pretty_print_variant_name() {
        let pretty_d = format!("{:#?}", InternalAccentCategory::Disjunctive);
        let pretty_c = format!("{:#?}", InternalAccentCategory::Conjunctive);
        assert!(pretty_d.contains("Disjunctive"));
        assert!(pretty_c.contains("Conjunctive"));
    }

    // Clone only
    #[test]
    fn internal_accent_category_is_clone() {
        fn requires_clone<T: Clone>(_: T) {}
        fn requires_clone_via_generic<T: Clone>(v: T) -> T {
            v.clone()
        }

        requires_clone(InternalAccentCategory::Conjunctive);
        // Clone works through a generic bound:
        let cloned = requires_clone_via_generic(InternalAccentCategory::Disjunctive);
        assert_eq!(cloned, InternalAccentCategory::Disjunctive);
    }

    // Copy only
    #[test]
    fn copy_semantics_allow_reuse_after_by_value_use() {
        let original = InternalAccentCategory::Disjunctive;

        // Pass by value: would move a non-Copy type.
        let returned = take_ownership(original);

        // Original is still usable afterwards
        // — proof that a copy, not a move, happened.
        assert_eq!(original, InternalAccentCategory::Disjunctive);
        assert_eq!(returned, original);
    }
    // Clone and Copy
    #[test]
    fn clone_and_copy_semantics() {
        let original = InternalAccentCategory::Disjunctive;
        let copied = original; // Copy: moved AND original still valid
        let cloned = original.clone();
        assert_eq!(copied, original);
        assert_eq!(cloned, original);
    }
    #[test]
    fn clone_produces_equal_value() {
        for category in [
            InternalAccentCategory::Disjunctive,
            InternalAccentCategory::Conjunctive,
        ] {
            let cloned = category.clone();
            assert_eq!(cloned, category);
            // And since it's Copy, the "moved" original is still usable:
            let copied = category;
            assert_eq!(copied, category);
        }
    }

    // PartialEq
    #[test]
    fn eq_holds_for_identical_variants() {
        assert_eq!(
            InternalAccentCategory::Disjunctive,
            InternalAccentCategory::Disjunctive
        );
        assert_eq!(
            InternalAccentCategory::Conjunctive,
            InternalAccentCategory::Conjunctive
        );
    }

    #[test]
    fn ne_holds_for_distinct_variants() {
        assert_ne!(
            InternalAccentCategory::Disjunctive,
            InternalAccentCategory::Conjunctive
        );
        assert_ne!(
            InternalAccentCategory::Conjunctive,
            InternalAccentCategory::Disjunctive
        );
    }

    // Hash
    use std::collections::hash_map::DefaultHasher;
    use std::collections::HashSet;
    use std::hash::{Hash, Hasher};

    /// Helper: hash one value into a u64.
    fn hash_of(value: &InternalAccentCategory) -> u64 {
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
        assert_ne!(
            hash_of(&InternalAccentCategory::Disjunctive),
            hash_of(&InternalAccentCategory::Conjunctive),
            "derived hash should distinguish the two variants"
        );
    }

    #[test]
    fn works_in_hash_set() {
        let mut set = HashSet::new();
        set.insert(InternalAccentCategory::Disjunctive);
        set.insert(InternalAccentCategory::Disjunctive); // duplicate ignored
        set.insert(InternalAccentCategory::Conjunctive);

        assert_eq!(set.len(), 2);
        assert!(set.contains(&InternalAccentCategory::Disjunctive));
        assert!(set.contains(&InternalAccentCategory::Conjunctive));
    }

    #[test]
    fn works_as_hash_map_key() {
        use std::collections::HashMap;

        let mut counts: HashMap<InternalAccentCategory, usize> = HashMap::new();
        *counts
            .entry(InternalAccentCategory::Disjunctive)
            .or_insert(0) += 1;
        *counts
            .entry(InternalAccentCategory::Disjunctive)
            .or_insert(0) += 1;
        *counts
            .entry(InternalAccentCategory::Conjunctive)
            .or_insert(0) += 1;

        assert_eq!(counts[&InternalAccentCategory::Disjunctive], 2);
        assert_eq!(counts[&InternalAccentCategory::Conjunctive], 1);
    }
}
