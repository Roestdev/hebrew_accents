use crate::accent::AccentMetaData;
use crate::api::PoetryAccent;

use crate::accent::accent_information::{
    ATNACH_HAPHUKH_INFO, ATNACH_POETRY_INFO, AZLA_INFO, AZLA_LEGARMEH_INFO, DECHI_INFO,
    GALGAL_INFO, ILLUY_INFO, MEHUPPAKH_INFO, MEHUPPAKH_LEGARMEH_INFO, MERKHA_INFO, METEG_INFO,
    MUNACH_INFO, OLEH_WEYORED_INFO, PAZER_POETRY_INFO, REVIA_GADOL_INFO, REVIA_MUGRASH_INFO,
    REVIA_QATON_INFO, SHALSHELET_GADOL_INFO, SHALSHELET_QETANNAH_INFO, SILLUQ_POETRY_INFO,
    TARCHA_INFO, TSINNORIT_MAHPAKH_INFO, TSINNORIT_MERKHA_INFO, TSINNOR_INFO,
};
pub(crate) static POETRY_ACCENT_TABLE: [AccentMetaData; PoetryAccent::LEN] = [
    SILLUQ_POETRY_INFO, // grouplevel wijkt af
    OLEH_WEYORED_INFO,
    ATNACH_POETRY_INFO, // grouplevel wijkt af
    REVIA_GADOL_INFO,
    REVIA_MUGRASH_INFO,
    SHALSHELET_GADOL_INFO,
    TSINNOR_INFO,
    REVIA_QATON_INFO,
    DECHI_INFO,
    PAZER_POETRY_INFO, // grouplevel wijkt af
    MEHUPPAKH_LEGARMEH_INFO,
    AZLA_LEGARMEH_INFO,
    MUNACH_INFO,
    MERKHA_INFO,
    ILLUY_INFO,
    TARCHA_INFO,
    GALGAL_INFO,
    MEHUPPAKH_INFO,
    AZLA_INFO,
    SHALSHELET_QETANNAH_INFO,
    TSINNORIT_MERKHA_INFO,
    TSINNORIT_MAHPAKH_INFO,
    ATNACH_HAPHUKH_INFO,
    METEG_INFO,
];

// Compile-time guard
// Verifies that table length matches enum count.
const _: () = assert!(
    POETRY_ACCENT_TABLE.len() == PoetryAccent::LEN,
    "POETRY_ACCENT_TABLE length mismatch"
);

#[cfg(test)]
mod test_discriminant {
    use super::*;
    use crate::accent::InternalAccentCategory;
    #[test]
    fn table_length_matches_enum_count() {
        assert_eq!(POETRY_ACCENT_TABLE.len(), PoetryAccent::LEN);
    }

    #[test]
    fn category_matches_group_presence() {
        for entry in POETRY_ACCENT_TABLE {
            let disjunctive = entry.category == Some(InternalAccentCategory::Disjunctive);
            assert_eq!(disjunctive, entry.disjunctive_group.is_some());
        }
    }
}
