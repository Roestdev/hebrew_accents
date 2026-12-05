use crate::{
    accent::accent_information::{MAQQAPH_INFO, PASEQ_INFO, SOPH_PASUQ_INFO},
    accent::AccentMetaData,
    PseudoAccent,
};

/// Static lookup table mapping `PseudoAccent` discriminants to metadata records.
///
/// **Index Mapping:**
/// | Index | Variant   | Entry             |
/// |-------|-----------|-------------------|
/// | 0 | [`SophPasuq`](crate::PseudoAccent::SophPasuq) | `SOPH_PASUQ_INFO` |
/// | 1 | [`Maqqaph`](crate::PseudoAccent::Maqqaph)   | `MAQQAPH_INFO`    |
/// | 2 | [`Paseq`](crate::PseudoAccent::Paseq)     | `PASEQ_INFO`      |
///
/// **Safety Requirements:**
/// - `PseudoAccent::LEN` must always equal table length (validated via compile-time guard)
/// - Entries must correspond exactly to enum declaration order
/// - All name fields populated
///
pub(crate) static PSEUDO_ACCENT_TABLE: [AccentMetaData; PseudoAccent::LEN] =
    [SOPH_PASUQ_INFO, MAQQAPH_INFO, PASEQ_INFO];

// ── Compile-time guards ────────────────────────────────────────────────

/// Verifies that table length matches enum count.
const _: () = assert!(
    PSEUDO_ACCENT_TABLE.len() == PseudoAccent::LEN,
    "PSEUDO_ACCENT_TABLE length mismatch"
);

#[cfg(test)]
mod test_discriminant {
    use super::*;
    use crate::accent::InternalAccentCategory;

    #[test]
    fn table_length_matches_enum_count() {
        assert_eq!(PSEUDO_ACCENT_TABLE.len(), PseudoAccent::LEN);
    }

    #[test]
    fn category_matches_group_presence() {
        for entry in PSEUDO_ACCENT_TABLE {
            let disjunctive = entry.category == Some(InternalAccentCategory::Disjunctive);
            assert_eq!(disjunctive, entry.disjunctive_group.is_some());
        }
    }
}
