use crate::accent::accent_information::{
    ATNACH_PROSE_INFO, AZLA_INFO, DARGA_INFO, GALGAL_INFO, GERESH_INFO, GERSHAYIM_INFO,
    LEGARMEH_INFO, MAHPAKH_INFO, MEAYLA_INFO, MERKHA_INFO, MERKHA_KEPHULAH_INFO, METEG_INFO,
    MUNACH_INFO, PASHTA_INFO, PAZER_GADOL_INFO, PAZER_PROSE_INFO, REVIA_INFO, SEGOLTA_INFO,
    SHALSHELET_INFO, SHENE_PASTIN_INFO, SILLUQ_PROSE_INFO, TELISHA_GEDOLAH_INFO,
    TELISHA_QETANNAH_INFO, TEVIR_INFO, TIPHCHA_INFO, YETIV_INFO, ZAQEPH_GADOL_INFO,
    ZAQEPH_QATON_INFO, ZARQA_INFO,
};
use crate::accent::AccentMetaData;
use crate::ProseAccent;

/// Static lookup table for prose cantillation metadata.
///
/// Maps `ProseAccent` variants (indices 0–27) to [`AccentMetaData`] records.
/// Used by the [`Accent`](crate::accent::Accent) trait for information retrieval.
///
/// ## Structure
///
/// ### Disjunctive Accents (Indices 0–17)
/// Create clause/phrase separations in prosaic text. Strength calculated via
/// discriminant arithmetic (`self as u8 + 1`).
///
/// ### Conjunctive Accents (Indices 18–26)  
/// Connect words within phrases. Include secondary marks like Meteg/Meayla.
///
/// ## Safety Requirements
/// - Order MUST match `ProseAccent` discriminant values exactly
/// - Length equals `ProseAccent::LEN` (validated via tests)
/// - All name fields populated
///
/// ## Sources
/// - Biblia Hebraica Stuttgartensia (Kittel 4th ed.)
/// - Waltke & O'Connor, *Introduction to Biblical Hebrew Syntax* (§§10.2–10.4)
pub(crate) static PROSE_ACCENT_TABLE: [AccentMetaData; ProseAccent::LEN] = [
    // --------------------Disjunctives
    SILLUQ_PROSE_INFO, // grouplevel wijkt af
    ATNACH_PROSE_INFO, // grouplevel wijkt af
    SEGOLTA_INFO,
    SHALSHELET_INFO,
    ZAQEPH_QATON_INFO,
    ZAQEPH_GADOL_INFO,
    REVIA_INFO,
    TIPHCHA_INFO,
    ZARQA_INFO,
    PASHTA_INFO,
    SHENE_PASTIN_INFO,
    YETIV_INFO,
    TEVIR_INFO,
    GERESH_INFO,
    GERSHAYIM_INFO,
    PAZER_PROSE_INFO, // grouplevel wijkt af
    PAZER_GADOL_INFO,
    TELISHA_GEDOLAH_INFO,
    LEGARMEH_INFO,
    // ----------------------Conjunctives
    MUNACH_INFO,
    MAHPAKH_INFO,
    MERKHA_INFO,
    MERKHA_KEPHULAH_INFO,
    DARGA_INFO,
    AZLA_INFO,
    TELISHA_QETANNAH_INFO,
    GALGAL_INFO,
    MEAYLA_INFO,
    METEG_INFO,
];

// Compile-time guard
// Verifies that table length matches enum count.
const _: () = assert!(
    PROSE_ACCENT_TABLE.len() == ProseAccent::LEN,
    "PROSE_ACCENT_TABLE length mismatch!"
);

#[cfg(test)]
mod test_discriminant {
    use super::*;
    use crate::accent::InternalAccentCategory;

    #[test]
    fn table_length_matches_enum_count() {
        assert_eq!(PROSE_ACCENT_TABLE.len(), ProseAccent::LEN);
    }

    #[test]
    fn category_matches_group_presence() {
        for entry in PROSE_ACCENT_TABLE {
            let disjunctive = entry.category == Some(InternalAccentCategory::Disjunctive);
            assert_eq!(disjunctive, entry.disjunctive_group.is_some());
        }
    }
}
