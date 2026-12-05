// TODO test_impl
use crate::api::CompoundType;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum InternalCompoundType {
    /// Indicates a normal compound accent
    /// Meaning it consists of two accent marks and sits on one word only
    Standard,
    /// Indicates that the compound accent contains a Paseq
    /// Meaning the second accent mark is a Paseq
    ContainsPaseq,
    /// Indicates that the compound accent can span two words (or one word)
    CanSpanTwoWords,
}
impl From<InternalCompoundType> for CompoundType {
    fn from(internal: InternalCompoundType) -> Self {
        match internal {
            InternalCompoundType::Standard => CompoundType::Standard,
            InternalCompoundType::ContainsPaseq => CompoundType::ContainsPaseq,
            InternalCompoundType::CanSpanTwoWords => CompoundType::CanSpanTwoWords,
        }
    }
}

#[cfg(test)]
mod test_derivable_traits {
    use super::*;

    const COUNT: usize = match InternalCompoundType::Standard {
        InternalCompoundType::Standard
        | InternalCompoundType::ContainsPaseq
        | InternalCompoundType::CanSpanTwoWords => 3,
    };
    const ALL: [InternalCompoundType; COUNT] = [
        InternalCompoundType::Standard,
        InternalCompoundType::ContainsPaseq,
        InternalCompoundType::CanSpanTwoWords,
    ];

    // helper, used to test Copy trait
    fn take_ownership(value: InternalCompoundType) -> InternalCompoundType {
        value
    }

    // The trait bound itself is part of the (internal) API contract.
    #[test]
    fn trait_bounds_hold() {
        fn assert_traits<T: std::fmt::Debug + Clone + Copy + PartialEq + Eq + std::hash::Hash>() {}
        assert_traits::<InternalCompoundType>();
    }

    /// Derived Debug prints the bare variant name.
    #[test]
    fn debug_prints_variant_name() {
        let s = format!("{:?}", InternalCompoundType::Standard);
        let cstw = format!("{:?}", InternalCompoundType::CanSpanTwoWords);
        let cp = format!("{:?}", InternalCompoundType::ContainsPaseq);
        assert_eq!(s, "Standard");
        assert_eq!(cstw, "CanSpanTwoWords");
        assert_eq!(cp, "ContainsPaseq");
    }
    #[test]
    fn debug_pretty_print_variant_name() {
        let pretty_s = format!("{:#?}", InternalCompoundType::Standard);
        let pretty_cstw = format!("{:#?}", InternalCompoundType::CanSpanTwoWords);
        let pretty_cp = format!("{:#?}", InternalCompoundType::ContainsPaseq);
        assert_eq!(pretty_s, "Standard");
        assert_eq!(pretty_cstw, "CanSpanTwoWords");
        assert_eq!(pretty_cp, "ContainsPaseq");
    }

    // Clone only
    #[test]
    fn internal_accent_category_is_clone() {
        fn requires_clone<T: Clone>(_: T) {}
        fn requires_clone_via_generic<T: Clone>(v: T) -> T {
            v.clone()
        }

        requires_clone(InternalCompoundType::ContainsPaseq);
        // Clone works through a generic bound:
        let cloned = requires_clone_via_generic(InternalCompoundType::Standard);
        assert_eq!(cloned, InternalCompoundType::Standard);
    }

    // Copy only
    #[test]
    fn copy_semantics_allow_reuse_after_by_value_use() {
        let original = InternalCompoundType::Standard;

        // Pass by value: would move a non-Copy type.
        let returned = take_ownership(original);

        // Original is still usable afterwards
        // — proof that a copy, not a move, happened.
        assert_eq!(original, InternalCompoundType::Standard);
        assert_eq!(returned, original);
    }
    // Clone and Copy
    #[test]
    fn clone_and_copy_semantics() {
        let original = InternalCompoundType::Standard;
        let copied = original; // Copy: moved AND original still valid
        let cloned = original.clone();
        assert_eq!(copied, original);
        assert_eq!(cloned, original);
    }
    #[test]
    fn clone_produces_equal_value() {
        for category in [
            InternalCompoundType::Standard,
            InternalCompoundType::ContainsPaseq,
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
            InternalCompoundType::Standard,
            InternalCompoundType::Standard
        );
        assert_eq!(
            InternalCompoundType::ContainsPaseq,
            InternalCompoundType::ContainsPaseq
        );
    }

    #[test]
    fn ne_holds_for_distinct_variants() {
        assert_ne!(
            InternalCompoundType::Standard,
            InternalCompoundType::ContainsPaseq
        );
        assert_ne!(
            InternalCompoundType::ContainsPaseq,
            InternalCompoundType::Standard
        );
    }

    // Hash
    use std::collections::hash_map::DefaultHasher;
    use std::collections::HashSet;
    use std::hash::{Hash, Hasher};

    /// Helper: hash one value into a u64.
    fn hash_of(value: &InternalCompoundType) -> u64 {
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
            hash_of(&InternalCompoundType::Standard),
            hash_of(&InternalCompoundType::ContainsPaseq),
            "derived hash should distinguish the two variants"
        );
    }

    #[test]
    fn works_in_hash_set() {
        let mut set = HashSet::new();
        set.insert(InternalCompoundType::Standard);
        set.insert(InternalCompoundType::Standard); // duplicate ignored
        set.insert(InternalCompoundType::ContainsPaseq);

        assert_eq!(set.len(), 2);
        assert!(set.contains(&InternalCompoundType::Standard));
        assert!(set.contains(&InternalCompoundType::ContainsPaseq));
    }

    #[test]
    fn works_as_hash_map_key() {
        use std::collections::HashMap;

        let mut counts: HashMap<InternalCompoundType, usize> = HashMap::new();
        *counts.entry(InternalCompoundType::Standard).or_insert(0) += 1;
        *counts.entry(InternalCompoundType::Standard).or_insert(0) += 1;
        *counts
            .entry(InternalCompoundType::ContainsPaseq)
            .or_insert(0) += 1;

        assert_eq!(counts[&InternalCompoundType::Standard], 2);
        assert_eq!(counts[&InternalCompoundType::ContainsPaseq], 1);
    }
}
