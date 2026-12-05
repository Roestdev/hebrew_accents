// TODO test_derived_traits
// TODO test subject
// TODO test_impl
//! This file contains all static data of the 'Hebrew Accents'

use crate::accent::disjunctive_groups::DisjunctiveGroup;
use crate::accent::{
    AccentMetaData, CantillationSymbol, InternalAccentCategory, InternalAccentKind,
    InternalAlternateNames, InternalCompoundType, TRADITION_NAMES_ATNACH_HAPHUKH,
    TRADITION_NAMES_AZLA_LEGARMEH, TRADITION_NAMES_DARGA, TRADITION_NAMES_DEHI,
    TRADITION_NAMES_ETNAHTA, TRADITION_NAMES_GERESH, TRADITION_NAMES_GERSHAYIM,
    TRADITION_NAMES_ILUY, TRADITION_NAMES_LEGARMEH, TRADITION_NAMES_MAHAPAKH,
    TRADITION_NAMES_MAQAF, TRADITION_NAMES_MEHUPPAKH_LEGARMEH, TRADITION_NAMES_MERKHA,
    TRADITION_NAMES_MERKHA_KEFULA, TRADITION_NAMES_METEG, TRADITION_NAMES_MUNAH,
    TRADITION_NAMES_OLEH_WEYORED, TRADITION_NAMES_PASEQ, TRADITION_NAMES_PASHTA,
    TRADITION_NAMES_PAZER, TRADITION_NAMES_QADMA, TRADITION_NAMES_QARNEY_PARA,
    TRADITION_NAMES_REVIA, TRADITION_NAMES_SEGOL, TRADITION_NAMES_SHALSHELET,
    TRADITION_NAMES_SHALSHELET_GADOL, TRADITION_NAMES_SHENE_PASHTIN, TRADITION_NAMES_SILLUQ,
    TRADITION_NAMES_SOPH_PASUQ, TRADITION_NAMES_TELISHA_GEDOLA, TRADITION_NAMES_TELISHA_QETANA,
    TRADITION_NAMES_TEVIR, TRADITION_NAMES_TIPEHA, TRADITION_NAMES_TSINNORIT_MAHPACH,
    TRADITION_NAMES_TSINNORIT_MERKHA, TRADITION_NAMES_YERAH_BEN_YOMO, TRADITION_NAMES_YETIV,
    TRADITION_NAMES_ZAQEF_GADOL, TRADITION_NAMES_ZAQEF_QATON, TRADITION_NAMES_ZARQA,
};

use crate::mark::{
    MARK_ATNAH_HAFUKH, MARK_DARGA, MARK_DEHI, MARK_ETNAHTA, MARK_GERESH, MARK_GERESH_MUQDAM,
    MARK_GERSHAYIM, MARK_ILUY, MARK_MAHAPAKH, MARK_MAQAF, MARK_MERKHA, MARK_MERKHA_KEFULA,
    MARK_METEG, MARK_MUNAH, MARK_OLE, MARK_PASEQ, MARK_PASHTA, MARK_PAZER, MARK_QADMA,
    MARK_QARNEY_PARA, MARK_REVIA, MARK_SEGOL, MARK_SHALSHELET, MARK_SOPH_PASUQ,
    MARK_TELISHA_GEDOLA, MARK_TELISHA_QETANA, MARK_TEVIR, MARK_TIPEHA, MARK_YERAH_BEN_YOMO,
    MARK_YETIV, MARK_ZAQEF_GADOL, MARK_ZAQEF_QATON, MARK_ZARQA, MARK_ZINOR,
};

pub(crate) const SILLUQ_PROSE_INFO: AccentMetaData = AccentMetaData {
    disjunctive_group: Some(DisjunctiveGroup::ProseTier1),
    ..SILLUQ_COMMON_INFO
};

pub(crate) const ATNACH_PROSE_INFO: AccentMetaData = AccentMetaData {
    disjunctive_group: Some(DisjunctiveGroup::ProseTier1),
    ..ATNACH_COMMON_INFO
};

