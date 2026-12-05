// TODO test_impl
use crate::api::AccentKind;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum InternalAccentKind {
    /// Primary Hebrew accent type
    Primary,
    /// Secondary Hebrew accent type
    Secondary,
}

impl From<InternalAccentKind> for AccentKind {
    fn from(internal: InternalAccentKind) -> Self {
        match internal {
            InternalAccentKind::Primary => AccentKind::Primary,
            InternalAccentKind::Secondary => AccentKind::Secondary,
        }
    }
}

#[cfg(test)]
mod test_derivable_traits {
    use super::*;

    const COUNT: usize = match InternalAccentKind::Primary {
        InternalAccentKind::Primary | InternalAccentKind::Secondary => 2,
    };
    const ALL: [InternalAccentKind; COUNT] =
        [InternalAccentKind::Primary, InternalAccentKind::Secondary];

    // helper
    fn take_ownership(value: InternalAccentKind) -> InternalAccentKind {
        value
    }

    // The trait bound itself is part of the (internal) API contract.
    #[test]
    fn trait_bounds_hold() {
        fn assert_traits<T: std::fmt::Debug + Clone + Copy + PartialEq + Eq + std::hash::Hash>() {}
        assert_traits::<InternalAccentKind>();
    }

    /// Derived Debug prints the bare variant name.
    #[test]
    fn debug_prints_variant_name() {
        let d = format!("{:?}", InternalAccentKind::Primary);
        let c = format!("{:?}", InternalAccentKind::Secondary);
        assert_eq!(d, "Primary");
        assert_eq!(c, "Secondary");
    }
    #[test]
    fn debug_pretty_print_variant_name() {
        let pretty_d = format!("{:#?}", InternalAccentKind::Primary);
        let pretty_c = format!("{:#?}", InternalAccentKind::Secondary);
        assert!(pretty_d.contains("Primary"));
        assert!(pretty_c.contains("Secondary"));
    }

    // Clone only
    #[test]
    fn internal_accent_category_is_clone() {
        fn requires_clone<T: Clone>(_: T) {}
        fn requires_clone_via_generic<T: Clone>(v: T) -> T {
            v.clone()
        }

        requires_clone(InternalAccentKind::Secondary);
        // Clone works through a generic bound:
        let cloned = requires_clone_via_generic(InternalAccentKind::Primary);
        assert_eq!(cloned, InternalAccentKind::Primary);
    }

    // Copy only
    #[test]
    fn copy_semantics_allow_reuse_after_by_value_use() {
        let original = InternalAccentKind::Primary;

        // Pass by value: would move a non-Copy type.
        let returned = take_ownership(original);

        // Original is still usable afterwards
        // — proof that a copy, not a move, happened.
        assert_eq!(original, InternalAccentKind::Primary);
        assert_eq!(returned, original);
    }
    // Clone and Copy
    #[test]
    fn clone_and_copy_semantics() {
        let original = InternalAccentKind::Primary;
        let copied = original; // Copy: moved AND original still valid
        let cloned = original.clone();
        assert_eq!(copied, original);
        assert_eq!(cloned, original);
    }
    #[test]
    fn clone_produces_equal_value() {
        for category in [InternalAccentKind::Primary, InternalAccentKind::Secondary] {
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
        assert_eq!(InternalAccentKind::Primary, InternalAccentKind::Primary);
        assert_eq!(InternalAccentKind::Secondary, InternalAccentKind::Secondary);
    }

    #[test]
    fn ne_holds_for_distinct_variants() {
        assert_ne!(InternalAccentKind::Primary, InternalAccentKind::Secondary);
        assert_ne!(InternalAccentKind::Secondary, InternalAccentKind::Primary);
    }

    // Hash
    use std::collections::hash_map::DefaultHasher;
    use std::collections::HashSet;
    use std::hash::{Hash, Hasher};

    /// Helper: hash one value into a u64.
    fn hash_of(value: &InternalAccentKind) -> u64 {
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
            hash_of(&InternalAccentKind::Primary),
            hash_of(&InternalAccentKind::Secondary),
            "derived hash should distinguish the two variants"
        );
    }

    #[test]
    fn works_in_hash_set() {
        let mut set = HashSet::new();
        set.insert(InternalAccentKind::Primary);
        set.insert(InternalAccentKind::Primary); // duplicate ignored
        set.insert(InternalAccentKind::Secondary);

        assert_eq!(set.len(), 2);
        assert!(set.contains(&InternalAccentKind::Primary));
        assert!(set.contains(&InternalAccentKind::Secondary));
    }

    #[test]
    fn works_as_hash_map_key() {
        use std::collections::HashMap;

        let mut counts: HashMap<InternalAccentKind, usize> = HashMap::new();
        *counts.entry(InternalAccentKind::Primary).or_insert(0) += 1;
        *counts.entry(InternalAccentKind::Primary).or_insert(0) += 1;
        *counts.entry(InternalAccentKind::Secondary).or_insert(0) += 1;

        assert_eq!(counts[&InternalAccentKind::Primary], 2);
        assert_eq!(counts[&InternalAccentKind::Secondary], 1);
    }
}