pub(crate) const SEGOLTA_INFO: AccentMetaData = AccentMetaData {
    english_name: "Segolta",
    hebrew_name: "סְגֹולְתָּא",
    hebrew_concept: "a little grape-bunch",
    sbl_academic: "səgôlətāʾ",
    cantillation_symbol: CantillationSymbol {
        primary_mark: &MARK_SEGOL,
        secondary_mark: None,
    },
    alternate_names: None,
    compound_type: None,
    notes: Some(r#"Appears frequently in prose, preceding Atnach or Silluq."#),
    kind: Some(InternalAccentKind::Primary),
    category: Some(InternalAccentCategory::Disjunctive),
    disjunctive_group: Some(DisjunctiveGroup::ProseTier2),
    traditions: TRADITION_NAMES_SEGOL,
};

pub(crate) const SHALSHELET_INFO: AccentMetaData = AccentMetaData {
    english_name: "Shalshelet",
    hebrew_name: "שַׁלְשֶׁלֶת",
    hebrew_concept: "chain or link",
    sbl_academic: "šalšelet",
    cantillation_symbol: CantillationSymbol {
        primary_mark: &MARK_SHALSHELET,
        secondary_mark: Some(&MARK_PASEQ),
    },
    alternate_names: None,
    compound_type: Some(InternalCompoundType::ContainsPaseq),
    notes: Some(r#"Rare accent occurring only four times in the Torah."#),
    kind: Some(InternalAccentKind::Primary),
    category: Some(InternalAccentCategory::Disjunctive),
    disjunctive_group: Some(DisjunctiveGroup::ProseTier2),
    traditions: TRADITION_NAMES_SHALSHELET,
};

pub(crate) const ZAQEPH_QATON_INFO: AccentMetaData = AccentMetaData {
    english_name: "Zaqeph Qaton",
    hebrew_name: "זָקֵף קָטוֹן",
    hebrew_concept: "small upright or small standing one",
    sbl_academic: "zāqēp qāṭôn",
    cantillation_symbol: CantillationSymbol {
        primary_mark: &MARK_ZAQEF_QATON,
        secondary_mark: None,
    },
    alternate_names: None,
    compound_type: None,
    notes: Some(r#"Common disjunctive, often appearing before Zaqeph Gadol or Atnach."#),
    kind: Some(InternalAccentKind::Primary),
    category: Some(InternalAccentCategory::Disjunctive),
    disjunctive_group: Some(DisjunctiveGroup::ProseTier2),
    traditions: TRADITION_NAMES_ZAQEF_QATON,
};

pub(crate) const ZAQEPH_GADOL_INFO: AccentMetaData = AccentMetaData {
    english_name: "Zaqeph Gadol",
    hebrew_name: "זָקֵף גָּדוֹל",
    hebrew_concept: "large upright",
    sbl_academic: "zāqēp gādôl",
    cantillation_symbol: CantillationSymbol {
        primary_mark: &MARK_ZAQEF_GADOL,
        secondary_mark: None,
    },
    alternate_names: None,
    compound_type: None,
    notes: Some(r#"Less common than Zaqeph Qaton; appears after Qadma or Azla."#),
    kind: Some(InternalAccentKind::Primary),
    category: Some(InternalAccentCategory::Disjunctive),
    disjunctive_group: Some(DisjunctiveGroup::ProseTier2),
    traditions: TRADITION_NAMES_ZAQEF_GADOL,
};

pub(crate) const REVIA_INFO: AccentMetaData = AccentMetaData {
    english_name: "Revia",
    hebrew_name: "רְבִיעַ",
    hebrew_concept: "fourth [in a sequence]",
    sbl_academic: "rəbîaʿ",
    cantillation_symbol: CantillationSymbol {
        primary_mark: &MARK_REVIA,
        secondary_mark: None,
    },
    alternate_names: None,
    compound_type: None,
    notes: Some(r#"probably due to its four-note tune."#),
    kind: Some(InternalAccentKind::Primary),
    category: Some(InternalAccentCategory::Disjunctive),
    disjunctive_group: Some(DisjunctiveGroup::ProseTier3),
    traditions: TRADITION_NAMES_REVIA,
};

pub(crate) const TIPHCHA_INFO: AccentMetaData = AccentMetaData {
    english_name: "Tiphcha",
    hebrew_name: "טִפְחָא",
    hebrew_concept: "handbreadth or diagonal",
    sbl_academic: "ṭipḥāʾ",
    cantillation_symbol: CantillationSymbol {
        primary_mark: &MARK_TIPEHA,
        secondary_mark: None,
    },
    alternate_names: None,
    compound_type: None,
    notes: Some(r#"before Atnach and Silluq"#),
    kind: Some(InternalAccentKind::Primary),
    category: Some(InternalAccentCategory::Disjunctive),
    disjunctive_group: Some(DisjunctiveGroup::ProseTier2),
    traditions: TRADITION_NAMES_TIPEHA,
};

pub(crate) const ZARQA_INFO: AccentMetaData = AccentMetaData {
    english_name: "Zarqa",
    hebrew_name: "זַרְקָא",
    hebrew_concept: "to sprinkle, to scatter",
    sbl_academic: "zarqāʾ",
    cantillation_symbol: CantillationSymbol {
        primary_mark: &MARK_ZINOR,
        secondary_mark: None,
    },
    alternate_names: None,
    compound_type: None,
    notes: Some(r#"before Segolta"#),
    kind: Some(InternalAccentKind::Primary),
    category: Some(InternalAccentCategory::Disjunctive),
    disjunctive_group: Some(DisjunctiveGroup::ProseTier3),
    traditions: TRADITION_NAMES_ZARQA,
};

pub(crate) const PASHTA_INFO: AccentMetaData = AccentMetaData {
    english_name: "Pashta",
    hebrew_name: "פַּשְׁטָא",
    hebrew_concept: "extending, stretching out in length",
    sbl_academic: "pašṭāʾ",
    cantillation_symbol: CantillationSymbol {
        primary_mark: &MARK_PASHTA,
        secondary_mark: None,
    },
    alternate_names: None,
    compound_type: None,
    notes: Some(r#"appears on the last syllable of the word, extending rightward."#),
    kind: Some(InternalAccentKind::Primary),
    category: Some(InternalAccentCategory::Disjunctive),
    disjunctive_group: Some(DisjunctiveGroup::ProseTier3),
    traditions: TRADITION_NAMES_PASHTA,
};

pub(crate) const SHENE_PASTIN_INFO: AccentMetaData = AccentMetaData {
    english_name: "Shene Pashtin",
    hebrew_name: "שְׁנֵ֨י פַּשְׁטִין֙",
    hebrew_concept: "double pashta",
    sbl_academic: "šənê pašṭîn",
    cantillation_symbol: CantillationSymbol {
        primary_mark: &MARK_QADMA,
        secondary_mark: Some(&MARK_PASHTA),
    },
    alternate_names: None,
    compound_type: Some(InternalCompoundType::Standard),
    notes: Some(r#"// TODO"#),
    kind: Some(InternalAccentKind::Primary),
    category: Some(InternalAccentCategory::Disjunctive),
    disjunctive_group: Some(DisjunctiveGroup::ProseTier3),
    traditions: TRADITION_NAMES_SHENE_PASHTIN,
};

pub(crate) const YETIV_INFO: AccentMetaData = AccentMetaData {
    english_name: "Yetiv",
    hebrew_name: "יְתִיב",
    hebrew_concept: "resting or sitting",
    sbl_academic: "yətîb",
    cantillation_symbol: CantillationSymbol {
        primary_mark: &MARK_YETIV,
        secondary_mark: None,
    },
    alternate_names: None,
    compound_type: None,
    notes: Some(r#"occasionally substitutes for a Pashta"#),
    kind: Some(InternalAccentKind::Primary),
    category: Some(InternalAccentCategory::Disjunctive),
    disjunctive_group: Some(DisjunctiveGroup::ProseTier3),
    traditions: TRADITION_NAMES_YETIV,
};

pub(crate) const TEVIR_INFO: AccentMetaData = AccentMetaData {
    english_name: "Tevir",
    hebrew_name: "תְּבִיר",
    hebrew_concept: "broken, downward tumble",
    sbl_academic: "təbîr",
    cantillation_symbol: CantillationSymbol {
        primary_mark: &MARK_TEVIR,
        secondary_mark: None,
    },
    alternate_names: None,
    compound_type: None,
    notes: Some(r#"Often followed by Revia; indicates a melodic break."#),
    kind: Some(InternalAccentKind::Primary),
    category: Some(InternalAccentCategory::Disjunctive),
    disjunctive_group: Some(DisjunctiveGroup::ProseTier3),
    traditions: TRADITION_NAMES_TEVIR,
};

pub(crate) const GERESH_INFO: AccentMetaData = AccentMetaData {
    english_name: "Geresh",
    hebrew_name: "גֵּרֵישׁ",
    hebrew_concept: "expulsion, driving out, divorce",
    sbl_academic: "gērêš",
    cantillation_symbol: CantillationSymbol {
        primary_mark: &MARK_GERESH,
        secondary_mark: None,
    },
    alternate_names: Some(InternalAlternateNames {
        english_name: "Teres",
        hebrew_name: "טֶרֶס",
        hebrew_concept: "a boundary or border",
        sbl_academic: "ṭeres",
    }),
    compound_type: None,
    notes: Some(r#"Functions as Level 4 disjunctive; often preceded by Azla."#),
    kind: Some(InternalAccentKind::Primary),
    category: Some(InternalAccentCategory::Disjunctive),
    disjunctive_group: Some(DisjunctiveGroup::ProseTier4),
    traditions: TRADITION_NAMES_GERESH,
};

pub(crate) const GERSHAYIM_INFO: AccentMetaData = AccentMetaData {
    english_name: "Gershayim",
    hebrew_name: "גֵּרְשַׁיִם",
    hebrew_concept: "double of expulsion, driving out, divorce",
    sbl_academic: "gērəšayīm",
    cantillation_symbol: CantillationSymbol {
        primary_mark: &MARK_GERSHAYIM,
        secondary_mark: None,
    },
    alternate_names: None,
    compound_type: None,
    notes: Some(r#"Double Geresh; rarer variant appearing in specific syntactic contexts."#),
    kind: Some(InternalAccentKind::Primary),
    category: Some(InternalAccentCategory::Disjunctive),
    disjunctive_group: Some(DisjunctiveGroup::ProseTier4),
    traditions: TRADITION_NAMES_GERSHAYIM,
};

pub(crate) const PAZER_PROSE_INFO: AccentMetaData = AccentMetaData {
    disjunctive_group: Some(DisjunctiveGroup::ProseTier4),
    ..PAZER_COMMON_INFO
};

pub(crate) const PAZER_GADOL_INFO: AccentMetaData = AccentMetaData {
    english_name: "Pazer Gadol",
    hebrew_name: "פָּזֶר גּדוֹל",
    hebrew_concept: "large lavish or scatter",
    sbl_academic: "pāzer gdôl",
    cantillation_symbol: CantillationSymbol {
        primary_mark: &MARK_QARNEY_PARA,
        secondary_mark: None,
    },
    alternate_names: Some(InternalAlternateNames {
        english_name: "Qarne Pharah",
        hebrew_name: "קַרְנֵי פָרָה",
        hebrew_concept: "horns of a cow",
        sbl_academic: "qarnê pārâ",
    }),
    compound_type: None,
    notes: Some(r#"Also known as Qarne Pharah; rare variant resembling horns."#),
    kind: Some(InternalAccentKind::Primary),
    category: Some(InternalAccentCategory::Disjunctive),
    disjunctive_group: Some(DisjunctiveGroup::ProseTier4),
    traditions: TRADITION_NAMES_QARNEY_PARA,
};

pub(crate) const TELISHA_GEDOLAH_INFO: AccentMetaData = AccentMetaData {
    english_name: "Telisha Gedolah",
    hebrew_name: "תְּלִישָׁא גְּדוֹלָה",
    hebrew_concept: "great (long) detached",
    sbl_academic: "təlîšāʾ gədôlâ",
    cantillation_symbol: CantillationSymbol {
        primary_mark: &MARK_TELISHA_GEDOLA,
        secondary_mark: None,
    },
    alternate_names: None,
    compound_type: None,
    notes: Some(r#"Level 4 disjunctive; distinct from Telisha Qetannah."#),
    kind: Some(InternalAccentKind::Primary),
    category: Some(InternalAccentCategory::Disjunctive),
    disjunctive_group: Some(DisjunctiveGroup::ProseTier4),
    traditions: TRADITION_NAMES_TELISHA_GEDOLA,
};

pub(crate) const LEGARMEH_INFO: AccentMetaData = AccentMetaData {
    english_name: "Legarmeh",
    hebrew_name: "לְגַרְמֶהּ",
    hebrew_concept: "for or by itself, independent",
    sbl_academic: "ləgarmeh",
    cantillation_symbol: CantillationSymbol {
        primary_mark: &MARK_MUNAH,
        secondary_mark: Some(&MARK_PASEQ),
    },
    alternate_names: None,
    compound_type: Some(InternalCompoundType::ContainsPaseq),
    notes: Some(r#"Munach with Passeq; Before Revia"#),
    kind: Some(InternalAccentKind::Primary),
    category: Some(InternalAccentCategory::Disjunctive),
    disjunctive_group: Some(DisjunctiveGroup::ProseTier4),
    traditions: TRADITION_NAMES_LEGARMEH,
};

// Conjunctives
pub(crate) const MUNACH_INFO: AccentMetaData = AccentMetaData {
    english_name: "Munach",
    hebrew_name: "מוּנַ֣ח",
    hebrew_concept: "resting or placed",
    sbl_academic: "mûnaḥ",
    cantillation_symbol: CantillationSymbol {
        primary_mark: &MARK_MUNAH,
        secondary_mark: None,
    },
    alternate_names: None,
    compound_type: None,
    notes: Some(r#"Most common conjunctive; precedes disjunctive accents."#),
    kind: Some(InternalAccentKind::Primary),
    category: Some(InternalAccentCategory::Conjunctive),
    disjunctive_group: None,
    traditions: TRADITION_NAMES_MUNAH,
};

pub(crate) const MAHPAKH_INFO: AccentMetaData = AccentMetaData {
    english_name: "Mahpakh",
    hebrew_name: "מַהְפַּךְ",
    hebrew_concept: "turning round",
    sbl_academic: "mahpak",
    cantillation_symbol: CantillationSymbol {
        primary_mark: &MARK_MAHAPAKH,
        secondary_mark: None,
    },
    alternate_names: Some(InternalAlternateNames {
        english_name: "Mehuppakh",
        hebrew_name: "מְהֻפָּ֤ךְ",
        hebrew_concept: "reversed",
        sbl_academic: "məhuppāk",
    }),
    compound_type: None,
    notes: Some(r#"Conjunctive accent; in poetry can function as Mehuppakh Legarmeh."#),
    kind: Some(InternalAccentKind::Primary),
    category: Some(InternalAccentCategory::Conjunctive),
    disjunctive_group: None,
    traditions: TRADITION_NAMES_MAHAPAKH,
};

pub(crate) const MERKHA_INFO: AccentMetaData = AccentMetaData {
    english_name: "Merkha",
    hebrew_name: "מֵרְכָא",
    hebrew_concept: "lengthener, prolonging",
    sbl_academic: "mērəkāʾ",
    cantillation_symbol: CantillationSymbol {
        primary_mark: &MARK_MERKHA,
        secondary_mark: None,
    },
    alternate_names: None,
    compound_type: None,
    notes: Some(r#"Lengthens the phrase; often precedes Revia or Telisha."#),
    kind: Some(InternalAccentKind::Primary),
    category: Some(InternalAccentCategory::Conjunctive),
    disjunctive_group: None,
    traditions: TRADITION_NAMES_MERKHA,
};

pub(crate) const MERKHA_KEPHULAH_INFO: AccentMetaData = AccentMetaData {
    english_name: "Merkha Kephulah",
    hebrew_name: "מֵרְכָא כְּפוּלָה",
    hebrew_concept: "double lengthener",
    sbl_academic: "mērəkāʾ kəpûlâ",
    cantillation_symbol: CantillationSymbol {
        primary_mark: &MARK_MERKHA_KEFULA,
        secondary_mark: None,
    },
    alternate_names: None,
    compound_type: None,
    notes: Some(r#"Merkha duplex"#),
    kind: Some(InternalAccentKind::Primary),
    category: Some(InternalAccentCategory::Conjunctive),
    disjunctive_group: None,
    traditions: TRADITION_NAMES_MERKHA_KEFULA,
};

pub(crate) const DARGA_INFO: AccentMetaData = AccentMetaData {
    english_name: "Darga",
    hebrew_name: "דַּרְגָּא",
    hebrew_concept: "step, stair-step",
    sbl_academic: "dargāʾ",
    cantillation_symbol: CantillationSymbol {
        primary_mark: &MARK_DARGA,
        secondary_mark: None,
    },
    alternate_names: None,
    compound_type: None,
    notes: Some(r#"Conjunctive accent; synonymous with Qadma in some traditions."#),
    kind: Some(InternalAccentKind::Primary),
    category: Some(InternalAccentCategory::Conjunctive),
    disjunctive_group: None,
    traditions: TRADITION_NAMES_DARGA,
};

pub(crate) const AZLA_INFO: AccentMetaData = AccentMetaData {
    english_name: "Azla",
    hebrew_name: "אַזְלָא",
    hebrew_concept: "going on (not pausing), depart",
    sbl_academic: "ʾazlāʾ",
    cantillation_symbol: CantillationSymbol {
        primary_mark: &MARK_QADMA,
        secondary_mark: None,
    },
    alternate_names: Some(InternalAlternateNames {
        english_name: "Qadma",
        hebrew_name: "קַדְמָ֨א",
        hebrew_concept: "antiquity or a former state",
        sbl_academic: "qadmāʾ",
    }),
    compound_type: None,
    notes: Some(r#"When Geresh: Qadma"#),
    kind: Some(InternalAccentKind::Primary),
    category: Some(InternalAccentCategory::Conjunctive),
    disjunctive_group: None,
    traditions: TRADITION_NAMES_QADMA,
};

pub(crate) const TELISHA_QETANNAH_INFO: AccentMetaData = AccentMetaData {
    english_name: "Telisha Qetannah",
    hebrew_name: "תְּלִישָא קְטַנָּה",
    hebrew_concept: "small (short) detached",
    sbl_academic: "təlîšāʾ qəṭannâ",
    cantillation_symbol: CantillationSymbol {
        primary_mark: &MARK_TELISHA_QETANA,
        secondary_mark: None,
    },
    alternate_names: None,
    compound_type: None,
    notes: Some(r#"Short form of Telisha; conjunctive function."#),
    kind: Some(InternalAccentKind::Primary),
    category: Some(InternalAccentCategory::Conjunctive),
    disjunctive_group: None,
    traditions: TRADITION_NAMES_TELISHA_QETANA,
};

pub(crate) const GALGAL_INFO: AccentMetaData = AccentMetaData {
    english_name: "Galgal",
    hebrew_name: "גַּלְגַּל",
    hebrew_concept: "wheel, circle",
    sbl_academic: "galgal",
    cantillation_symbol: CantillationSymbol {
        primary_mark: &MARK_YERAH_BEN_YOMO,
        secondary_mark: None,
    },
    alternate_names: Some(InternalAlternateNames {
        english_name: "Yerach Ben Yomo",
        hebrew_name: "יֵרֶח בֶּן יוֹמוֹ",
        hebrew_concept: "moon one day old",
        sbl_academic: "yēreḥ ben yômô",
    }),
    compound_type: None,
    notes: Some(r#"Conjunctive accent; also known as Yerach Ben Yomo."#),
    kind: Some(InternalAccentKind::Primary),
    category: Some(InternalAccentCategory::Conjunctive),
    disjunctive_group: None,
    traditions: TRADITION_NAMES_YERAH_BEN_YOMO,
};

pub(crate) const MEAYLA_INFO: AccentMetaData = AccentMetaData {
    english_name: "Meayla",
    hebrew_name: "מְאַיְלָא",
    hebrew_concept: "upper, above, higher",
    sbl_academic: "məʾaylāʾ",
    cantillation_symbol: CantillationSymbol {
        primary_mark: &MARK_TIPEHA,
        secondary_mark: None,
    },
    alternate_names: Some(InternalAlternateNames {
        english_name: "Mayla",
        hebrew_name: "מַיְלָא",
        hebrew_concept: "that which is above or elevated position",
        sbl_academic: "maylāʾ",
    }),
    compound_type: None,
    notes: Some(
        r#"Name given to a Tiphcha, when in the same word as Atnach or Silluq.
This accent is historically the same glyph as Tipcha (U+0596) but functions as
a secondary conjunctive in specific syntactic contexts.
Different traditions use different names: 
Tipcha (common), Tarḥa, or Me'ayla/Mayela (rare scholarly names)."#,
    ),
    kind: Some(InternalAccentKind::Secondary),
    category: Some(InternalAccentCategory::Conjunctive),
    disjunctive_group: None,
    traditions: TRADITION_NAMES_TIPEHA,
};

pub(crate) const METEG_INFO: AccentMetaData = AccentMetaData {
    english_name: "Meteg",
    hebrew_name: "מֶתֶג",
    hebrew_concept: "to bridle, check, control",
    sbl_academic: "meteg",
    cantillation_symbol: CantillationSymbol {
        primary_mark: &MARK_METEG,
        secondary_mark: None,
    },
    alternate_names: Some(InternalAlternateNames {
        english_name: "Gayah",
        hebrew_name: "גַּעְיָה",
        hebrew_concept: "a lowing",
        sbl_academic: "gaʿyâ",
    }),
    compound_type: None,
    notes: Some(
        r#"In Masoretic Hebrew grammar, גַּעְיָה (gaʿyah) is a technical term referring to
a secondary vocal stress, an additional emphasis placed on a syllable 
beyond the primary word stress. 
It is physically marked by the מֶתֶג (meteg), a short vertical line (U+05BD)
placed to the left of a vowel point.
The metaphor is vivid: just as an ox lows or bellows to draw attention, 
the gaʿyah mark draws the reader's attention to a secondary stressed syllable 
that might otherwise be swallowed or de-emphasized. 
It "makes the syllable cry out," so to speak.
It is possible to have both a Meteg and Silluq in one word,
where the Meteg comes before the Silluq!"#,
    ),
    kind: Some(InternalAccentKind::Secondary),
    category: Some(InternalAccentCategory::Conjunctive),
    disjunctive_group: None,
    traditions: TRADITION_NAMES_METEG,
};

/********************************************************
 *                          POETRY
 *******************************************************/

// Disjunctives

// SILLUQ see common section at the end of the file
pub(crate) const SILLUQ_POETRY_INFO: AccentMetaData = AccentMetaData {
    disjunctive_group: Some(DisjunctiveGroup::PoetryTier1),
    ..SILLUQ_COMMON_INFO
};

// Oleh Weyored compound accent
pub(crate) const OLEH_WEYORED_INFO: AccentMetaData = AccentMetaData {
    english_name: "Oleh WeYored",
    hebrew_name: "עֹלֶה וְיֹרֵד",
    hebrew_concept: "ascending and descending",
    sbl_academic: "ʿōleh wəyōrēd",
    cantillation_symbol: CantillationSymbol {
        primary_mark: &MARK_OLE,
        secondary_mark: Some(&MARK_MERKHA),
    },
    alternate_names: Some(InternalAlternateNames {
        english_name: "Mahpakh and Merkha",
        hebrew_name: "מַהְפַּךְ וּמֵרְכָא",
        hebrew_concept: "turning round and prolonging",
        sbl_academic: "mahpak ûmērəkāʾ",
    }),
    compound_type: Some(InternalCompoundType::CanSpanTwoWords),
    notes: Some(
        r#"The primary_mark looks like a Mehuppakh, but is located above the 
consonant in stead of below. It is then called OLE. 
When preceded by no place to attach, Yored remains alone.
The alternate BHS naming is fabricated"#,
    ),
    kind: Some(InternalAccentKind::Primary),
    category: Some(InternalAccentCategory::Disjunctive),
    disjunctive_group: Some(DisjunctiveGroup::PoetryTier1),
    traditions: TRADITION_NAMES_OLEH_WEYORED,
};

// ATNACH see PROSE section above
pub(crate) const ATNACH_POETRY_INFO: AccentMetaData = AccentMetaData {
    disjunctive_group: Some(DisjunctiveGroup::PoetryTier1),
    ..ATNACH_COMMON_INFO
};

pub(crate) const REVIA_GADOL_INFO: AccentMetaData = AccentMetaData {
    english_name: "Revia Gadol",
    hebrew_name: "רְבִיעַ גָּדוֹל",
    hebrew_concept: "big fourth",
    sbl_academic: "rəbîaʿ gādôl",
    cantillation_symbol: CantillationSymbol {
        primary_mark: &MARK_REVIA,
        secondary_mark: None,
    },
    alternate_names: None,
    compound_type: None,
    notes: Some(r#"Equivalent to Revia in prose."#),
    kind: Some(InternalAccentKind::Primary),
    category: Some(InternalAccentCategory::Disjunctive),
    disjunctive_group: Some(DisjunctiveGroup::PoetryTier2),
    traditions: TRADITION_NAMES_REVIA,
};

pub(crate) const REVIA_MUGRASH_INFO: AccentMetaData = AccentMetaData {
    english_name: "Revia Mugrash",
    hebrew_name: "רְבִיעַ מֻגְרָשׁ",
    hebrew_concept: "exiled fourth",
    sbl_academic: "rəbîaʿ mugrāš",
    cantillation_symbol: CantillationSymbol {
        primary_mark: &MARK_GERESH_MUQDAM,
        secondary_mark: Some(&MARK_REVIA),
    },
    alternate_names: None,
    compound_type: Some(InternalCompoundType::Standard),
    notes: Some(r#"Revia with Geresh secondary mark; indicates exiled position."#),
    kind: Some(InternalAccentKind::Primary),
    category: Some(InternalAccentCategory::Disjunctive),
    disjunctive_group: Some(DisjunctiveGroup::PoetryTier2),
    traditions: TRADITION_NAMES_GERESH,
};

pub(crate) const SHALSHELET_GADOL_INFO: AccentMetaData = AccentMetaData {
    english_name: "Shalshelet Gadol",
    hebrew_name: "שַׁלְשֶׁלֶת גָּדוֹל",
    hebrew_concept: "large chain or link",
    sbl_academic: "šalšelet gādôl",
    cantillation_symbol: CantillationSymbol {
        primary_mark: &MARK_SHALSHELET,
        secondary_mark: Some(&MARK_PASEQ),
    },
    alternate_names: None,
    compound_type: Some(InternalCompoundType::ContainsPaseq),
    notes: Some(r#"Poetic variant of Shalshelet; larger chain form."#),
    kind: Some(InternalAccentKind::Primary),
    category: Some(InternalAccentCategory::Disjunctive),
    disjunctive_group: Some(DisjunctiveGroup::PoetryTier2),
    traditions: TRADITION_NAMES_SHALSHELET_GADOL,
};

pub(crate) const TSINNOR_INFO: AccentMetaData = AccentMetaData {
    english_name: "Tsinnor",
    hebrew_name: "צִנּוֹר",
    hebrew_concept: "pipe or tube",
    sbl_academic: "ṣinnôr",
    cantillation_symbol: CantillationSymbol {
        primary_mark: &MARK_ZINOR,
        secondary_mark: None,
    },
    alternate_names: Some(InternalAlternateNames {
        english_name: "Zarqa",
        hebrew_name: "זַרְקָא",
        hebrew_concept: "to sprinkle, scatter",
        sbl_academic: "zarqāʾ",
    }),
    compound_type: None,
    notes: Some(r#"Poetry equivalent of Zarqa; appears in poetic books."#),
    kind: Some(InternalAccentKind::Primary),
    category: Some(InternalAccentCategory::Disjunctive),
    disjunctive_group: Some(DisjunctiveGroup::PoetryTier2),
    traditions: TRADITION_NAMES_ZARQA,
};

pub(crate) const REVIA_QATON_INFO: AccentMetaData = AccentMetaData {
    english_name: "Revia Qaton",
    hebrew_name: "רְבִיעַ קָטוֹן",
    hebrew_concept: "small fourth",
    sbl_academic: "rəbîaʿ qāṭôn",
    cantillation_symbol: CantillationSymbol {
        primary_mark: &MARK_REVIA,
        secondary_mark: None,
    },
    alternate_names: None,
    compound_type: None,
    notes: Some(r#"After that occurs Oleh Weyored"#),
    kind: Some(InternalAccentKind::Primary),
    category: Some(InternalAccentCategory::Disjunctive),
    disjunctive_group: Some(DisjunctiveGroup::PoetryTier2),
    traditions: TRADITION_NAMES_REVIA,
};

pub(crate) const DECHI_INFO: AccentMetaData = AccentMetaData {
    english_name: "Dechi",
    hebrew_name: "דֶּחִי",
    hebrew_concept: "to push or drive away",
    sbl_academic: "deḥî",
    cantillation_symbol: CantillationSymbol {
        primary_mark: &MARK_DEHI,
        secondary_mark: None,
    },
    alternate_names: Some(InternalAlternateNames {
        english_name: "Tiphcha",
        hebrew_name: "טִפְחָא",
        hebrew_concept: "handbreadth or diagonal",
        sbl_academic: "ṭipḥāʾ",
    }),
    compound_type: None,
    notes: Some(r#"Poetry Level 2 disjunctive; related to Tiphcha."#),
    kind: Some(InternalAccentKind::Primary),
    category: Some(InternalAccentCategory::Disjunctive),
    disjunctive_group: Some(DisjunctiveGroup::PoetryTier2),
    traditions: TRADITION_NAMES_DEHI,
};

// PAZER see PROSE section above
pub(crate) const PAZER_POETRY_INFO: AccentMetaData = AccentMetaData {
    disjunctive_group: Some(DisjunctiveGroup::PoetryTier3),
    ..PAZER_COMMON_INFO
};

// Mehuppakh Legarmeh compound accent
pub(crate) const MEHUPPAKH_LEGARMEH_INFO: AccentMetaData = AccentMetaData {
    english_name: "Mehuppakh Legarmeh",
    hebrew_name: "מְהֻפָּךְ לְגַרְמֵהּ",
    hebrew_concept: "reversed to its own",
    sbl_academic: "məhuppāk ləgarmēh",
    cantillation_symbol: CantillationSymbol {
        primary_mark: &MARK_MAHAPAKH,
        secondary_mark: Some(&MARK_PASEQ),
    },
    alternate_names: None,
    compound_type: Some(InternalCompoundType::ContainsPaseq),
    notes: Some(
        r#"While the search results suggest that Mahpach Legarmeh as a complete compound 
term is most distinctly associated with the Ashkenazi tradition, all four 
traditions recognize the same grammatical function (a Mahpakh functioning 
disjunctively with a Paseq). 
The other traditions may use the base name Mahpakh, and determine the Legarmeh
function from context, rather than using the full compound name systematically. 
This reflects a broader pattern where Ashkenazi terminology tends to be more
explicit with compound names (e.g., Munach Legarmeh), while Sephardi and 
other traditions may use simpler designations."#,
    ),
    kind: Some(InternalAccentKind::Primary),
    category: Some(InternalAccentCategory::Disjunctive),
    disjunctive_group: Some(DisjunctiveGroup::PoetryTier3),
    traditions: TRADITION_NAMES_MEHUPPAKH_LEGARMEH,
};

// Azla Legarmeh compound accent
pub(crate) const AZLA_LEGARMEH_INFO: AccentMetaData = AccentMetaData {
    english_name: "Azla Legarmeh",
    hebrew_name: "אַזְלָא לְגַרְמֶהּ",
    hebrew_concept: "goes to its own",
    sbl_academic: "ʾazlāʾ ləgarmēh",
    cantillation_symbol: CantillationSymbol {
        primary_mark: &MARK_QADMA,
        secondary_mark: Some(&MARK_PASEQ),
    },
    alternate_names: None,
    compound_type: Some(InternalCompoundType::ContainsPaseq),
    notes: Some(r#"Compound disjunctive in poetry; Qadma with Paseq."#),
    kind: Some(InternalAccentKind::Primary),
    category: Some(InternalAccentCategory::Disjunctive),
    disjunctive_group: Some(DisjunctiveGroup::PoetryTier3),
    traditions: TRADITION_NAMES_AZLA_LEGARMEH,
};

// MUNACH see PROSE section above

// MERKHA see PROSE section above

pub(crate) const ILLUY_INFO: AccentMetaData = AccentMetaData {
    english_name: "Illuy",
    hebrew_name: "עִלּוּי",
    hebrew_concept: "elevation or raising",
    sbl_academic: "ʿillûy",
    cantillation_symbol: CantillationSymbol {
        primary_mark: &MARK_ILUY,
        secondary_mark: None,
    },
    alternate_names: None,
    compound_type: None,
    notes: Some(r#"also called Munach superior"#),
    kind: Some(InternalAccentKind::Primary),
    category: Some(InternalAccentCategory::Conjunctive),
    disjunctive_group: None,
    traditions: TRADITION_NAMES_ILUY,
};

pub(crate) const TARCHA_INFO: AccentMetaData = AccentMetaData {
    english_name: "Tarcha",
    hebrew_name: "טַרְחָא",
    hebrew_concept: "trouble, difficulty, hardship, toil",
    sbl_academic: "ṭarḥāʾ",
    cantillation_symbol: CantillationSymbol {
        primary_mark: &MARK_TIPEHA,
        secondary_mark: None,
    },
    alternate_names: None,
    compound_type: None,
    notes: Some(
        r#"it refers to the effort, strain, or inconvenience involved in doing something."#,
    ),
    kind: Some(InternalAccentKind::Primary),
    category: Some(InternalAccentCategory::Conjunctive),
    disjunctive_group: None,
    traditions: TRADITION_NAMES_TIPEHA,
};

// GALGAL see PROSE section above

pub(crate) const MEHUPPAKH_INFO: AccentMetaData = AccentMetaData {
    english_name: "Mehuppakh",
    hebrew_name: "מְהֻפָּ֤ךְ",
    hebrew_concept: "reversed",
    sbl_academic: "məhuppāk",
    cantillation_symbol: CantillationSymbol {
        primary_mark: &MARK_MAHAPAKH,
        secondary_mark: None,
    },
    alternate_names: Some(InternalAlternateNames {
        english_name: "Mahpakh",
        hebrew_name: "מַהְפַּךְ",
        hebrew_concept: "turning round",
        sbl_academic: "mahpak",
    }),
    compound_type: None,
    notes: Some(r#"Poetic conjunctive; variant spelling of Mahpakh."#),
    kind: Some(InternalAccentKind::Primary),
    category: Some(InternalAccentCategory::Conjunctive),
    disjunctive_group: None,
    traditions: TRADITION_NAMES_MAHAPAKH,
};

// AZLA see PROSE section above

pub(crate) const SHALSHELET_QETANNAH_INFO: AccentMetaData = AccentMetaData {
    english_name: "Shalshelet Qetannah",
    hebrew_name: "שַׁלְשֶׁלֶת קְטַנָּה",
    hebrew_concept: "small chain",
    sbl_academic: "šalšelet qəṭannâ",
    cantillation_symbol: CantillationSymbol {
        primary_mark: &MARK_SHALSHELET,
        secondary_mark: None,
    },
    alternate_names: None,
    compound_type: None,
    notes: Some(r#"Poetic conjunctive; smaller chain form."#),
    kind: Some(InternalAccentKind::Primary),
    category: Some(InternalAccentCategory::Conjunctive),
    disjunctive_group: None,
    traditions: TRADITION_NAMES_SHALSHELET,
};

// Tsinnorit Merkha compound accent
pub(crate) const TSINNORIT_MERKHA_INFO: AccentMetaData = AccentMetaData {
    english_name: "Tsinnorit Merkha",
    hebrew_name: "צִנּוֹרִת מֵרְכָא",
    hebrew_concept: "pipe of continuation",
    sbl_academic: "ṣinnôrīt mērəkāʾ",
    cantillation_symbol: CantillationSymbol {
        primary_mark: &MARK_ZARQA,
        secondary_mark: Some(&MARK_MERKHA),
    },
    alternate_names: None,
    compound_type: Some(InternalCompoundType::CanSpanTwoWords),
    notes: Some(r#"Compound conjunctive in poetry; Tsinnor with Merkha secondary."#),
    kind: Some(InternalAccentKind::Primary),
    category: Some(InternalAccentCategory::Conjunctive),
    disjunctive_group: None,
    traditions: TRADITION_NAMES_TSINNORIT_MERKHA,
};

// Tsinnorit Mahpakh compound accent
pub(crate) const TSINNORIT_MAHPAKH_INFO: AccentMetaData = AccentMetaData {
    english_name: "Tsinnorit Mahpakh",
    hebrew_name: "צִנּוֹרִת מַהְפַּךְ",
    hebrew_concept: "pipe of reversal",
    sbl_academic: "ṣinnôrīt mahpak",
    cantillation_symbol: CantillationSymbol {
        primary_mark: &MARK_ZARQA,
        secondary_mark: Some(&MARK_MAHAPAKH),
    },
    alternate_names: None,
    compound_type: Some(InternalCompoundType::CanSpanTwoWords),
    notes: Some(r#"Compound conjunctive in poetry; Tsinnor with Mahpakh secondary."#),
    kind: Some(InternalAccentKind::Primary),
    category: Some(InternalAccentCategory::Conjunctive),
    disjunctive_group: None,
    traditions: TRADITION_NAMES_TSINNORIT_MAHPACH,
};

//AtnachChaphuh
pub(crate) const ATNACH_HAPHUKH_INFO: AccentMetaData = AccentMetaData {
    english_name: "Atnach Haphukh",
    hebrew_name: "אַתְנַח הָפוּךְ",
    hebrew_concept: "inverted/reversed atnach",
    sbl_academic: "ʾatnaḥ hāpûk",
    cantillation_symbol: CantillationSymbol {
        primary_mark: &MARK_ATNAH_HAFUKH,
        secondary_mark: None,
    },
    alternate_names: None,
    compound_type: None,
    notes: Some(r#"Atnach Haphukh serves Oleh WeYored"#),
    kind: Some(InternalAccentKind::Primary),
    category: Some(InternalAccentCategory::Conjunctive),
    disjunctive_group: None,
    traditions: TRADITION_NAMES_ATNACH_HAPHUKH,
};

// METEG see prose
/********************************************************
 *                      PSEUDO ACCENT
 *******************************************************/

pub(crate) const SOPH_PASUQ_INFO: AccentMetaData = AccentMetaData {
    english_name: "Soph Pasuq",
    hebrew_name: "סוֹף פָּסוּק",
    hebrew_concept: "end of verse",
    sbl_academic: "sôp pāsûq",
    cantillation_symbol: CantillationSymbol {
        primary_mark: &MARK_SOPH_PASUQ,
        secondary_mark: None,
    },
    alternate_names: None,
    compound_type: None,
    notes: Some(
        r#"Function: Primarily denotes the end of a verse or sentence, analogous to a
period, but not always. However, its application is not absolute; certain
scholarly traditions equate its disjunctive weight to that of Silluq, while
other sholars treat them as as equal as the Silluq (a disjuntive). It doesn't 
carry any theological or interpretive meaning beyond marking a boundary"#,
    ),
    kind: None,
    category: None,
    disjunctive_group: None,
    traditions: TRADITION_NAMES_SOPH_PASUQ,
};

pub(crate) const MAQQAPH_INFO: AccentMetaData = AccentMetaData {
    english_name: "Maqqaph",
    hebrew_name: "מַקָּף",
    hebrew_concept: "binder",
    sbl_academic: "maqqēp",
    cantillation_symbol: CantillationSymbol {
        primary_mark: &MARK_MAQAF,
        secondary_mark: None,
    },
    alternate_names: None,
    compound_type: None,
    notes: Some(
        r#"Function: Serves as a hyphenation or binding agent that connects words into a
single phonetic or semantic unit, functioning equivalently to conjunctive accents.
It does have the function of binding words together, just like the conjunctives.
Can link two (or more) short words together after which they function as 
a single compound word bearing a single primary Hebrew accent."#,
    ),
    kind: None,
    category: None,
    disjunctive_group: None,
    traditions: TRADITION_NAMES_MAQAF,
};

pub(crate) const PASEQ_INFO: AccentMetaData = AccentMetaData {
    english_name: "Paseq",
    hebrew_name: "פָּסֵק",
    hebrew_concept: "to pause, to stop or to interrupt",
    sbl_academic: "pāsēq",
    cantillation_symbol: CantillationSymbol {
        primary_mark: &MARK_PASEQ,
        secondary_mark: None,
    },
    alternate_names: None,
    compound_type: None,
    notes: Some(
        r#"Function: Acts as a separator or divider. It may appear in conjunction with a 
Hebrew accent to modify its function but does not operate as an independent
accent mark. It can be part of a Hebrew Accent, but not as an individual
accent. It's indicating that someone or something is stopping temporarily or 
creating a pause.
The paseq appears in the Tanakh as a standalone mark that is not part of a compound accent.
In Masoretic punctuation, the paseq serves as a \"minor pause\" or a separator, 
similar to a comma or a semicolon in English. While it often appears in 
conjunction with accents (such as the munah legarmeh, where it signals a
specific melodic pause), it also occurs independently to separate phrases or
words within a verse to clarify the reading and meaning.
In these instances, it acts as a structural divider rather than a musical
modifier for a specific accent, indicating that the reader should make a 
brief pause before proceeding to the next word."#,
    ),
    kind: None,
    category: None,
    disjunctive_group: None,
    traditions: TRADITION_NAMES_PASEQ,
};

/********************************************************
 *                      COMMON ACCENT INFO's
 *******************************************************/

const SILLUQ_COMMON_INFO: AccentMetaData = AccentMetaData {
    english_name: "Silluq",
    hebrew_name: "סִלּוּק",
    hebrew_concept: "close, cessation",
    sbl_academic: "sillûq",
    cantillation_symbol: CantillationSymbol {
        primary_mark: &MARK_METEG,
        secondary_mark: None,
    },
    alternate_names: None,
    compound_type: None,
    notes: Some(
        r#"The terms Silluq and Sof Pasuq are indifferently used for the final accent of 
the verse. It is possible to have both a Silluq and Meteg in one word,
where the Meteg comes before the Silluq. The Silluq appears once per verse."#,
    ),
    kind: Some(InternalAccentKind::Primary),
    category: Some(InternalAccentCategory::Disjunctive),
    disjunctive_group: Some(DisjunctiveGroup::ProseTier1),
    traditions: TRADITION_NAMES_SILLUQ,
};

const ATNACH_COMMON_INFO: AccentMetaData = AccentMetaData {
    english_name: "Atnach",
    hebrew_name: "אַתְנַח",
    hebrew_concept: "a causing to rest",
    sbl_academic: "ʾatnaḥ",
    cantillation_symbol: CantillationSymbol {
        primary_mark: &MARK_ETNAHTA,
        secondary_mark: None,
    },
    alternate_names: None,
    compound_type: None,
    notes: Some(
        r#"The major disjunctive accent dividing the verse in two halves.
It appears only once per verse"#,
    ),
    kind: Some(InternalAccentKind::Primary),
    category: Some(InternalAccentCategory::Disjunctive),
    disjunctive_group: None,
    traditions: TRADITION_NAMES_ETNAHTA,
};

const PAZER_COMMON_INFO: AccentMetaData = AccentMetaData {
    english_name: "Pazer",
    hebrew_name: "פָּזֶר",
    hebrew_concept: "lavish or scatter",
    sbl_academic: "pāzer",
    cantillation_symbol: CantillationSymbol {
        primary_mark: &MARK_PAZER,
        secondary_mark: None,
    },
    alternate_names: None,
    compound_type: None,
    notes: Some(
        r#"Level 4 disjunctive; can appear in place of Zaqeph Qaton in certain conditions."#,
    ),
    kind: Some(InternalAccentKind::Primary),
    category: Some(InternalAccentCategory::Disjunctive),
    disjunctive_group: None,
    traditions: TRADITION_NAMES_PAZER,
};

/*
does the paseq appear in the tanach, but not part of a compound accent like munah legarmeh?

MISTRALL SMALL 4
---------------------
Yes, the **paseq** (ֽ) does appear in the Tanakh (Hebrew Bible), but it is relatively rare compared to other cantillation marks. The paseq is a vertical line that serves as a **separating accent**, often marking a pause or break in the reading of the text. It is distinct from compound accents like the **munah legarmeh** (֣ ֚), which combine two marks to indicate a more complex melodic pattern.

### Key Points About the Paseq:
1. **Function**: The paseq is used to indicate a pause or separation between words or phrases, often where the logical or syntactic flow of the sentence might otherwise suggest a connection.
2. **Appearance**: It is a single vertical line (ֽ) placed above the word it modifies.
3. **Distribution**: While it appears in the Tanakh, it is not as common as other cantillation marks like the *etnaḥta* (֑) or *sof pasuk* (׃). It is more frequently found in poetic sections (e.g., Psalms, Proverbs, Job) or in places where the text requires a clear pause for clarity.
4. **Comparison to Compound Accents**: Unlike compound accents (e.g., *munah legarmeh*, *dehi*, *azla legarmeh*), the paseq is a standalone mark and does not combine with other accents to form a compound melody.

### Example in the Tanakh:
One well-known example of the paseq is in **Psalm 119:161** (שָׁרְשַׁי כַּעֲפַר־אָֽרֶץ׃), where it appears before the word "אָֽרֶץ" (earth) to indicate a pause. This helps clarify the structure of the verse.

### Summary:
- The paseq does appear in the Tanakh.
- It is not part of a compound accent like the *munah legarmeh*.
- Its primary role is to mark a pause or separation in the text.

claude haiku:
-------------
I need to search for information about the Paseq accent in the Tanach and whether it appears independently or only in compound forms like Munah Legarmeh.
Based on my search results, I can provide you with a clear answer about the Paseq in the Tanach.

## The Paseq in Independent and Compound Forms

**Yes, the Paseq does appear independently in the Tanach, and it also appears as part of compound accent patterns like Munah Legarmeh.** However, it's important to clarify what the Paseq actually is.

The **Paseq (׀) is technically not a cantillation accent** but rather a punctuation mark or separator. Its name means "separator" in Hebrew, though this name was a medieval innovation. The Paseq functions as a vertical stroke that appears in the Westminster Leningrad Codex over **500 times**, and its purpose is to separate or highlight elements in the text for clarity.

### Paseq Standalone vs. in Compounds

According to the sources, the Paseq appears:

- **Independently**: as a separator between words in various contexts, such as between words ending and beginning with the same letters, or between contradictory terms

- **In compound patterns**: The Paseq is a key component of **Munah Legarmeh** (מֻנַּח לְגַרְמֵ֣הּ). In this pattern, when there are two Munachs before a Revia, **a vertical line (Paseq) is drawn between the words** to indicate this special sequence. Munah Legarmeh occurs **283 times in the Torah** and **337 times in the Prophetic Books**, compared to regular Munach which is far more common (8,777 times in the Torah alone).

So the Paseq serves a dual role: it operates as an independent punctuation mark for separation and emphasis, and it also functions as a distinguishing element within the Munah Legarmeh compound accent pattern.

GTP-6-LUNA
----------
Yes. The paseq (׀) appears in the Tanach on its own, not only as part of munach legarmeh. For example, Genesis 1:5 has אֱלֹהִ֤ים׀ לָאוֹר֙: the paseq follows Elohim and is not paired with munach as munach legarmeh. Wikipedia

One caution: the mark itself doesn’t tell you whether it is an independent paseq or part of a legarmeh accent; you have to consider the accent and the words’ role in the verse. m
*/
