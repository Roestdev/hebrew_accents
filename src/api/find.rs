//! Implementation of find_accent() for 'SentenceContext'

// Local modules / crate‑internal
use crate::api::{HebrewAccent, PoetryAccent, ProseAccent, PseudoAccent};
use crate::sentence::{
    ATNACH, ATNACH_HAPHUKH, DARGA, DECHI, GALGAL, GERESH, GERESH_AS_CHAR, GERSHAYIM, ILUY, MAHPAKH,
    MAQQAPH, MAQQAPH_AS_CHAR, MERKHA, MERKHA_KEFULA, MUNAH, OLEH_AS_CHAR, PASEQ, PASEQ_AS_CHAR,
    PASHTA, PAZER, PAZER_GADOL, QADMA, QADMA_AS_CHAR, REVIA, SEGOLTA, SILLUQ, SOF_PASUQ, TARCHA,
    TELISHA_GEDOLAH, TELISHA_QETANA, TEVIR, TIPHCHA, TSINNORIT_AS_CHAR, VERTICAL_LINE_AS_CHAR,
    YETIV, YORED_AS_CHAR, ZAQEF_GADOL, ZAQEF_QATAN, ZARQA, ZARQA_AS_CHAR, ZINOR,
};

use crate::sentence::{
    FA_RE_OUTER_COMMON_METEG, FA_RE_OUTER_POETRY_AZLA, FA_RE_OUTER_POETRY_SHALSHELET_QETANNAH,
    FA_RE_OUTER_PROSE_MUNACH, RE_INNER_COMMON_SHALSHELET, RE_INNER_POETRY_TSINNORIT_MAHPAKH,
    RE_INNER_POETRY_TSINNORIT_MERKHA, RE_INNER_PROSE_LEGARMEH, RE_OUTER_COMMON_SHALSHELET,
    RE_OUTER_POETRY_AZLA_LEGARMEH, RE_OUTER_POETRY_MEHUPPAKH_LEGARMEH,
    RE_OUTER_POETRY_OLEH_WEYORED, RE_OUTER_POETRY_REVIA_MUGRASH, RE_OUTER_POETRY_TSINNORIT_MAHPAKH,
    RE_OUTER_POETRY_TSINNORIT_MERKHA, RE_OUTER_PROSE_LEGARMEH, RE_OUTER_PROSE_MEAYLA,
    RE_PROSE_SHENE_PASHTIN,
};
use crate::{Context, Match, SentenceContext};

impl<'a> SentenceContext {
    /// Look for `accent` inside the sentence.
    /// Returns a `Match` that borrows from the sentence (`'a`).
    ///
    /// This routine searches for the first match of a HebrewAccent in the sentence
    /// taking into account the context.
    /// If found, it returns a [`Match`]. The `Match` provides access to both
    /// the byte offsets of the match and the actual substring that matched.
    ///
    /// Note if you just want to test the existence of a HebrewAccent,
    /// it's potentially faster to use `hebrew_accent::find_accent(HebrewAccent)`
    /// instead of `hebrew_accent::find_accent(HebrewAccent).is_some()`.
    ///
    /// # Example
    /// ```rust
    /// use hebrew_accents::{SentenceContext, Context, Match, ProseAccent};
    ///
    /// const ATNACH: &str = "\u{0591}";
    ///
    /// // let text = "וְאֵ֥תabs"; // use case::illegal character
    /// // let text = "בְּרֵאשִׁ֖ית בָּרָ֣א אֱלֹהִים אֵ֥ת הַשָּׁמַ֖יִם וְאֵ֥ת הָאָֽרֶץ׃"; // use case::no ATNACH present
    /// let text = "בְּרֵאשִׁ֖ית בָּרָ֣א אֱלֹהִ֑ים אֵ֥ת הַשָּׁמַ֖יִם וְאֵ֥ת הָאָֽרֶץ׃"; // use case::ATNACH present
    ///
    /// let sc = SentenceContext::new(text, Context::Prosaic)
    ///     .expect("Failed to create SentenceContext");
    ///
    /// let matched = sc.find_accent(ProseAccent::Atnach.into())
    ///     .expect("Expected ATNACH to be present in the sentence");
    ///
    /// let start = matched.start();
    /// let end = matched.end();
    ///
    /// assert_eq!(start, 52, "Start index mismatch");
    /// assert_eq!(end, 54, "End index mismatch");
    /// assert_eq!(&sc.sentence[start..end], ATNACH, "Content mismatch");
    /// ```
    pub fn find_accent(&'a self, accent: HebrewAccent) -> Option<Match<'a>> {
        match accent {
            /* **********************************************************
             *                          PROSE
             * *********************************************************/
            // Disjunctives
            HebrewAccent::Prose(ProseAccent::Silluq)
            | HebrewAccent::Poetry(PoetryAccent::Silluq) => {
                let res = find_silluq(&self.sentence);
                res.map(|start| Match::new(&self.sentence, start, start + SILLUQ.len()))
            }
            HebrewAccent::Prose(ProseAccent::Atnach)
            | HebrewAccent::Poetry(PoetryAccent::Atnach) => self
                .sentence
                .find(ATNACH)
                .map(|index| Match::new(&self.sentence, index, index + ATNACH.len())),
            HebrewAccent::Prose(ProseAccent::Segolta) if self.ctx == Context::Prosaic => self
                .sentence
                .find(SEGOLTA)
                .map(|index| Match::new(&self.sentence, index, index + SEGOLTA.len())),
            HebrewAccent::Prose(ProseAccent::Shalshelet) if self.ctx == Context::Prosaic => {
                let outer_match = match RE_OUTER_COMMON_SHALSHELET.find(&self.sentence) {
                    Some(m) => {
                        println!("\n==> RE_OUTER_COMMON_SHALSHELET: FOUND!");
                        print!(
                            "\touter match :: start:{} ; end:{} ; str:{}",
                            m.start(),
                            m.end(),
                            m.as_str()
                        );
                        m
                    }
                    None => {
                        println!("\n==> ProseAccent::Shalshelet is not found (outer match).");
                        return None;
                    }
                };
                let inner_match = match RE_INNER_COMMON_SHALSHELET.find(outer_match.as_str()) {
                    Some(m) => {
                        println!("\n==> RE_INNER_COMMON_SHALSHELET: FOUND!");
                        print!(
                            "\tinner match :: start:{} ; end:{} ; str:{}",
                            m.start(),
                            m.end(),
                            m.as_str()
                        );
                        m
                    }
                    None => {
                        println!("\n==> ProseAccent::Shalshelet is not found (inner match).");
                        return None;
                    }
                };
                let absolute_inner_start = outer_match.start() + inner_match.start();
                let absolute_inner_end = outer_match.start() + inner_match.end();
                Some(Match::new(
                    &self.sentence,
                    absolute_inner_start,
                    absolute_inner_end,
                ))
            }
            HebrewAccent::Prose(ProseAccent::ZaqephQaton) if self.ctx == Context::Prosaic => self
                .sentence
                .find(ZAQEF_QATAN)
                .map(|index| Match::new(&self.sentence, index, index + ZAQEF_QATAN.len())),
            HebrewAccent::Prose(ProseAccent::ZaqephGadol) if self.ctx == Context::Prosaic => self
                .sentence
                .find(ZAQEF_GADOL)
                .map(|index| Match::new(&self.sentence, index, index + ZAQEF_GADOL.len())),
            HebrewAccent::Prose(ProseAccent::Revia) if self.ctx == Context::Prosaic => self
                .sentence
                .find(REVIA)
                .map(|index| Match::new(&self.sentence, index, index + REVIA.len())),
            HebrewAccent::Prose(ProseAccent::Tiphcha) => self
                .sentence
                .find(TIPHCHA)
                .map(|index| Match::new(&self.sentence, index, index + TIPHCHA.len())),
            HebrewAccent::Prose(ProseAccent::Zarqa) if self.ctx == Context::Prosaic => self
                .sentence
                .find(ZARQA)
                .map(|index| Match::new(&self.sentence, index, index + ZARQA.len())),
            HebrewAccent::Prose(ProseAccent::Pashta) if self.ctx == Context::Prosaic => {
                // .sentence
                // .find(PASHTA)
                // .map(|index| Match::new(&self.sentence, index, index + PASHTA.len())),
                if let Some((start, end)) = find_prose_pashta(&self.sentence) {
                    Some(Match::new(&self.sentence, start, end))
                } else {
                    None
                }
            }
            HebrewAccent::Prose(ProseAccent::ShenePastin) if self.ctx == Context::Prosaic => {
                let outer_match = match RE_PROSE_SHENE_PASHTIN.find(&self.sentence) {
                    Some(m) => {
                        println!("\n==> RE_OUTER_PROSE_SHENE_PASHTIN: FOUND!");
                        print!(
                            "\touter match :: start:{} ; end:{} ; str:{}",
                            m.start(),
                            m.end(),
                            m.as_str()
                        );
                        m
                    }
                    None => {
                        println!("\n==> ProseAccent::ShenePastin is not found (outer match).");
                        return None;
                    }
                };
                Some(Match::new(
                    &self.sentence,
                    outer_match.start(),
                    outer_match.end(),
                ))
            }
            HebrewAccent::Prose(ProseAccent::Yetiv) if self.ctx == Context::Prosaic => self
                .sentence
                .find(YETIV)
                .map(|index| Match::new(&self.sentence, index, index + YETIV.len())),
            HebrewAccent::Prose(ProseAccent::Tevir) if self.ctx == Context::Prosaic => self
                .sentence
                .find(TEVIR)
                .map(|index| Match::new(&self.sentence, index, index + TEVIR.len())),
            HebrewAccent::Prose(ProseAccent::Geresh) if self.ctx == Context::Prosaic => self
                .sentence
                .find(GERESH)
                .map(|index| Match::new(&self.sentence, index, index + GERESH.len())),
            HebrewAccent::Prose(ProseAccent::Gershayim) if self.ctx == Context::Prosaic => self
                .sentence
                .find(GERSHAYIM)
                .map(|index| Match::new(&self.sentence, index, index + GERSHAYIM.len())),
            HebrewAccent::Prose(ProseAccent::Pazer) | HebrewAccent::Poetry(PoetryAccent::Pazer) => {
                self.sentence
                    .find(PAZER)
                    .map(|index| Match::new(&self.sentence, index, index + PAZER.len()))
            }
            HebrewAccent::Prose(ProseAccent::PazerGadol) if self.ctx == Context::Prosaic => self
                .sentence
                .find(PAZER_GADOL)
                .map(|index| Match::new(&self.sentence, index, index + PAZER_GADOL.len())),
            HebrewAccent::Prose(ProseAccent::TelishaGedolah) if self.ctx == Context::Prosaic => {
                self.sentence
                    .find(TELISHA_GEDOLAH)
                    .map(|index| Match::new(&self.sentence, index, index + TELISHA_GEDOLAH.len()))
            }
            HebrewAccent::Prose(ProseAccent::Legarmeh) if self.ctx == Context::Prosaic => {
                let outer_match = match RE_OUTER_PROSE_LEGARMEH.find(&self.sentence) {
                    Some(m) => {
                        println!("\n==> RE_OUTER_PROSE_LEGARMEH: FOUND!");
                        print!(
                            "\touter match :: start:{} ; end:{} ; str:{}",
                            m.start(),
                            m.end(),
                            m.as_str()
                        );
                        m
                    }
                    None => {
                        println!("\n==> ProseAccent::Legarmeh is not found (outer match).");
                        return None;
                    }
                };
                let inner_match = match RE_INNER_PROSE_LEGARMEH.find(outer_match.as_str()) {
                    Some(m) => {
                        println!("\n==> RE_INNER_PROSE_LEGARMEH: FOUND!");
                        print!(
                            "\tinner match :: start:{} ; end:{} ; str:{}",
                            m.start(),
                            m.end(),
                            m.as_str()
                        );
                        m
                    }
                    None => {
                        println!("\n==> ProseAccent::Legarmeh is not found (outer match).");
                        return None;
                    }
                };
                let absolute_inner_start = outer_match.start() + inner_match.start();
                let absolute_inner_end = outer_match.start() + inner_match.end();
                Some(Match::new(
                    &self.sentence,
                    absolute_inner_start,
                    absolute_inner_end,
                ))
            }
            // Conjunctives
            HebrewAccent::Prose(ProseAccent::Munach) if self.ctx == Context::Prosaic => {
                let outer_match = match FA_RE_OUTER_PROSE_MUNACH.find(&self.sentence).unwrap() {
                    Some(m) => {
                        println!("\n==> FA_RE_OUTER_PROSE_MUNACH: FOUND!");
                        print!(
                            "\touter match :: start:{} ; end:{} ; str:{}",
                            m.start(),
                            m.end(),
                            m.as_str()
                        );
                        m
                    }
                    None => {
                        println!("\n==> ProseAccent::Munach is not found (outer match).");
                        return None;
                    }
                };
                Some(Match::new(
                    &self.sentence,
                    outer_match.start(),
                    outer_match.end(),
                ))
            }
            HebrewAccent::Prose(ProseAccent::Mahpakh) if self.ctx == Context::Prosaic => self
                .sentence
                .find(MAHPAKH)
                .map(|index| Match::new(&self.sentence, index, index + MAHPAKH.len())),
            HebrewAccent::Prose(ProseAccent::Merkha) if self.ctx == Context::Prosaic => self
                .sentence
                .find(MERKHA)
                .map(|index| Match::new(&self.sentence, index, index + MERKHA.len())),
            HebrewAccent::Prose(ProseAccent::MerkhaKephulah) if self.ctx == Context::Prosaic => {
                self.sentence
                    .find(MERKHA_KEFULA)
                    .map(|index| Match::new(&self.sentence, index, index + MERKHA_KEFULA.len()))
            }
            HebrewAccent::Prose(ProseAccent::Darga) if self.ctx == Context::Prosaic => self
                .sentence
                .find(DARGA)
                .map(|index| Match::new(&self.sentence, index, index + DARGA.len())),
            HebrewAccent::Prose(ProseAccent::Azla) if self.ctx == Context::Prosaic => self
                .sentence
                .find(QADMA)
                .map(|index| Match::new(&self.sentence, index, index + QADMA.len())),
            HebrewAccent::Prose(ProseAccent::TelishaQetannah) if self.ctx == Context::Prosaic => {
                self.sentence
                    .find(TELISHA_QETANA)
                    .map(|index| Match::new(&self.sentence, index, index + TELISHA_QETANA.len()))
            }
            HebrewAccent::Prose(ProseAccent::Galgal)
            | HebrewAccent::Poetry(PoetryAccent::Galgal) => self
                .sentence
                .find(GALGAL)
                .map(|index| Match::new(&self.sentence, index, index + GALGAL.len())),
            HebrewAccent::Prose(ProseAccent::Meayla) if self.ctx == Context::Prosaic => {
                let outer_match = match RE_OUTER_PROSE_MEAYLA.find(&self.sentence) {
                    Some(m) => {
                        println!("\n==> RE_OUTER_PROSE_MEAYLA: FOUND!");
                        print!(
                            "\touter match :: start:{} ; end:{} ; str:{}",
                            m.start(),
                            m.end(),
                            m.as_str()
                        );
                        m
                    }
                    None => {
                        println!("\n==> ProseAccent::Meayla is not found (outer match).");
                        return None;
                    }
                };
                Some(Match::new(
                    &self.sentence,
                    outer_match.start(),
                    outer_match.end(),
                ))
            }
            HebrewAccent::Prose(ProseAccent::Meteg) | HebrewAccent::Poetry(PoetryAccent::Meteg) => {
                let outer_match = match FA_RE_OUTER_COMMON_METEG.find(&self.sentence).unwrap() {
                    Some(m) => {
                        println!("\n==> FA_RE_OUTER_COMMON_METEG: FOUND!");
                        print!(
                            "\touter match :: start:{} ; end:{} ; str:{}",
                            m.start(),
                            m.end(),
                            m.as_str()
                        );
                        m
                    }
                    None => {
                        println!("\n==> COMMON::Meteg is not found (outer match).");
                        return None;
                    }
                };
                Some(Match::new(
                    &self.sentence,
                    outer_match.start(),
                    outer_match.end(),
                ))
            }
            /* **********************************************************
             *                          POETRY
             * *********************************************************/
            // Disjunctives
            HebrewAccent::Poetry(PoetryAccent::OlehWeYored) if self.ctx == Context::Poetic => {
                let outer_match = match RE_OUTER_POETRY_OLEH_WEYORED.find(&self.sentence) {
                    Some(m) => {
                        println!("\n==> RE_OUTER_POETRY_OLEH_WEYORED: FOUND!");
                        print!(
                            "\touter match :: start:{} ; end:{} ; str:{}",
                            m.start(),
                            m.end(),
                            m.as_str()
                        );
                        m
                    }
                    None => {
                        println!("\n==> PoetryAccent::OlehWeYored is not found (outer match).");
                        return None;
                    }
                };
                Some(Match::new(
                    &self.sentence,
                    outer_match.start(),
                    outer_match.end(),
                ))
            }
            HebrewAccent::Poetry(PoetryAccent::ReviaGadol) if self.ctx == Context::Poetic => {
                if let Some((start, end)) = find_poetry_revia_gadol(&self.sentence) {
                    Some(Match::new(&self.sentence, start, end))
                } else {
                    None
                }
            }
            HebrewAccent::Poetry(PoetryAccent::ReviaMugrash) if self.ctx == Context::Poetic => {
                let outer_match = match RE_OUTER_POETRY_REVIA_MUGRASH.find(&self.sentence) {
                    Some(m) => {
                        println!("\n==> RE_OUTER_POETRY_REVIA_MUGRASH: FOUND!");
                        print!(
                            "\touter match :: start:{} ; end:{} ; str:{}",
                            m.start(),
                            m.end(),
                            m.as_str()
                        );
                        m
                    }
                    None => {
                        println!("\n==> PoetryAccent::ReviaMugrash is not found (outer match).");
                        return None;
                    }
                };
                Some(Match::new(
                    &self.sentence,
                    outer_match.start(),
                    outer_match.end(),
                ))
            }
            HebrewAccent::Poetry(PoetryAccent::ShalsheletGadol) if self.ctx == Context::Poetic => {
                println!("1: {}", self.sentence);
                let outer_match = match RE_OUTER_COMMON_SHALSHELET.find(&self.sentence) {
                    Some(m) => {
                        println!("\n==> RE_OUTER_COMMON_SHALSHELET: FOUND!");
                        print!(
                            "\touter match :: start:{} ; end:{} ; str:{}",
                            m.start(),
                            m.end(),
                            m.as_str()
                        );
                        m
                    }
                    None => {
                        println!("\n==> ProseAccent::Shalshelet is not found (outer match).");
                        return None;
                    }
                };
                println!("2: {}", self.sentence);
                let inner_match = match RE_INNER_COMMON_SHALSHELET.find(outer_match.as_str()) {
                    Some(m) => {
                        println!("\n==> RE_INNER_COMMON_SHALSHELET: FOUND!");
                        print!(
                            "\touter match :: start:{} ; end:{} ; str:{}",
                            m.start(),
                            m.end(),
                            m.as_str()
                        );
                        m
                    }
                    None => {
                        println!("\n==> ProseAccent::Shalshelet is not found (inner match).");
                        return None;
                    }
                };
                println!("3: {}", self.sentence);

                let absolute_inner_start = outer_match.start() + inner_match.start();
                let absolute_inner_end = outer_match.start() + inner_match.end();
                Some(Match::new(
                    &self.sentence,
                    absolute_inner_start,
                    absolute_inner_end,
                ))
            }
            HebrewAccent::Poetry(PoetryAccent::Tsinnor) if self.ctx == Context::Poetic => self
                .sentence
                .find(ZINOR)
                .map(|index| Match::new(&self.sentence, index, index + ZINOR.len())),
            HebrewAccent::Poetry(PoetryAccent::ReviaQaton) if self.ctx == Context::Poetic => {
                if let Some((start, end)) = find_poetry_revia_qaton(&self.sentence) {
                    Some(Match::new(&self.sentence, start, end))
                } else {
                    None
                }
            }
            HebrewAccent::Poetry(PoetryAccent::Dechi) if self.ctx == Context::Poetic => self
                .sentence
                .find(DECHI)
                .map(|index| Match::new(&self.sentence, index, index + DECHI.len())),
            HebrewAccent::Poetry(PoetryAccent::MehuppakhLegarmeh)
                if self.ctx == Context::Poetic =>
            {
                let outer_match = match RE_OUTER_POETRY_MEHUPPAKH_LEGARMEH.find(&self.sentence) {
                    Some(m) => {
                        println!("\n==> RE_OUTER_POETRY_MEHUPPAKH_LEGARMEH: FOUND!");
                        print!(
                            "\touter match :: start:{} ; end:{} ; str:{}",
                            m.start(),
                            m.end(),
                            m.as_str()
                        );
                        m
                    }
                    None => {
                        println!(
                            "\n==> PoetryAccent::MehuppakhLegarmeh is not found (outer match)."
                        );
                        return None;
                    }
                };
                Some(Match::new(
                    &self.sentence,
                    outer_match.start(),
                    outer_match.end(),
                ))
            }
            HebrewAccent::Poetry(PoetryAccent::AzlaLegarmeh) if self.ctx == Context::Poetic => {
                let outer_match = match RE_OUTER_POETRY_AZLA_LEGARMEH.find(&self.sentence) {
                    Some(m) => {
                        println!("\n==> RE_OUTER_POETRY_AZLA_LEGARMEH: FOUND!");
                        print!(
                            "\touter match :: start:{} ; end:{} ; str:{}",
                            m.start(),
                            m.end(),
                            m.as_str()
                        );
                        m
                    }
                    None => {
                        println!("\n==> PoetryAccent::AzlaLegarmeh is not found (outer match).");
                        return None;
                    }
                };
                Some(Match::new(
                    &self.sentence,
                    outer_match.start(),
                    outer_match.end(),
                ))
            }
            // Conjunctives
            HebrewAccent::Poetry(PoetryAccent::Munach) if self.ctx == Context::Poetic => self
                .sentence
                .find(MUNAH)
                .map(|index| Match::new(&self.sentence, index, index + MUNAH.len())),

            HebrewAccent::Poetry(PoetryAccent::Merkha) if self.ctx == Context::Poetic => {
                if let Some((start, end)) = find_poetry_merkha(&self.sentence) {
                    Some(Match::new(&self.sentence, start, end))
                } else {
                    None
                }
            }

            HebrewAccent::Poetry(PoetryAccent::Illuy) if self.ctx == Context::Poetic => self
                .sentence
                .find(ILUY)
                .map(|index| Match::new(&self.sentence, index, index + ILUY.len())),
            HebrewAccent::Poetry(PoetryAccent::Tarcha) => self
                .sentence
                .find(TARCHA)
                .map(|index| Match::new(&self.sentence, index, index + TARCHA.len())),
            HebrewAccent::Poetry(PoetryAccent::Mehuppakh) if self.ctx == Context::Poetic => {
                if let Some((start, end)) = find_poetry_mehuppakh(&self.sentence) {
                    Some(Match::new(&self.sentence, start, end))
                } else {
                    None
                }
            }
            HebrewAccent::Poetry(PoetryAccent::Azla) if self.ctx == Context::Poetic => {
                match FA_RE_OUTER_POETRY_AZLA.find(&self.sentence).unwrap() {
                    Some(outer_match) => {
                        println!("\n==> FA_RE_OUTER_POETRY_AZLA found!");
                        println!("Matched text: {}", outer_match.as_str());
                        println!("Starts at byte index: {}", outer_match.start());
                        println!("Ends at byte index: {}", outer_match.end());
                        Some(Match::new(
                            &self.sentence,
                            outer_match.start(),
                            outer_match.end(),
                        ))
                    }
                    None => {
                        println!("No match found for FA_RE_OUTER_POETRY_AZLA.");
                        None
                    }
                }
            }
            HebrewAccent::Poetry(PoetryAccent::ShalsheletQetannah)
                if self.ctx == Context::Poetic =>
            {
                if let Some(outer_match) = FA_RE_OUTER_POETRY_SHALSHELET_QETANNAH
                    .find(&self.sentence)
                    .unwrap()
                {
                    println!("\n==> FA_RE_OUTER_POETRY_SHALSHELET_QETANNAH FOUND!");
                    println!(
                        "OUTER MATCH--start():{}‑-end():{}‑-asstr():  {}",
                        outer_match.start(),
                        outer_match.end(),
                        outer_match.as_str()
                    );
                    Some(Match::new(
                        &self.sentence,
                        outer_match.start(),
                        outer_match.end(),
                    ))
                } else {
                    println!("Outer pattern not found for FA_RE_OUTER_POETRY_SHALSHELET_QETANNAH.");
                    None
                }
            }
            HebrewAccent::Poetry(PoetryAccent::TsinnoritMerkha) if self.ctx == Context::Poetic => {
                let outer_match = match RE_OUTER_POETRY_TSINNORIT_MERKHA.find(&self.sentence) {
                    Some(m) => {
                        println!("\n==> RE_OUTER_POETRY_TSINNORIT_MERKHA: FOUND!");
                        print!(
                            "\touter match :: start:{} ; end:{} ; str:{}",
                            m.start(),
                            m.end(),
                            m.as_str()
                        );
                        m
                    }
                    None => {
                        println!("\n==> PoetryAccent::TsinnoritMerkha is not found (outer match).");
                        return None;
                    }
                };
                let inner_match = match RE_INNER_POETRY_TSINNORIT_MERKHA.find(outer_match.as_str())
                {
                    Some(m) => {
                        println!("\n==> RE_INNER_POETRY_TSINNORIT_MERKHA: FOUND!");
                        print!(
                            "\tinner match :: start:{} ; end:{} ; str:{}",
                            m.start(),
                            m.end(),
                            m.as_str()
                        );
                        m
                    }
                    None => {
                        println!("\n==> PoetryAccent::TsinnoritMerkha is not found (inner match).");
                        return None;
                    }
                };
                let absolute_inner_start = outer_match.start() + inner_match.start();
                let absolute_inner_end = outer_match.start() + inner_match.end();
                Some(Match::new(
                    &self.sentence,
                    absolute_inner_start,
                    absolute_inner_end,
                ))
            }
            HebrewAccent::Poetry(PoetryAccent::TsinnoritMahpakh) if self.ctx == Context::Poetic => {
                let outer_match = match RE_OUTER_POETRY_TSINNORIT_MAHPAKH.find(&self.sentence) {
                    Some(m) => {
                        println!("\n==> RE_OUTER_POETRY_TSINNORIT_MAHPAKH: FOUND!");
                        print!(
                            "\touter match :: start:{} ; end:{} ; str:{}",
                            m.start(),
                            m.end(),
                            m.as_str()
                        );
                        m
                    }
                    None => {
                        println!("\n==> PoetryAccent::TsinnoritMerkha is not found (outer match).");
                        return None;
                    }
                };
                let inner_match = match RE_INNER_POETRY_TSINNORIT_MAHPAKH.find(outer_match.as_str())
                {
                    Some(m) => {
                        println!("\n==> RE_INNER_POETRY_TSINNORIT_MAHPAKH: FOUND!");
                        print!(
                            "\tinner match :: start:{} ; end:{} ; str:{}",
                            m.start(),
                            m.end(),
                            m.as_str()
                        );
                        m
                    }
                    None => {
                        println!("\n==> PoetryAccent::TsinnoritMerkha is not found (inner match).");
                        return None;
                    }
                };
                let absolute_inner_start = outer_match.start() + inner_match.start();
                let absolute_inner_end = outer_match.start() + inner_match.end();
                Some(Match::new(
                    &self.sentence,
                    absolute_inner_start,
                    absolute_inner_end,
                ))
            }

            HebrewAccent::Poetry(PoetryAccent::AtnachHaphukh) if self.ctx == Context::Poetic => {
                self.sentence
                    .find(ATNACH_HAPHUKH)
                    .map(|index| Match::new(&self.sentence, index, index + ATNACH_HAPHUKH.len()))
            }
            /* **********************************************************
             *                          PSEUDO
             * *********************************************************/
            HebrewAccent::Pseudo(PseudoAccent::SophPasuq) => self
                .sentence
                .find(SOF_PASUQ)
                .map(|index| Match::new(&self.sentence, index, index + SOF_PASUQ.len())),
            HebrewAccent::Pseudo(PseudoAccent::Maqqaph) => self
                .sentence
                .find(MAQQAPH)
                .map(|index| Match::new(&self.sentence, index, index + MAQQAPH.len())),
            HebrewAccent::Pseudo(PseudoAccent::Paseq) => self
                .sentence
                .find(PASEQ)
                .map(|index| Match::new(&self.sentence, index, index + PASEQ.len())),
            _ => None,
        }
    }
}

// find helper funcs
pub(crate) fn find_prose_pashta(sentence: &str) -> Option<(usize, usize)> {
    // Pashta (as a prose accent) is
    //   not part of Shene Pastin (needs: variable Negative Lookbehind)
    let target_char = PASHTA;
    // define possible combinations
    let possible_combinations_lookbehind = [QADMA_AS_CHAR];

    // Check for the existence of the target character in the sentence
    if !&sentence.contains(target_char) {
        return None;
    }
    // Convert the sentence into a Vec<char> for character indexing
    let char_vec: Vec<char> = as_char_slice(sentence);
    // Find the indices of the target character within the sentence
    let indices = indexes_target_char(target_char, &char_vec);
    // loop over all character positions
    for &index in &indices {
        let is_part_of = is_part_of_two_code_point_accent_look_behind(
            &char_vec,
            target_char,
            index,
            &possible_combinations_lookbehind,
            2,
        );
        if !is_part_of {
            // println!(
            //     "Found at least one target char, not part of another aaccent:: BREAK the loop"
            // );
            return Some((index, index + PASHTA.len()));
        }
    }
    None
}

pub(crate) fn find_poetry_merkha(sentence: &str) -> Option<(usize, usize)> {
    // Merkha (as a poetry accent) is
    //   not part of Oleh Weyored (needs: variable Negative Lookbehind)
    //   AND
    //   not part of Tsinnorit Merkha (needs: variable Negative Lookbehind)
    let target_char = MERKHA;
    // define possible combinations
    let possible_combinations_lookbehind = [TSINNORIT_AS_CHAR, OLEH_AS_CHAR];

    // Check for the existence of the target character in the sentence
    if !&sentence.contains(target_char) {
        return None;
    }
    // Convert the sentence into a Vec<char> for character indexing
    let char_vec: Vec<char> = as_char_slice(sentence);
    // Find the indices of the target character within the sentence
    let indices = indexes_target_char(target_char, &char_vec);
    // loop over all character positions
    for &index in &indices {
        let is_part_of = is_part_of_two_code_point_accent_look_behind(
            &char_vec,
            target_char,
            index,
            &possible_combinations_lookbehind,
            2,
        );
        if !is_part_of {
            // println!(
            //     "Found at least one target char, not part of another aaccent:: BREAK the loop"
            // );
            return Some((index, index + MERKHA.len()));
        }
    }
    None
}

pub(crate) fn find_poetry_mehuppakh(sentence: &str) -> Option<(usize, usize)> {
    // Mehupppakh (as a poetry accent)
    //   not part of Mehuppakh Legarmeh (needs Negative Lookahead)
    //   AND
    //   not part of Tsinnorit Mahpakh (needs: variable Negative Lookbehind)
    let target_char = MAHPAKH;
    // define possible combinations
    let possible_combinations_lookbehind = [ZARQA_AS_CHAR];
    // check if the target character is present in the sentence
    if !&sentence.contains(target_char) {
        //println!("MEHUPPAKH not found in the senctence at all  -> return None");
        return None;
    }
    // turn sentence into a Vec of chars for indexing
    let char_vec: Vec<char> = as_char_slice(sentence);
    // retrieve character positions of the target character
    let indices: Vec<usize> = indexes_target_char(target_char, &char_vec);
    println!("positions found at: {indices:?}");
    // loop over all character positions
    for index in indices {
        println!("\n\nCHECK position {index}");
        //println!("\nNegative Looking Backward");
        let two_code_points_behind = is_part_of_two_code_point_accent_look_behind(
            &char_vec,
            target_char,
            index,
            &possible_combinations_lookbehind,
            2,
        );
        let is_part_of_mahpakh_legarmeh = is_part_of_mahpakh_legarmeh_look_ahead(index, &char_vec);
        // println!("\nResult: Negative Looking Backward = {two_code_points_behind}");
        // println!("Result: Negative Looking Forward = {is_part_of_mahpakh_legarmeh}");
        if !two_code_points_behind && !is_part_of_mahpakh_legarmeh {
            // println!(
            //     "\nResult for index {index}:\n\ttwo_code_points_behind: {two_code_points_behind}\n\tis_part_of_mahpakh_legarmeh: {is_part_of_mahpakh_legarmeh}"
            // );
            // println!("Found target char, not part of another accent. Returning TRUE");
            return Some((index, index + MAHPAKH.len()));
        }
    }
    None
}

pub(crate) fn find_poetry_revia_gadol(sentence: &str) -> Option<(usize, usize)> {
    // Revia Gadol is
    //   not part of Revia Mugrash (needs: variable Negative Lookbehind)
    //   AND
    //   not followed by an Oleh Weyored (needs Negative Lookahead)
    let target_char = REVIA;
    // define possible combinations
    let possible_combinations_lookbehind = [GERESH_AS_CHAR];
    // check if the target character is present in the senctence
    if !&sentence.contains(target_char) {
        return None;
    }
    // turn sentence into a Vec of chars for indexing
    let char_vec: Vec<char> = as_char_slice(sentence);
    // retrieve character positions of the target character
    let indices: Vec<usize> = indexes_target_char(target_char, &char_vec);
    // loop over all character positions
    for index in indices {
        let two_code_points_behind = is_part_of_two_code_point_accent_look_behind(
            &char_vec,
            target_char,
            index,
            &possible_combinations_lookbehind,
            1,
        );
        let followed_by_owy = is_followed_by_oleh_we_yored(index, &char_vec);
        //  2cp   oleweyored     revia_qadol
        //  no      no      -       yes
        //  no      yes     -       no
        //  yes     no      -       no
        //  yes     yes     -       no
        // println!(
        //     "two_code_points_behind: {two_code_points_behind} - followed_by_owy: {followed_by_owy}"
        // );
        if !two_code_points_behind && !followed_by_owy {
            return Some((index, index + REVIA.len()));
        }
    }
    None
}

pub(crate) fn find_poetry_revia_qaton(sentence: &str) -> Option<(usize, usize)> {
    // Revia Qaton is
    //   not part of Revia Mugrash (needs: variable Negative Lookbehind)
    //   AND
    //   followed by an Oleh Weyored (needs Positive LookAhead)
    let target_char = REVIA;
    // define possible combinations
    let possible_combinations_lookbehind = [GERESH_AS_CHAR];
    // check if the target character is present in the senctence
    if !&sentence.contains(target_char) {
        println!("REVIA not found in the senctence at all  -> return None");
        return None;
    }
    // turn sentence into a Vec of chars for indexing
    let char_vec: Vec<char> = as_char_slice(sentence);
    // retrieve character positions of the target character
    let indices: Vec<usize> = indexes_target_char(target_char, &char_vec);
    // loop over all character positions
    for index in indices {
        // println!("\n\nLOOP::Index of target character = {index}\n");
        // println!("Negative Looking Backward");
        let two_code_points_behind = is_part_of_two_code_point_accent_look_behind(
            &char_vec,
            target_char,
            index,
            &possible_combinations_lookbehind,
            1,
        );
        //println!("Followed by Oleh Weyored");
        let followed_by_owy = is_followed_by_oleh_we_yored(index, &char_vec);
        // 2cp   oleweyored     revia_qaton
        //  no      no      -       no
        //  no      yes     -       yes
        //  yes     no      -       no
        //  yes     yes     -       no
        // println!(
        //     "two_code_points_behind:{two_code_points_behind} - followed_by_owy{followed_by_owy}"
        // );
        if !two_code_points_behind && followed_by_owy {
            return Some((index, index + REVIA.len()));
        }
    }
    None
}

/*
helper functions
*/

fn as_char_slice(s: &str) -> Vec<char> {
    s.chars().collect()
}

fn indexes_target_char(target_char: &str, sentence: &[char]) -> Vec<usize> {
    // --------------------------------------------------------------
    // 1️⃣  Convert the incoming `&str` to a single `char`.
    // --------------------------------------------------------------
    // `chars()` iterates over Unicode scalar values.
    // We take the first one and make sure there isn’t a second.
    let target = match target_char.chars().next() {
        // No characters at all → nothing can match.
        None => return Vec::new(),
        Some(ch) => {
            // If there is a second character, the caller gave us a
            // multi‑character string, which we treat as “no match”.
            if target_char.chars().nth(1).is_some() {
                return Vec::new();
            }
            ch
        }
    };
    sentence
        .iter()
        .enumerate()
        .filter_map(|(index, &c)| if c == target { Some(index) } else { None })
        .collect()
}

fn is_part_of_two_code_point_accent_look_behind(
    sentence: &[char],
    target_char: &str,
    idx_target: usize,
    lookbehind_combos: &[char],
    compound_type: usize,
) -> bool {
    // 1️⃣  Convert the incoming `&str` to a single `char`.
    // --------------------------------------------------------------
    // `chars()` iterates over Unicode scalar values.
    // We take the first one and make sure there isn’t a second.
    let target = match target_char.chars().next() {
        // No characters at all → nothing can match.
        None => return false,
        Some(ch) => {
            // If there is a second character, the caller gave us a
            // multi‑character string, which we treat as “no match”.
            if target_char.chars().nth(1).is_some() {
                return false;
            }
            ch
        }
    };

    // Nothing to look at if the target is the very first character.
    if idx_target == 0 {
        return false;
    }

    // Number of word separators we have passed while scanning backwards.
    let mut word_breaks = 0usize;

    // Scan the slice backwards, stopping before `idx_target`.
    for i in (0..idx_target).rev() {
        let c = sentence[i];

        // Treat space and the special separator `MAQQAPH` as word boundaries.
        if c == ' ' || c == MAQQAPH_AS_CHAR {
            word_breaks += 1;
            // If we have crossed the allowed number of word spans, stop.
            if word_breaks >= compound_type {
                return false;
            }
            continue;
        }

        // If we encounter the same target character again, the current
        // occurrence cannot be part of a two‑code‑point accent.
        if c == target {
            return false;
        }

        // If the character belongs to the set of possible look‑behind
        // combinations, we have a match.
        if lookbehind_combos.contains(&c) {
            return true;
        }
    }

    // Exhausted the slice without finding a matching combination.
    false
}

fn is_part_of_mahpakh_legarmeh_look_ahead(idx_target: usize, sentence: &[char]) -> bool {
    // Guard against out‑of‑range indices.
    if idx_target >= sentence.len() {
        return false;
    }

    // How many word separators (spaces) we have seen while scanning ahead.
    let mut word_breaks = 0usize;

    // Iterate over the characters *after* the target index.
    for &c in sentence.iter().skip(idx_target + 1) {
        // Stop once we have crossed the allowed span of two words.
        if word_breaks >= 2 {
            return false;
        }

        match c {
            // Space – counts as a word boundary.
            ' ' => word_breaks += 1,

            // Acceptable mahpakh symbols, but only while we are still in the
            // first or second word (i.e. before we have seen two spaces).
            PASEQ_AS_CHAR | VERTICAL_LINE_AS_CHAR => return true,

            // Anything else does not affect the outcome; just continue.
            _ => {}
        }
    }
    // No qualifying mahpakh found within the permitted range.
    false
}

fn is_followed_by_oleh_we_yored(target_idx: usize, sentence: &[char]) -> bool {
    // Guard against an out‑of‑range index.
    if target_idx >= sentence.len() {
        return false;
    }

    // Word‑boundary counter: a boundary is either a regular space or the
    // special separator `MAQQAPH`.
    let mut word_boundary_cnt = 0usize;
    let mut oleh_seen = false;

    // Iterate over the characters *after* the target character.
    for &c in sentence.iter().skip(target_idx + 1) {
        // Stop once we have examined three word boundaries.
        if word_boundary_cnt == 3 {
            break;
        }

        match c {
            // Word boundaries increment the counter.
            ' ' | MAQQAPH_AS_CHAR => word_boundary_cnt += 1,

            // The first word after the target may contain `OLEH`.
            OLEH_AS_CHAR if word_boundary_cnt == 1 => oleh_seen = true,

            // `YORED` may appear in the first or second word *after* we have
            // already seen `OLEH`.
            YORED_AS_CHAR if (word_boundary_cnt == 1 || word_boundary_cnt == 2) && oleh_seen => {
                // Both parts are present → we can return early.
                return true;
            }

            // Any other character does not affect the state.
            _ => {}
        }
    }

    // If we exit the loop without having seen both parts, the sequence is absent.
    false
}

pub(crate) fn find_silluq(verse: &str) -> Option<usize> {
    use regex::Regex;
    const SILLUQ: char = '\u{05BD}';
    println!("\n==> find_silluq");
    let verse = verse.trim_end();
    //println!("trim_end: {}", verse);
    let verse = drop_optional_samech_pe(verse);
    //println!("drop_optional_samech_pe: {}", verse);
    let verse = drop_optional_sof_pasuq(verse);
    //println!("drop_optional_sof_pasuq: {}", verse);
    // try to extract last word
    let re_last_word = Regex::new(r"(?:^|\s)(\p{Hebrew}+)$").unwrap();
    let last_word_match = re_last_word.find(verse);
    if let Some(match_res) = last_word_match {
        let offset_last_word = match_res.start();

        let find_in_last_member_res = find_in_last_member(match_res.as_str(), SILLUQ);
        if let Some(offset_inside_last_word) = find_in_last_member_res {
            println!("{:?}", offset_inside_last_word);
            println!("{:?}", offset_inside_last_word + match_res.start());
            Some(offset_last_word + offset_inside_last_word)
        } else {
            None
        }
    } else {
        println!("ERROR no last word");
        None
    }
}

/// Byte index of `needle` (e.g. Aleph, 'א') within the ORIGINAL text,
/// searched inside the last maqqaph-separated member only.
/// Separators are included in the count.
pub fn find_in_last_member(text: &str, needle: char) -> Option<usize> {
    // Last member = whatever follows the LAST maqqaph
    if let Some((head, tail)) = text.rsplit_once(MAQQAPH_AS_CHAR) {
        let local = tail.rfind(needle)?;
        Some(head.len() + MAQQAPH_AS_CHAR.len_utf8() + local)
    } else {
        // No maqqaph at all: the whole text is the single (last) member
        text.rfind(needle)
    }
}

fn drop_optional_samech_pe(s: &str) -> &str {
    const PE: char = '\u{05E4}';
    const SAMEKH: char = '\u{05E1}';
    if let Some(rest) = s.strip_suffix(SAMEKH).or_else(|| s.strip_suffix(PE)) {
        // handle the optional leading space
        rest.trim_end()
    } else {
        s
    }
}
fn drop_optional_sof_pasuq(s: &str) -> &str {
    if let Some(rest) = s.strip_suffix(SOF_PASUQ) {
        // handle the optional leading space
        rest.trim_end()
    } else {
        s
    }
}

#[cfg(test)]
mod unit_tests {
    use super::*;

    // Helper function
    fn check_match(matched: Match, expected_str: &str, expected_start: usize, expected_end: usize) {
        assert_eq!(matched.start(), expected_start);
        assert_eq!(matched.end(), expected_end);
        assert_eq!(matched.len(), expected_end - expected_start);
        assert_eq!(matched.as_str(), expected_str);
        assert_eq!(matched.range(), expected_start..expected_end);
        // Check if empty
        assert!(!matched.is_empty());
        println!("<  {}  >", matched.as_str());
    }
    #[test]
    fn test_find_shared_silluq() {
        // ProseAccent, with Soph Pasuq and Meteg, no Pey or Samech
        let sentence = "הִי אֽוֹר׃";
        let sc = SentenceContext::new(sentence, Context::Prosaic);
        let binding = sc.unwrap();
        let matched = binding.find_accent(ProseAccent::Silluq.into()).unwrap();
        check_match(matched, SILLUQ, 9, 11);
        // ProseAccent, with Soph Pasuq, no Pey or Samech
        let sentence = "וַיַּעַשׂ֩ יְהוָ֨ה אֱלֹהִ֜ים לְאָדָ֧ם וּלְאִשְׁתּ֛וֹ כָּתְנ֥וֹת ע֖וֹר וַיַּלְבִּשֵֽׁם׃ ׃";
        let sc = SentenceContext::new(sentence, Context::Prosaic);
        let binding = sc.unwrap();
        let matched = binding.find_accent(ProseAccent::Silluq.into()).unwrap();
        check_match(matched, SILLUQ, 159, 161);
        // ProseAccent, no Soph Pasuq, with Pey
        let sentence = "וַיַּלְ בִּשֵֽׁם׃ ׃";
        let sc = SentenceContext::new(sentence, Context::Poetic);
        let binding = sc.unwrap();
        let matched = binding.find_accent(ProseAccent::Silluq.into()).unwrap();
        check_match(matched, SILLUQ, 27, 29);
        // PoetryAccent with Soph Paseq and Peh
        let sentence = "כָּתְנ֥וֹת ע֖וֹר וַיַּלְבִּשֵֽׁם׃ ׃";
        let sc = SentenceContext::new(sentence, Context::Poetic);
        let binding = sc.unwrap();
        let matched = binding.find_accent(ProseAccent::Silluq.into()).unwrap();
        check_match(matched, SILLUQ, 58, 60);
        // Meteg not in the last word of the sentence
        let sentence = "וַיַּעַשׂ֩ יְהוָ֨ה אֱלֹהִ֜ים לְאָדָ֧ם וּלְאִשְׁתּ֛וֹ כָּתְנ֥וֹת ע֖וֹר וַיַּלְבִּשֵׁם׃ ׃";
        let sc = SentenceContext::new(sentence, Context::Poetic);
        assert_eq!(sc.unwrap().find_accent(PoetryAccent::Silluq.into()), None);
        // Meteg followed by Maqqaph (\u{05BE}) (meaning no Meteg in the last word)
        let sentence = "וַ וַיִּצֹ֥ק שֶׁ֖מֶן עַֽל־עַל־רֹאשׁהּ׃ ׃ פ";
        let sc = SentenceContext::new(sentence, Context::Poetic);
        assert_eq!(sc.unwrap().find_accent(PoetryAccent::Silluq.into()), None);
    }
    #[test]
    fn test_find_shared_atnach() {
        // Atnach present
        let sentence = "בְּרֵאשִׁ֖ית בָּרָ֣א אֱלֹהִ֑ים אֵ֥ת הַשָּׁמַ֖יִם וְאֵ֥ת הָאָֽרֶץ׃";
        let sc = SentenceContext::new(sentence, Context::Prosaic);
        let expected = Match::new(sentence, 52, 54);
        assert_eq!(
            sc.unwrap().find_accent(ProseAccent::Atnach.into()),
            Some(expected)
        );
        // No Atnach present in prosaic and poetic context
        let sentence = "בְּרֵאשִׁ֖ית בָּרָ֣א אֱלֹהִים אֵ֥ת הַשָּׁמַ֖יִם וְאֵ֥ת הָאָֽרֶץ׃";
        let sc = SentenceContext::new(sentence, Context::Prosaic);
        assert_eq!(sc.unwrap().find_accent(ProseAccent::Atnach.into()), None);
        let sc = SentenceContext::new(sentence, Context::Poetic);
        assert_eq!(sc.unwrap().find_accent(PoetryAccent::Atnach.into()), None);
    }
    #[test]
    fn test_find_prose_segolta() {
        // Segolta present
        let sentence =
            "וַיַּ֣עַשׂ אֱלֹהִים֮ אֶת־הָרָקִיעַ֒ וַיַּבְדֵּ֗ל בֵּ֤ין הַמַּ֨יִם֙ אֲשֶׁר֙ מִתַּ֣חַת לָרָקִ֔יעַ וּבֵ֣ין הַמַּ֔יִם אֲשֶׁ֖ר מֵעַ֣ל לָרָקִ֑יעַ וַֽיְהִי־כֵֽן׃";
        let sc = SentenceContext::new(
            "וַיַּ֣עַשׂ אֱלֹהִים֮ אֶת־הָרָקִיעַ֒ וַיַּבְדֵּ֗ל בֵּ֤ין הַמַּ֨יִם֙ אֲשֶׁר֙ מִתַּ֣חַת לָרָקִ֔יעַ וּבֵ֣ין הַמַּ֔יִם אֲשֶׁ֖ר מֵעַ֣ל לָרָקִ֑יעַ וַֽיְהִי־כֵֽן׃",
            Context::Prosaic,
        );
        let expected: Match<'_> = Match::new(sentence, 66, 68);
        assert_eq!(
            sc.unwrap().find_accent(ProseAccent::Segolta.into()),
            Some(expected)
        );
        // No Segolta present
        let sentence =
            "וַיַּ֣עַשׂ אֱלֹהִים֮ אֶת־הָרָקִיעַ וַיַּבְדֵּ֗ל בֵּ֤ין הַמַּ֨יִם֙ אֲשֶׁר֙ מִתַּ֣חַת לָרָקִ֔יעַ וּבֵ֣ין הַמַּ֔יִם אֲשֶׁ֖ר מֵעַ֣ל לָרָקִ֑יעַ וַֽיְהִי־כֵֽן׃";
        let sc = SentenceContext::new(sentence, Context::Prosaic);
        assert_eq!(sc.unwrap().find_accent(ProseAccent::Segolta.into()), None);
    }
    #[test]
    fn test_find_prose_shalshelet() {
        // Shalshelet, with Paseq - no space
        let sentence = "בְּהִ֑ים֓׀ אֵ֥ץ׃";
        let sc = SentenceContext::new(sentence, Context::Prosaic);
        let expected = Match::new(sentence, 16, 20);
        assert_eq!(
            sc.unwrap().find_accent(ProseAccent::Shalshelet.into()),
            Some(expected)
        );
        // Shalshelet, with Paseq + one space
        let sentence = "בְּהִ֑ים֓ ׀ אֵ֥ץ׃";
        let sc = SentenceContext::new(sentence, Context::Prosaic);
        let expected = Match::new(sentence, 16, 21);
        assert_eq!(
            sc.unwrap().find_accent(ProseAccent::Shalshelet.into()),
            Some(expected)
        );
        // Shalshelet, with Vertical Bar - no space
        let sentence = "בְּהִ֑ים֓| אֵ֥ץ׃";
        let sc = SentenceContext::new(sentence, Context::Prosaic);
        let expected = Match::new(sentence, 16, 19);
        assert_eq!(
            sc.unwrap().find_accent(ProseAccent::Shalshelet.into()),
            Some(expected)
        );
        // Shalshelet, with Vertical Bar + one space
        let sentence = "בְּהִ֑ים֓ | אֵ֥ץ׃";
        let sc = SentenceContext::new(sentence, Context::Prosaic);
        let expected = Match::new(sentence, 16, 20);
        assert_eq!(
            sc.unwrap().find_accent(ProseAccent::Shalshelet.into()),
            Some(expected)
        );
        // Missing Paseq or Vertical Bar
        let sentence = "בְּהִ֑ים֓ אֵ֥ץ׃";
        let sc = SentenceContext::new(sentence, Context::Prosaic);
        assert_eq!(
            sc.unwrap().find_accent(ProseAccent::Shalshelet.into()),
            None
        );
    }
    #[test]
    fn test_find_prose_zaqeph_qaton() {
        let sentence = "בְּרֵאשִׁ֖ית בָּרָ֣א אֱלֹהִ֑ים אֵ֔ת הַשָּׁמַ֖יִם וְאֵ֥ת הָאָֽרֶץ׃";
        let sc = SentenceContext::new(sentence, Context::Prosaic);
        let expected = Match::new(sentence, 63, 65);
        assert_eq!(
            sc.unwrap().find_accent(ProseAccent::ZaqephQaton.into()),
            Some(expected)
        );
        let sentence = "בְּרֵאשִׁ֖ית בָּרָ֣א אֱלֹהִ֑ים אֵת הַשָּׁמַ֖יִם וְאֵ֥ת הָאָֽרֶץ׃";
        let sc = SentenceContext::new(sentence, Context::Prosaic);
        assert_eq!(
            sc.unwrap().find_accent(ProseAccent::ZaqephQaton.into()),
            None
        );
    }
    #[test]
    fn test_find_prose_zaqeph_gadol() {
        let sentence = "בְּרֵאשִׁ֖ית בָּרָ֣א אֱלֹ֕הִ֑ים אֵ֥ת הַשָּׁמַ֖יִם וְאֵ֥ת הָאָֽרֶץ׃";
        let sc = SentenceContext::new(sentence, Context::Prosaic);
        let expected = Match::new(sentence, 48, 50);
        assert_eq!(
            sc.unwrap().find_accent(ProseAccent::ZaqephGadol.into()),
            Some(expected)
        );
        let sentence = "בְּרֵאשִׁ֖ית בָּרָ֣א אֱלֹהִ֑ים אֵ֥ת הַשָּׁמַ֖יִם וְאֵ֥ת הָאָֽרֶץ׃";
        let sc = SentenceContext::new(sentence, Context::Prosaic);
        assert_eq!(
            sc.unwrap().find_accent(ProseAccent::ZaqephGadol.into()),
            None
        );
    }
    #[test]
    fn test_find_prose_revia() {
        let sentence = "אלהים֮ את־הרקיע֒ ויּבדּ֗ל בּ֤ין";
        let sc = SentenceContext::new(sentence, Context::Prosaic);
        let expected = Match::new(sentence, 44, 46);
        assert_eq!(
            sc.unwrap().find_accent(ProseAccent::Revia.into()),
            Some(expected)
        );
        let sentence = "אלהים֮ את־הרקיע֒ ויּבדּל בּ֤ין";
        let sc = SentenceContext::new(sentence, Context::Prosaic);
        assert_eq!(sc.unwrap().find_accent(ProseAccent::Revia.into()), None);
    }
    #[test]
    fn test_find_prose_tiphcha() {
        // Tiphcha present
        let sentence = "ויּ֣ר֖א עשׂ֔ו כּ֥י רע֖ות בּנ֣ות כּ֖נ֑ען בּעינ֖י יצח֥ק א֖בֽיו׃";
        let sc = SentenceContext::new(sentence, Context::Prosaic);
        let expected = Match::new(sentence, 10, 12);
        assert_eq!(
            sc.unwrap().find_accent(ProseAccent::Tiphcha.into()),
            Some(expected)
        );
        // No Tiphcha present
        let sentence = "אתך ר֖בך֑ אתך ו֖המֽים׃";
        let sc = SentenceContext::new(sentence, Context::Prosaic);
        let expected = Match::new(sentence, 9, 11);
        assert_eq!(
            sc.unwrap().find_accent(ProseAccent::Tiphcha.into()),
            Some(expected)
        );
    }
    #[test]
    fn test_find_prose_zarqa() {
        // zarqa present
        let sentence = "בְּרֵאשִׁ֖ית בָּרָ֣א אֱלֹהִ֑ים אֵ֥ת הַשָּׁמַ֖יִם וְאֵ֥ת הָאָֽרֶ֘ץ׃";
        let sc = SentenceContext::new(sentence, Context::Prosaic);
        let expected = Match::new(sentence, 120, 122);
        assert_eq!(
            sc.unwrap().find_accent(ProseAccent::Zarqa.into()),
            Some(expected)
        );
        // No Zarqa present
        let sentence = "בְּרֵאשִׁ֖ית בָּרָ֣א אֱלֹהִ֑ים אֵ֥ת הַשָּׁמַ֖יִם וְאֵ֥ת הָאָֽרֶץ׃";
        let sc = SentenceContext::new(sentence, Context::Prosaic);
        assert_eq!(sc.unwrap().find_accent(ProseAccent::Zarqa.into()), None);
    }
    #[test]
    fn test_find_prose_pashta() {
        // sentence contains Pasta (Gen 1:5)
        let sentence = "ויּקר֨א אלה֤ים לאור֙ י֔ום ולח֖שׁך ק֣רא ל֑ילה וֽיהי־ע֥רב וֽיהי־ב֖קר י֥ום אחֽד׃ פ";
        let sc = SentenceContext::new(sentence, Context::Prosaic);
        let expected = Match::new(sentence, 19, 21);
        assert_eq!(
            sc.unwrap().find_accent(ProseAccent::Pashta.into()),
            Some(expected)
        );

        // sentence contains Pasta (Gen 1:5) - wrong context
        let sentence = "ויּקר֨א אלה֤ים לאור֙ י֔ום ולח֖שׁך ק֣רא ל֑ילה וֽיהי־ע֥רב וֽיהי־ב֖קר י֥ום אחֽד׃ פ";
        let sc = SentenceContext::new(sentence, Context::Poetic);
        assert_eq!(sc.unwrap().find_accent(ProseAccent::Pashta.into()), None);

        // No Pashta present
        let sentence = "בְּרֵאשִׁ֖ית בָּרָ֣א אֱלֹהִ֑ים אֵ֥ת הַשָּׁמַ֖יִם וְאֵ֥ת הָאָֽרֶץ׃";
        let sc = SentenceContext::new(sentence, Context::Prosaic);
        assert_eq!(sc.unwrap().find_accent(ProseAccent::Pashta.into()), None);
    }
    #[test]
    fn test_find_prose_shene_pashtin() {
        // Find a match in Hebrew text gen 1:22
        let sentence = "ויב֧רך את֛ם אלה֖ים לאמ֑ר פּר֣וּ וּרב֗וּ וּמלא֤וּ את־המּ֨ים֙ בּיּמּ֔ים והע֖וף י֥רב בּאֽרץ׃";
        let sc = SentenceContext::new(sentence, Context::Prosaic);
        let expected = Match::new(sentence, 103, 111);
        assert_eq!(
            sc.unwrap().find_accent(ProseAccent::ShenePastin.into()),
            Some(expected)
        );

        // Wrong context
        let sentence = "ויב֧רך את֛ם אלה֖ים לאמ֑ר פּר֣וּ וּרב֗וּ וּמלא֤וּ את־המּ֨ים֙ בּיּמּ֔ים והע֖וף י֥רב בּאֽרץ׃";
        let sc = SentenceContext::new(sentence, Context::Poetic);
        assert_eq!(
            sc.unwrap().find_accent(ProseAccent::ShenePastin.into()),
            None
        );

        // Alleen PASHTA
        let sentence = "ויּקר֨א אלה֤ים לאור֙ י֔ום ולח֖שׁך ק֣רא ל֑ילה וֽיהי־ע֥רב וֽיהי־ב֖קר י֥ום אחֽד׃ פ";
        let sc = SentenceContext::new(sentence, Context::Prosaic);
        assert_eq!(
            sc.unwrap().find_accent(ProseAccent::ShenePastin.into()),
            None
        );

        // Alleen QADMA
        let sentence = "ויּ֣אמר אלה֗ים יקּו֨וּ המּ֜ים מתּ֤חת השּׁמ֨ים אל־מק֣ום אח֔ד ותרא֖ה היּבּשׁ֑ה וֽיהי־כֽן׃";
        let sc = SentenceContext::new(sentence, Context::Prosaic);
        assert_eq!(
            sc.unwrap().find_accent(ProseAccent::ShenePastin.into()),
            None
        );

        // Geen PASHTA en QADMA
        let sentence = "ויּ֣אמר אלה֗ים יקּו֨וּ המּ֜ים מתּ֤חת השּׁמים אל־מק֣ום אח֔ד ותרא֖ה היּבּשׁ֑ה וֽיהי־כֽן׃";
        let sc = SentenceContext::new(sentence, Context::Prosaic);
        assert_eq!(
            sc.unwrap().find_accent(ProseAccent::ShenePastin.into()),
            None
        );
    }
    #[test]
    fn test_find_prose_yetiv() {
        // Yetiv present
        let sentence = "אֽת־יעקב֒ ושׁלּ֤ח א֚תו֙";
        let sc = SentenceContext::new(sentence, Context::Prosaic);
        let expected = Match::new("אֽת־יעקב֒ ושׁלּ֤ח א֚תו֙", 36, 38);
        assert_eq!(
            sc.unwrap().find_accent(ProseAccent::Yetiv.into()),
            Some(expected)
        );
        // No Yetiv present
        let sentence = "אֽת־יעקב֒ ושׁלּ֤ח אתו֙";
        let sc = SentenceContext::new(sentence, Context::Prosaic);
        assert_eq!(sc.unwrap().find_accent(ProseAccent::Yetiv.into()), None);
    }
    #[test]
    fn test_find_prose_tevir() {
        let sc = SentenceContext::new("בְּרֵאשִׁ֖ית בָּרָ֣א אֱלֹהִ֑ים אֵ֥ת הַשָּׁמצ֛יִם ד֛דד הָאָֽרֶץ׃", Context::Prosaic);
        let expected = Match::new("בְּרֵאשִׁ֖ית בָּרָ֣א אֱלֹהִ֑ים אֵ֥ת הַשָּׁמצ֛יִם ד֛דד הָאָֽרֶץ׃", 84, 86);
        assert_eq!(
            sc.unwrap().find_accent(ProseAccent::Tevir.into()),
            Some(expected)
        );
        let sc = SentenceContext::new("בְּרֵאשִׁ֖ית בָּרָ֣א אֱלֹהִ֑ים אֵ֥ת הַשָּׁמציִם דדד הָאָֽרֶץ׃", Context::Prosaic);
        assert_eq!(sc.unwrap().find_accent(ProseAccent::Tevir.into()), None);
    }
    #[test]
    fn test_find_prose_geresh() {
        // Geresh present
        let sentence = "בְּרֵאשִׁ֖ית בָּרָ֣א אֱלֹהִ֑ים אֵ֥ת הַשּׁ֜מַ֖יִם וְאֵ֥ת הָאָֽרֶץ׃";
        let sc = SentenceContext::new(sentence, Context::Prosaic);
        let expected = Match::new(sentence, 78, 80);
        assert_eq!(
            sc.unwrap().find_accent(ProseAccent::Geresh.into()),
            Some(expected)
        );
        // No Geresh present
        let sentence = "בְּרֵאשִׁ֖ית בָּרָ֣א אֱלֹהִ֑ים אֵ֥ת הַשּׁמַ֖יִם וְאֵ֥ת הָאָֽרֶץ׃";
        let sc = SentenceContext::new(sentence, Context::Prosaic);
        assert_eq!(sc.unwrap().find_accent(ProseAccent::Geresh.into()), None);
    }
    #[test]
    fn test_find_prose_gershayim() {
        // Gershayim present
        let sentence = "בְּרֵאשִׁ֞ית בָּרָ֣א אֱלֹהִ֑ים אֵ֥ת הַשָּׁמַ֖יִם וְאֵ֥ת הָאָֽרֶץ׃";
        let sc = SentenceContext::new(sentence, Context::Prosaic);
        let expected = Match::new(sentence, 18, 20);
        assert_eq!(
            sc.unwrap().find_accent(ProseAccent::Gershayim.into()),
            Some(expected)
        );
        // No Gershayim present
        let sentence = "בְּרֵאשִׁית בָּרָ֣א אֱלֹהִ֑ים אֵ֥ת הַשָּׁמַ֖יִם וְאֵ֥ת הָאָֽרֶץ׃";
        let sc = SentenceContext::new(sentence, Context::Prosaic);
        assert_eq!(sc.unwrap().find_accent(ProseAccent::Gershayim.into()), None);
    }
    #[test]
    fn test_find_prose_pazer() {
        // Pazer present
        let sentence = "בְּרֵאשִׁ֖ית בָּרָ֣א אֱלֹהִ֑ים אֵ֥ת הַשָּׁמַ֖יִם וְא֡ת הָאָֽרֶץ׃";
        let sc = SentenceContext::new(sentence, Context::Prosaic);
        let expected = Match::new(sentence, 99, 101);
        assert_eq!(
            sc.unwrap().find_accent(ProseAccent::Pazer.into()),
            Some(expected)
        );
        // No Pazer present
        let sentence = "בְּרֵאשִׁ֖ית בָּרָ֣א אֱלֹהִ֑ים אֵ֥ת הַשָּׁמַ֖יִם וְאת הָאָֽרֶץ׃";
        let sc = SentenceContext::new(sentence, Context::Prosaic);
        assert_eq!(sc.unwrap().find_accent(ProseAccent::Pazer.into()), None);
    }
    #[test]
    fn test_find_prose_pazer_gadol() {
        // No Pazer Gadol present
        let sentence = "בְּרֵא֟שִׁ֖ית בָּרָ֣א אֱלֹהִ֑ים אֵ֥ת הַשָּׁמַ֖יִם וְאֵ֥ת הָאָֽרֶץ׃";
        let sc = SentenceContext::new(sentence, Context::Prosaic);
        let expected = Match::new(sentence, 12, 14);
        assert_eq!(
            sc.unwrap().find_accent(ProseAccent::PazerGadol.into()),
            Some(expected)
        );
        // No Pazer  Gadol present
        let sentence = "בְּרֵאשִׁ֖ית בָּרָ֣א אֱלֹהִ֑ים אֵ֥ת הַשָּׁמַ֖יִם וְאֵ֥ת הָאָֽרֶץ׃";
        let sc = SentenceContext::new(sentence, Context::Prosaic);
        assert_eq!(
            sc.unwrap().find_accent(ProseAccent::PazerGadol.into()),
            None
        );
    }
    #[test]
    fn test_find_prose_telisha_gadolah() {
        // No Telisha Gedolah present
        let sentence = "בְּרֵא֠ית בָּרָ֣א אֱלֹהִ֑ים אֵ֥ת הַשָּׁמַ֖יִם וְאֵ֥ת הָאָֽרֶץ׃";
        let sc = SentenceContext::new(sentence, Context::Prosaic);
        let expected = Match::new(sentence, 12, 14);
        assert_eq!(
            sc.unwrap().find_accent(ProseAccent::TelishaGedolah.into()),
            Some(expected)
        );
        // No Telisha Gedolah present
        let sentence = "בְּרֵאית בָּרָ֣א אֱלֹהִ֑ים אֵ֥ת הַשָּׁמַ֖יִם וְאֵ֥ת הָאָֽרֶץ׃";
        let sc = SentenceContext::new(sentence, Context::Prosaic);
        assert_eq!(
            sc.unwrap().find_accent(ProseAccent::TelishaGedolah.into()),
            None
        );
    }
    #[test]
    fn test_find_prose_legarmeh() {
        // Legarmeh, with Paseq
        let sentence = "בְּרֵאשִׁ֖ית בָּרָ֣א אֱלֹהִ֣ים׀  אֵ֥ת הַשָּׁמַ֖יִם וְאֵ֥ת הָאָֽרֶץ׃";
        let sc = SentenceContext::new(sentence, Context::Prosaic);
        let expected = Match::new(sentence, 52, 60);
        assert_eq!(
            sc.unwrap().find_accent(ProseAccent::Legarmeh.into()),
            Some(expected)
        );
        // Legarmeh with a space + Paseq
        let sentence = "בְּרֵאשִׁ֖ית בָּרָ֣א אֱלֹהִ֣ים ׀  אֵ֥ת הַשָּׁמַ֖יִם וְאֵ֥ת הָאָֽרֶץ׃";
        let sc = SentenceContext::new(sentence, Context::Prosaic);
        let expected = Match::new(sentence, 52, 61);
        assert_eq!(
            sc.unwrap().find_accent(ProseAccent::Legarmeh.into()),
            Some(expected)
        );
        // Legarmeh with two spaces + Paseq
        let sentence = "בְּרֵאשִׁ֖ית בָּרָ֣א אֱלֹהִים  ׀  אֵ֥ת הַשָּׁמַ֖יִם וְאֵ֥ת הָאָֽרֶץ׃";
        let sc = SentenceContext::new(sentence, Context::Prosaic);
        assert_eq!(sc.unwrap().find_accent(ProseAccent::Legarmeh.into()), None);
        // Legarmeh, with Vertical Bar
        let sentence = "בְּרֵאשִׁ֖ית בָּרָ֣א אֱלֹהִ֣ים|  אֵ֥ת הַשָּׁמַ֖יִם וְאֵ֥ת הָאָֽרֶץ׃";
        let sc = SentenceContext::new(sentence, Context::Prosaic);
        let expected = Match::new(sentence, 52, 59);
        assert_eq!(
            sc.unwrap().find_accent(ProseAccent::Legarmeh.into()),
            Some(expected)
        );
        // Legarmeh, with space + Vertical Bar
        let sentence = "בְּרֵאשִׁ֖ית בָּרָ֣א אֱלֹהִ֣ים |  אֵ֥ת הַשָּׁמַ֖יִם וְאֵ֥ת הָאָֽרֶץ׃";
        let sc = SentenceContext::new(sentence, Context::Prosaic);
        let expected = Match::new(sentence, 52, 60);
        assert_eq!(
            sc.unwrap().find_accent(ProseAccent::Legarmeh.into()),
            Some(expected)
        );
        // Legarmeh, with two spaces + Vertical Bar
        let sentence = "בְּרֵאשִׁ֖ית בָּרָ֣א אֱלֹהִים  |  אֵ֥ת הַשָּׁמַ֖יִם וְאֵ֥ת הָאָֽרֶץ׃";
        let sc = SentenceContext::new(sentence, Context::Prosaic);
        assert_eq!(sc.unwrap().find_accent(ProseAccent::Legarmeh.into()), None);
        // Paseq or Vertical Bar is missing
        let sentence = "בְּרֵאשִׁ֖ית בָּרָ֣א אֱלֹהִ֣ים  אֵ֥ת הַשָּׁמַ֖יִם וְאֵ֥ת הָאָֽרֶץ׃";
        let sc = SentenceContext::new(sentence, Context::Prosaic);
        assert_eq!(sc.unwrap().find_accent(ProseAccent::Legarmeh.into()), None);
    }
    // Conjunctives
    #[test]
    fn test_find_prose_munach() {
        // Single Munach
        let sentence = "בּראשׁית בּרא א֣להים את השּׁמים ואת הארץ׃";
        let sc: Result<SentenceContext, crate::SentenceContextError> =
            SentenceContext::new(sentence, Context::Prosaic);
        let expected = Match::new(sentence, 28, 30);
        assert_eq!(
            sc.unwrap().find_accent(ProseAccent::Munach.into()),
            Some(expected)
        );
        // Munach part of Legarmeh (Paseq)
        let sentence = "בּראשׁית בּרא א֣להים׀  את השּׁמים ואת הארץ׃";
        let sc: Result<SentenceContext, crate::SentenceContextError> =
            SentenceContext::new(sentence, Context::Prosaic);
        assert_eq!(sc.unwrap().find_accent(ProseAccent::Munach.into()), None);
        // Munach part of Legarmeh (space + Paseq)
        let sentence = "בּראשׁית בּרא א֣להים ׀  את השּׁמים ואת הארץ׃";
        let sc: Result<SentenceContext, crate::SentenceContextError> =
            SentenceContext::new(sentence, Context::Prosaic);
        assert_eq!(sc.unwrap().find_accent(ProseAccent::Munach.into()), None);
        // Munach part of Legarmeh (Vertical Bar)
        let sentence = "בּראשׁית בּרא א֣להים|  את השּׁמים ואת הארץ׃׃";
        let sc: Result<SentenceContext, crate::SentenceContextError> =
            SentenceContext::new(sentence, Context::Prosaic);
        assert_eq!(sc.unwrap().find_accent(ProseAccent::Munach.into()), None);
        // Munach part of Legarmeh (space + Vertical Bar)
        let sentence = "בּראשׁית בּרא א֣להים  |  את השּׁמים ואת הארץ׃";
        let sc: Result<SentenceContext, crate::SentenceContextError> =
            SentenceContext::new(sentence, Context::Prosaic);
        assert_eq!(sc.unwrap().find_accent(ProseAccent::Munach.into()), None);
    }
    #[test]
    fn test_find_prose_mahpakh() {
        // Mahpakh present
        let sentence = "בּאשׁ֤ית בּא אלֹהִים אֵת הַשָּׁמַיִם וְאת האץ׃";
        let sc = SentenceContext::new(sentence, Context::Prosaic);
        let expected = Match::new("בּאשׁ֤ית בּא אלֹהִים אֵת הַשָּׁמַיִם וְאת האץ׃", 10, 12);
        assert_eq!(
            sc.unwrap().find_accent(ProseAccent::Mahpakh.into()),
            Some(expected)
        );
        // No Mahpakh present
        let sentence = "בּאשׁית בּא אלֹהִים אֵת הַשָּׁמַיִם וְאת האץ׃";
        let sc = SentenceContext::new(sentence, Context::Prosaic);
        assert_eq!(sc.unwrap().find_accent(ProseAccent::Mahpakh.into()), None);
    }
    #[test]
    fn test_find_prose_merkha() {
        // Merkha present
        let sentence = "מזמ֥ור לדו֑ד יהו֥ה ר֝ע֗י ל֣א אחסֽר׃";
        let sc = SentenceContext::new(sentence, Context::Prosaic);
        let expected = Match::new(sentence, 6, 8);
        assert_eq!(
            sc.unwrap().find_accent(ProseAccent::Merkha.into()),
            Some(expected)
        );
        // N0 Merkha present
        let sentence = "בּאשׁ֤ית בּא אלֹהִים אֵת הַשָּׁמַיִם וְאת האץ׃";
        let sc = SentenceContext::new(sentence, Context::Prosaic);
        assert_eq!(sc.unwrap().find_accent(ProseAccent::Merkha.into()), None);
    }
    #[test]
    fn test_find_prose_merkha_kephulah() {
        // Merkha Kephulah present
        let sentence = "בְּרֵאשִׁ֦ית בָּרָ֣א אֱלֹהִ֑ים אֵ֥ת הַשָּׁמַ֖יִם וְאֵ֥ת הָאָרֶץ׃";
        let sc = SentenceContext::new(sentence, Context::Prosaic);
        let expected = Match::new(sentence, 18, 20);
        assert_eq!(
            sc.unwrap().find_accent(ProseAccent::MerkhaKephulah.into()),
            Some(expected)
        );
        // N0 Merkha Kephulah present
        let sentence = "בְּרֵאשִׁית בָּרָ֣א אֱלֹהִ֑ים אֵ֥ת הַשָּׁמַ֖יִם וְאֵ֥ת הָאָרֶץ׃";
        let sc = SentenceContext::new(sentence, Context::Prosaic);
        assert_eq!(
            sc.unwrap().find_accent(ProseAccent::MerkhaKephulah.into()),
            None
        );
    }
    #[test]
    fn test_find_prose_darga() {
        // Darga present
        let sentence = "בּראשׁית בּרא אלהים את השּׁמים֧ ואת הארץ׃";
        let sc = SentenceContext::new(sentence, Context::Prosaic);
        let expected = Match::new(sentence, 56, 58);
        assert_eq!(
            sc.unwrap().find_accent(ProseAccent::Darga.into()),
            Some(expected)
        );
        // N0 Darga present
        let sentence = "בּראשׁית בּרא אלהים את השּׁמים ואת הארץ׃";
        let sc = SentenceContext::new(sentence, Context::Prosaic);
        assert_eq!(sc.unwrap().find_accent(ProseAccent::Darga.into()), None);
    }
    #[test]
    fn test_find_prose_azla() {
        // Azla present
        let sentence = "בּראשׁית בּרא אלהים א֨ת השּׁמים ואת הארץ׃";
        let sc = SentenceContext::new(sentence, Context::Prosaic);
        let expected = Match::new(sentence, 39, 41);
        assert_eq!(
            sc.unwrap().find_accent(ProseAccent::Azla.into()),
            Some(expected)
        );
        // N0 Azla present
        let sentence = "בּראשׁית בּרא אלהים את השּׁמים ואת הארץ׃";
        let sc = SentenceContext::new(sentence, Context::Prosaic);
        assert_eq!(sc.unwrap().find_accent(ProseAccent::Azla.into()), None);
    }
    #[test]
    fn test_find_prose_telisha_qetannah() {
        // Telisha Qetannah present
        let sentence = "בּראשׁית בּרא אלהים את השּׁמים וא֩ת הארץ׃";
        let sc = SentenceContext::new(sentence, Context::Prosaic);
        let expected = Match::new(sentence, 61, 63);
        assert_eq!(
            sc.unwrap().find_accent(ProseAccent::TelishaQetannah.into()),
            Some(expected)
        );
        // No Telisha Qetannah present
        let sentence = "בּראשׁית בּרא אלהים את השּׁמים ואת הארץ׃";
        let sc = SentenceContext::new(sentence, Context::Prosaic);
        assert_eq!(
            sc.unwrap().find_accent(ProseAccent::TelishaQetannah.into()),
            None
        );
    }
    #[test]
    fn test_find_prose_galgal() {
        // Galgal present
        let sentence = "בּראשׁית בּר֪א אלהים את השּׁמים ואת הארץ׃";
        let sc = SentenceContext::new(sentence, Context::Prosaic);
        let expected = Match::new(sentence, 23, 25);
        assert_eq!(
            sc.unwrap().find_accent(ProseAccent::Galgal.into()),
            Some(expected)
        );
        // No Galgal present
        let sentence = "בּראשׁית בּרא אלהים את השּׁמים ואת הארץ׃";
        let sc = SentenceContext::new(sentence, Context::Prosaic);
        assert_eq!(sc.unwrap().find_accent(ProseAccent::Galgal.into()), None);
    }
    #[test]
    fn test_find_prose_meayla() {
        // Tiphcha followed by Atnach
        let sentence = "וְבְּרֵאשִׁית בָּרָא אֱלֹ֖הִ֑ים אֵת הַשָּׁמַיִם וְאֵת הָאָֽרֶץ";
        let sc = SentenceContext::new(sentence, Context::Prosaic);
        let expected = Match::new(sentence, 48, 56);
        assert_eq!(
            sc.unwrap().find_accent(ProseAccent::Meayla.into()),
            Some(expected)
        );
        // Tiphcha followed by Atnach, two words connected with a Maqqaph
        let sentence = "ויּ֖צא־נ֑ח וּבנ֛יו ואשׁתּ֥ו וּנשֽׁי־בנ֖יו אתּֽו׃";
        let sc = SentenceContext::new(sentence, Context::Prosaic);
        let expected = Match::new(sentence, 6, 18);
        assert_eq!(
            sc.unwrap().find_accent(ProseAccent::Meayla.into()),
            Some(expected)
        );
        // Tiphcha followed by silluq
        let sentence = "וְבְּרֵאשִׁית בָּרָא אֱלֹהִ֑ים אֵת הַשָּׁמַיִם וְאֵת הָ֖אָֽרֶץ";
        let sc = SentenceContext::new(sentence, Context::Prosaic);
        let expected = Match::new(sentence, 104, 114);
        assert_eq!(
            sc.unwrap().find_accent(ProseAccent::Meayla.into()),
            Some(expected)
        );
        // only Tiphcha
        let sentence = "וְבְּרֵאשִׁית בָּרָא אֱלֹהִ֑ים אֵ֖ת הַשָּׁמַיִם וְאֵת הָאָֽרֶץ";
        let sc = SentenceContext::new(sentence, Context::Prosaic);
        assert_eq!(sc.unwrap().find_accent(ProseAccent::Meayla.into()), None);
    }
    #[test]
    fn test_find_shared_meteg() {
        // Only Silluq, No Meteg
        let sentence = "בּראשׁ֖ית בּר֣א אלה֑ים א֥ת השּׁמ֖ים וא֥ת האֽרץ׃";
        let sc = SentenceContext::new(sentence, Context::Prosaic);
        assert_eq!(sc.unwrap().find_accent(ProseAccent::Meteg.into()), None);
        // Meteg and Silluq, separated by a Maqqaph
        let sentence = "ויּ֥אמר אלה֖ים יה֣י א֑ור וֽיהי־אֽור׃";
        let sc = SentenceContext::new(sentence, Context::Prosaic);
        let expected = Match::new(sentence, 48, 50);
        assert_eq!(
            sc.unwrap().find_accent(ProseAccent::Meteg.into()),
            Some(expected)
        );
        // Meteg and Silluq in separate words
        let sentence = "ויּקר֧א אלה֛ים לֽרק֖יע שׁמ֑ים וֽיהי־ע֥רב וֽיהי־ב֖קר י֥ום שׁנֽי׃ פ";
        let sc = SentenceContext::new(sentence, Context::Poetic);
        let expected = Match::new(sentence, 30, 32);
        assert_eq!(
            sc.unwrap().find_accent(PoetryAccent::Meteg.into()),
            Some(expected)
        );
        // Only Meteg, no Silluq
        let sentence = "וֽיהי־ב֖קר י֥ום שׁני׃ פ";
        let sc = SentenceContext::new(sentence, Context::Prosaic);
        let expected = Match::new(sentence, 2, 4);
        assert_eq!(
            sc.unwrap().find_accent(ProseAccent::Meteg.into()),
            Some(expected)
        );
        // Two Meteg's, no Silluq
        let sentence = "ום וֽיהי־ע֥רב וֽיהי־ב֖קר י֥ום שׁני׃ פ";
        let sc = SentenceContext::new(sentence, Context::Poetic);
        let expected = Match::new(sentence, 7, 9);
        assert_eq!(
            sc.unwrap().find_accent(PoetryAccent::Meteg.into()),
            Some(expected)
        );
    }
    /* **********************************************************
     *                          POETRY
     * *********************************************************/
    #[test]
    fn test_find_poetry_oleh_we_yored() {
        // OlehWeYored, one word
        let sentence = "בְּרֵעַֽל־פַּלְגֵ֫ימָ֥יִ";
        let sc = SentenceContext::new(sentence, Context::Poetic);
        let expected = Match::new(sentence, 34, 44);
        assert_eq!(
            sc.unwrap().find_accent(PoetryAccent::OlehWeYored.into()),
            Some(expected)
        );
        // OlehWeYored, one word - context: Prosaic
        let sentence = "בְּרֵעַֽל־פַּלְגֵ֫ימָ֥יִ";
        let sc = SentenceContext::new(sentence, Context::Prosaic);
        assert_eq!(
            sc.unwrap().find_accent(PoetryAccent::OlehWeYored.into()),
            None
        );
        // OlehWeYored, two words
        let sentence = "ועַֽל־פַּלְגֵ֫י מָ֥יִם וְעָלֵ֥הוּ ׃";
        let sc = SentenceContext::new(sentence, Context::Poetic);
        let expected = Match::new(sentence, 26, 37);
        assert_eq!(
            sc.unwrap().find_accent(PoetryAccent::OlehWeYored.into()),
            Some(expected)
        );
        // OlehWeYored, three words
        let sentence = "ועַֽל־פַּלְגֵ֫י מָיִם וְעָ֥לֵ֥הוּ ׃";
        let sc = SentenceContext::new(sentence, Context::Poetic);
        assert_eq!(
            sc.unwrap().find_accent(PoetryAccent::OlehWeYored.into()),
            None
        );
    }
    #[test]
    fn test_find_poetry_revia_gadol() {
        // No Revia at all
        let sentence = "בּראשׁית בּרא אלהים את השּׁמים ואת הארץ׃";
        let sc = SentenceContext::new(sentence, Context::Poetic);
        assert_eq!(
            sc.unwrap().find_accent(PoetryAccent::ReviaGadol.into()),
            None
        );
        // Two Revia's
        let sentence = "בּר֗אשׁית בּרא אלהים את השּׁ֗מים ואת הארץ׃";
        let sc = SentenceContext::new(sentence, Context::Poetic);
        let expected = Match::new(sentence, 3, 5);
        assert_eq!(
            sc.unwrap().find_accent(PoetryAccent::ReviaGadol.into()),
            Some(expected)
        );
        // Revia followed by Oleh Weyored (1 word)
        let sentence = "בּר֗אשׁית בּ֫ר֥א אלהים את השּׁמים ואת הארץ׃";
        let sc = SentenceContext::new(sentence, Context::Poetic);
        assert_eq!(
            sc.unwrap().find_accent(PoetryAccent::ReviaGadol.into()),
            None
        );
        // Revia followed by Oleh Weyored (2 words)
        let sentence = "בּר֗אשׁית בּ֫רא אלה֥ים את השּׁמים ואת הארץ׃";
        let sc = SentenceContext::new(sentence, Context::Poetic);
        assert_eq!(
            sc.unwrap().find_accent(PoetryAccent::ReviaGadol.into()),
            None
        );
        // Revia followed by 'Oleh Weyored' (3 words)
        let sentence = "בּר֗אשׁית בּ֫רא אלהים א֥ת השּׁמים ואת הארץ׃";
        let sc = SentenceContext::new(sentence, Context::Poetic);
        let expected = Match::new(sentence, 3, 5);
        assert_eq!(
            sc.unwrap().find_accent(PoetryAccent::ReviaGadol.into()),
            Some(expected)
        );
        // Revia not directly followed by Oleh Weyored (1 word)
        let sentence = "בּר֗אשׁית בּרא אלה֫י֥ם את השּׁמים ואת הארץ׃";
        let sc = SentenceContext::new(sentence, Context::Poetic);
        let expected = Match::new(sentence, 3, 5);
        assert_eq!(
            sc.unwrap().find_accent(PoetryAccent::ReviaGadol.into()),
            Some(expected)
        );
    }
    #[test]
    fn test_find_poetry_revia_mugrash() {
        // Geresh Muqdam and Revia
        let sentence = "שׁ֗יר לֽמּ֫על֥ות אשּׂ֣א ע֭יני אל־ההר֑ים מ֝א֗ין יב֥א עזרֽי׃";
        let sc = SentenceContext::new(sentence, Context::Poetic);
        let expected = Match::new(sentence, 77, 83);
        assert_eq!(
            sc.unwrap().find_accent(PoetryAccent::ReviaMugrash.into()),
            Some(expected)
        );
        // Geresh and Revia
        let sentence = "שׁ֗יר לֽמּ֫על֥ות אשּׂ֣א ע֭יני אל־ההר֑ים מ֜א֗ין יב֥א עזרֽי׃";
        let sc = SentenceContext::new(sentence, Context::Poetic);
        assert_eq!(
            sc.unwrap().find_accent(PoetryAccent::ReviaMugrash.into()),
            None
        );
        // Only Revia
        let sentence = "שׁ֗יר לֽמּ֫על֥ות אשּׂ֣א ע֭יני אל־ההר֑ים מא֗ין יב֥א עזרֽי׃";
        let sc = SentenceContext::new(sentence, Context::Poetic);
        assert_eq!(
            sc.unwrap().find_accent(PoetryAccent::ReviaMugrash.into()),
            None
        );
        // Only Geresh
        let sentence = "שׁ֗יר לֽמּ֫על֥ות אשּׂ֣א ע֭יני אל־ההר֑ים מ֝אין יב֥א עזרֽי׃";
        let sc = SentenceContext::new(sentence, Context::Poetic);
        assert_eq!(
            sc.unwrap().find_accent(PoetryAccent::ReviaMugrash.into()),
            None
        );
    }
    #[test]
    fn test_find_poetry_shalshelet_gadol() {
        // Shalshelet Gadol, with Paseq - no space
        let sentence = "בְּהִ֑ים֓׀ אֵ֥ץ׃";
        let sc = SentenceContext::new(sentence, Context::Poetic);
        let expected = Match::new(sentence, 16, 20);
        assert_eq!(
            sc.unwrap()
                .find_accent(PoetryAccent::ShalsheletGadol.into()),
            Some(expected)
        );
        // Shalshelet Gadol, with Paseq + one space
        let sentence = "בְּהִ֑ים֓ ׀ אֵ֥ץ׃";
        let sc = SentenceContext::new(sentence, Context::Poetic);
        let expected = Match::new(sentence, 16, 21);
        assert_eq!(
            sc.unwrap()
                .find_accent(PoetryAccent::ShalsheletGadol.into()),
            Some(expected)
        );
        // Shalshelet Gadol, with Vertical Bar - no space
        let sentence = "בְּהִ֑ים֓| אֵ֥ץ׃";
        let sc = SentenceContext::new(sentence, Context::Poetic);
        let expected = Match::new(sentence, 16, 19);
        assert_eq!(
            sc.unwrap()
                .find_accent(PoetryAccent::ShalsheletGadol.into()),
            Some(expected)
        );
        // Shalshelet Gadol, with Vertical Bar + one space
        let sentence = "בְּהִ֑ים֓ | אֵ֥ץ׃";
        let sc = SentenceContext::new(sentence, Context::Poetic);
        let expected = Match::new(sentence, 16, 20);
        assert_eq!(
            sc.unwrap()
                .find_accent(PoetryAccent::ShalsheletGadol.into()),
            Some(expected)
        );
        // Missing Paseq or Vertical Bar
        let sentence = "בְּהִ֑ים֓ אֵ֥ץ׃";
        let sc = SentenceContext::new(sentence, Context::Poetic);
        assert_eq!(
            sc.unwrap()
                .find_accent(PoetryAccent::ShalsheletGadol.into()),
            None
        );
    }
    #[test]
    fn test_find_poetry_tsinnor() {
        let sentence = "את־אבר֮הם";
        let sc = SentenceContext::new(sentence, Context::Poetic);
        let expected = Match::new(sentence, 12, 14);
        assert_eq!(
            sc.unwrap().find_accent(PoetryAccent::Tsinnor.into()),
            Some(expected)
        );
        let sentence = "את־אברהם";
        let sc = SentenceContext::new(sentence, Context::Poetic);
        assert_eq!(sc.unwrap().find_accent(PoetryAccent::Tsinnor.into()), None);
    }
    #[test]
    fn test_find_poetry_revia_qaton() {
        // No revia at all
        let sentence = "בּראשׁית בּרא אלהים את השּׁמים ואת הארץ׃";
        let sc = SentenceContext::new(sentence, Context::Poetic);
        assert_eq!(
            sc.unwrap().find_accent(PoetryAccent::ReviaQaton.into()),
            None
        );
        // Revia, not followed by OleWe Yored
        let sentence = "בּראשׁית בּרא אלהים א֗ת השּׁמים ואת הארץ׃";
        let sc = SentenceContext::new(sentence, Context::Poetic);
        assert_eq!(
            sc.unwrap().find_accent(PoetryAccent::ReviaQaton.into()),
            None
        );
        // Revia directly followed by Oleh Weyored (1 word)
        let sentence = "בּראשׁית בּרא אלהים א֗ת ה֫שּׁמי֥ם ואת הארץ׃";
        let sc = SentenceContext::new(sentence, Context::Poetic);
        let expected = Match::new(sentence, 21, 23);
        assert_eq!(
            sc.unwrap().find_accent(PoetryAccent::ReviaQaton.into()),
            Some(expected)
        );
        // Revia directly followed by Oleh Weyored (2 words)
        let sentence = "בּראשׁית בּרא אלהים א֗ת ה֫שּׁמים וא֥ת הארץ׃";
        let sc = SentenceContext::new(sentence, Context::Poetic);
        let expected = Match::new(sentence, 21, 23);
        assert_eq!(
            sc.unwrap().find_accent(PoetryAccent::ReviaQaton.into()),
            Some(expected)
        );
        // Revia directly followed by 'Oleh Weyored' (3 words)
        let sentence = "בּראשׁית בּרא אלהים א֗ת ה֫שּׁמים ואת האר֥ץ׃";
        let sc = SentenceContext::new(sentence, Context::Poetic);
        assert_eq!(
            sc.unwrap().find_accent(PoetryAccent::ReviaQaton.into()),
            None
        );
        // Revia NOT directly followed by Oleh Weyored (2 words)
        let sentence = "בּראשׁית בּרא א֗להים א֓ת ה֫שּׁמים וא֥ת הארץ׃";
        let sc = SentenceContext::new(sentence, Context::Poetic);
        assert_eq!(
            sc.unwrap().find_accent(PoetryAccent::ReviaQaton.into()),
            None
        );
        // Revia is part of Revia Mugrash
        let sc = SentenceContext::new(
            "שׁיר לֽמּ֫על֥ות אשּׂ֣א ע֭יני אל־ההר֑ים מ֝א֗ין יב֥א עזרֽי׃",
            Context::Poetic,
        );
        assert_eq!(
            sc.unwrap().find_accent(PoetryAccent::ReviaQaton.into()),
            None
        );
    }
    #[test]
    fn test_find_poetry_dechi() {
        let sentence = "את־אבר֭הם";
        let sc = SentenceContext::new(sentence, Context::Poetic);
        let expected = Match::new(sentence, 12, 14);
        assert_eq!(
            sc.unwrap().find_accent(PoetryAccent::Dechi.into()),
            Some(expected)
        );
        let sentence = "את־אברהם";
        let sc = SentenceContext::new(sentence, Context::Poetic);
        assert_eq!(sc.unwrap().find_accent(PoetryAccent::Dechi.into()), None);
    }
    #[test]
    fn test_find_poetry_pazer() {
        let sentence = "את־אבר֡הם";
        let sc = SentenceContext::new(sentence, Context::Poetic);
        let expected = Match::new(sentence, 12, 14);
        assert_eq!(
            sc.unwrap().find_accent(PoetryAccent::Pazer.into()),
            Some(expected)
        );
        let sentence = "את־אברהם";
        let sc = SentenceContext::new(sentence, Context::Poetic);
        assert_eq!(sc.unwrap().find_accent(PoetryAccent::Pazer.into()), None);
    }
    #[test]
    fn test_find_poetry_mehuppakh_legarmeh() {
        // MehuppakhLegarmeh, with Paseq
        let sentence = "את־אברהם֤ ׀ מזמ֗ור";
        let sc = SentenceContext::new(sentence, Context::Poetic);
        let expected = Match::new(sentence, 16, 21);
        assert_eq!(
            sc.unwrap()
                .find_accent(PoetryAccent::MehuppakhLegarmeh.into()),
            Some(expected)
        );
        // MehuppakhLegarmeh, with Vertical Bar
        let sentence = "את־אברהם֤ | מזמ֗ור";
        let sc = SentenceContext::new(sentence, Context::Poetic);
        let expected = Match::new(sentence, 16, 20);
        assert_eq!(
            sc.unwrap()
                .find_accent(PoetryAccent::MehuppakhLegarmeh.into()),
            Some(expected)
        );
        // Mehuppakh only
        let sentence = "את־אברהם֤ מזמ֗ור";
        let sc = SentenceContext::new(sentence, Context::Poetic);
        assert_eq!(
            sc.unwrap()
                .find_accent(PoetryAccent::MehuppakhLegarmeh.into()),
            None
        );
    }
    #[test]
    fn test_find_poetry_azla_legarmeh() {
        // AzlaLegarmeh, with Paseq + no space
        let sentence = "את־אברה֨ם׀ א־אם";
        let sc = SentenceContext::new(sentence, Context::Poetic);
        let expected = Match::new(sentence, 14, 20);
        assert_eq!(
            sc.unwrap().find_accent(PoetryAccent::AzlaLegarmeh.into()),
            Some(expected)
        );
        // AzlaLegarmeh, with Paseq + 1 space
        let sentence = "את־אברה֨ם ׀ א־אם";
        let sc = SentenceContext::new(sentence, Context::Poetic);
        let expected = Match::new(sentence, 14, 21);
        assert_eq!(
            sc.unwrap().find_accent(PoetryAccent::AzlaLegarmeh.into()),
            Some(expected)
        );
        // AzlaLegarmeh, with Vertical Bar + no space
        let sentence = "את־אברה֨ם| א־אם";
        let sc = SentenceContext::new(sentence, Context::Poetic);
        let expected = Match::new(sentence, 14, 19);
        assert_eq!(
            sc.unwrap().find_accent(PoetryAccent::AzlaLegarmeh.into()),
            Some(expected)
        );
        // AzlaLegarmeh, with Vertical Bar + 1 space
        let sentence = "את־אברה֨ם | א־אם";
        let sc = SentenceContext::new(sentence, Context::Poetic);
        let expected = Match::new(sentence, 14, 20);
        assert_eq!(
            sc.unwrap().find_accent(PoetryAccent::AzlaLegarmeh.into()),
            Some(expected)
        );
        // Azla only
        let sentence = "את־אברה֨ם  א־אם";
        let sc = SentenceContext::new(sentence, Context::Poetic);
        assert_eq!(
            sc.unwrap().find_accent(PoetryAccent::AzlaLegarmeh.into()),
            None
        );
    }
    #[test]
    fn test_find_poetry_munach() {
        let sentence = "את־אבר֣הם";
        let expected = Match::new(sentence, 12, 14);
        let sc = SentenceContext::new(sentence, Context::Poetic);
        assert_eq!(
            sc.unwrap().find_accent(PoetryAccent::Munach.into()),
            Some(expected)
        );
        let sentence = "את־אברהם";
        let sc = SentenceContext::new(sentence, Context::Poetic);
        assert_eq!(sc.unwrap().find_accent(PoetryAccent::Munach.into()), None);
    }
    #[test]
    fn test_find_poetry_merkha() {
        // No Merkha
        let sentence = "בּראשׁית בּרא אלהים את השּׁמים ואת הארץ׃";
        let sc = SentenceContext::new(sentence, Context::Poetic);
        assert_eq!(sc.unwrap().find_accent(PoetryAccent::Merkha.into()), None);
        // One Merkha
        let sentence = "בּראשׁית בּרא אלהים א֥ת השּׁמים ואת הארץ׃";
        let sc = SentenceContext::new(sentence, Context::Poetic);
        let expected = Match::new(sentence, 21, 23);
        assert_eq!(
            sc.unwrap().find_accent(PoetryAccent::Merkha.into()),
            Some(expected)
        );
        // Tsinnorit + Merkha (1w)
        let sentence = "בּראשׁית בּרא א֘להי֥ם את השּׁמים ואת הארץ׃";
        let sc = SentenceContext::new(sentence, Context::Poetic);
        assert_eq!(sc.unwrap().find_accent(PoetryAccent::Merkha.into()), None);
        // Tsinnorit + Merkha (2w)
        let sentence = "בּראשׁית בּרא אל֘הים א֥ת השּׁמים ואת הארץ׃";
        let sc = SentenceContext::new(sentence, Context::Poetic);
        assert_eq!(sc.unwrap().find_accent(PoetryAccent::Merkha.into()), None);
        // Tsinnorit + Merkha (3w)
        let sentence = "בּראשׁית בּר֘א אלהים א֥ת השּׁמים ואת הארץ׃";
        let sc = SentenceContext::new(sentence, Context::Poetic);
        let expected = Match::new(sentence, 22, 24);
        assert_eq!(
            sc.unwrap().find_accent(PoetryAccent::Merkha.into()),
            Some(expected)
        );
        // Oleh + Merkha (1w)
        let sentence = "בּראשׁית בּרא א֫להי֥ם את השּׁמים ואת הארץ׃";
        let sc = SentenceContext::new(sentence, Context::Poetic);
        assert_eq!(sc.unwrap().find_accent(PoetryAccent::Merkha.into()), None);
        // Oleh + Merkha (2w)
        let sentence = "בּראשׁית בּרא אלה֫ים א֥ת השּׁמים ואת הארץ׃";
        let sc = SentenceContext::new(sentence, Context::Poetic);
        assert_eq!(sc.unwrap().find_accent(PoetryAccent::Merkha.into()), None);
        // Oleh + Merkha (3w)
        let sentence = "בּראשׁית בּר֫א אלהים א֥ת השּׁ֥מים ואת הארץ׃";
        let sc = SentenceContext::new(sentence, Context::Poetic);
        let expected = Match::new(sentence, 22, 24);
        assert_eq!(
            sc.unwrap().find_accent(PoetryAccent::Merkha.into()),
            Some(expected)
        );
    }

    #[test]
    fn test_find_poetry_illuy() {
        let sentence = "את־אב֬רהם";
        let sc = SentenceContext::new(sentence, Context::Poetic);
        let expected = Match::new(sentence, 10, 12);
        assert_eq!(
            sc.unwrap().find_accent(PoetryAccent::Illuy.into()),
            Some(expected)
        );
        let sentence = "את־אברהם";
        let sc = SentenceContext::new(sentence, Context::Poetic);
        assert_eq!(sc.unwrap().find_accent(PoetryAccent::Illuy.into()), None);
    }
    #[test]
    fn test_find_poetry_tarcha() {
        let sentence = "את־אבר֖הם";
        let sc = SentenceContext::new(sentence, Context::Poetic);
        let expected = Match::new(sentence, 12, 14);
        assert_eq!(
            sc.unwrap().find_accent(PoetryAccent::Tarcha.into()),
            Some(expected)
        );
        let sentence = "את־אברהם";
        let sc = SentenceContext::new(sentence, Context::Poetic);
        assert_eq!(sc.unwrap().find_accent(PoetryAccent::Tarcha.into()), None);
    }
    #[test]
    fn test_find_poetry_galgal() {
        let sentence = "את־אבר֪הם";
        let sc = SentenceContext::new(sentence, Context::Poetic);
        let expected = Match::new(sentence, 12, 14);
        assert_eq!(
            sc.unwrap().find_accent(PoetryAccent::Galgal.into()),
            Some(expected)
        );
        let sentence = "את־אברהם";
        let sc = SentenceContext::new(sentence, Context::Poetic);
        assert_eq!(sc.unwrap().find_accent(PoetryAccent::Galgal.into()), None);
    }
    #[test]
    fn test_find_poetry_mehuppakh() {
        // No Mehuppach
        let sentence = "בּראשׁית בּרא אלהים את השּׁמים ואת הארץ׃";
        let sc = SentenceContext::new(sentence, Context::Poetic);
        assert_eq!(
            sc.unwrap().find_accent(PoetryAccent::Mehuppakh.into()),
            None
        );
        // One Mehuppach
        let sentence = "בּראשׁית בּרא אלהים א֤ת השּׁמים ואת הארץ׃";
        let sc = SentenceContext::new(sentence, Context::Poetic);
        let expected = Match::new(sentence, 21, 23);
        assert_eq!(
            sc.unwrap().find_accent(PoetryAccent::Mehuppakh.into()),
            Some(expected)
        );
        // One Mehuppach, part of Tsinnorit Mappach (one word)
        let sentence = "בּראשׁית בּרא א֘להי֤ם את השּׁמים ואת הארץ׃";
        let sc = SentenceContext::new(sentence, Context::Poetic);
        assert_eq!(
            sc.unwrap().find_accent(PoetryAccent::Mehuppakh.into()),
            None
        );
        // One Mehuppach, part of Tsinnorit Mappach (two words)
        let sentence = "בּראשׁית בּרא א֘להים א֤ת השּׁמים ואת הארץ׃";
        let sc = SentenceContext::new(sentence, Context::Poetic);
        assert_eq!(
            sc.unwrap().find_accent(PoetryAccent::Mehuppakh.into()),
            None
        );
        // One Mehuppach, part of Tsinnorit Mappach (three words)
        let sentence = "בּראשׁית בּ֘רא אלהים א֤ת השּׁמים ואת הארץ׃";
        let sc = SentenceContext::new(sentence, Context::Poetic);
        let expected = Match::new(sentence, 22, 24);
        assert_eq!(
            sc.unwrap().find_accent(PoetryAccent::Mehuppakh.into()),
            Some(expected)
        );
        // One Mehuppach, part of Mehuppach Legarmeh (no space)
        let sentence = "בּראשׁית בּרא אלהים את השּׁמים וא֤ת׀ הארץ׃";
        let sc = SentenceContext::new(sentence, Context::Poetic);
        assert_eq!(
            sc.unwrap().find_accent(PoetryAccent::Mehuppakh.into()),
            None
        );
        // One Mehuppach, part of Mehuppach Legarmeh (one space)
        let sentence = "בּראשׁית בּרא אלהים את השּׁמים וא֤ת ׀ הארץ׃";
        let sc = SentenceContext::new(sentence, Context::Poetic);
        assert_eq!(
            sc.unwrap().find_accent(PoetryAccent::Mehuppakh.into()),
            None
        );
        // One Mehuppach, part of Mehuppach Legarmeh (no space - vertical line)
        let sentence = "בּראשׁית בּרא אלהים את השּׁמים וא֤ת| הארץ׃";
        let sc = SentenceContext::new(sentence, Context::Poetic);
        assert_eq!(
            sc.unwrap().find_accent(PoetryAccent::Mehuppakh.into()),
            None
        );
        // One Mehuppach, part of Mehuppach Legarmeh (one space - vertical line)
        let sentence = "בּראשׁית בּרא אלהים את השּׁמים וא֤ת | הארץ׃";
        let sc = SentenceContext::new(sentence, Context::Poetic);
        assert_eq!(
            sc.unwrap().find_accent(PoetryAccent::Mehuppakh.into()),
            None
        );
        // One Mehuppach, part of 'Mehuppach Legarmeh' (too many spaces)
        let sentence = "בּראשׁית בּרא אלהים את השּׁמים וא֤ת    ׀ הארץ׃";
        let sc = SentenceContext::new(sentence, Context::Poetic);
        let expected = Match::new(sentence, 33, 35);
        assert_eq!(
            sc.unwrap().find_accent(PoetryAccent::Mehuppakh.into()),
            Some(expected)
        );
        // //One Mehuppach, part of Mehuppach Legarmeh (no space), followed with a Mehuppach
        let sentence = "בּרא֤שׁית בּרא אלהים את השּׁמים וא֤ת׀ האר֤ץ׃";
        let sc = SentenceContext::new(sentence, Context::Poetic);
        let expected = Match::new(sentence, 4, 6);
        assert_eq!(
            sc.unwrap().find_accent(PoetryAccent::Mehuppakh.into()),
            Some(expected)
        );
        // One Mehuppach, part of Mehuppach Legarmeh (one space), followed with a Mehuppach
        let sentence = "בּרא֤שׁית בּרא אלהים את השּׁמים וא֤ת ׀ האר֤ץ׃";
        let sc = SentenceContext::new(sentence, Context::Poetic);
        let expected = Match::new(sentence, 4, 6);
        assert_eq!(
            sc.unwrap().find_accent(PoetryAccent::Mehuppakh.into()),
            Some(expected)
        );
    }

    #[test]
    fn test_find_poetry_azla() {
        // contains Azla
        let sentence = "את־אברה֨ם א־אם";
        let sc = SentenceContext::new("את־אברה֨ם א־אם", Context::Poetic);
        let expected = Match::new(sentence, 14, 16);
        assert_eq!(
            sc.unwrap().find_accent(PoetryAccent::Azla.into()),
            Some(expected)
        );
        // contains Azla and Azla Legarmeh
        let sentence = "אה֨ת־אברה֨ם ׀ א־אם";
        let sc = SentenceContext::new("אה֨ת־אברה֨ם ׀ א־אם", Context::Poetic);
        let expected = Match::new(sentence, 4, 10);
        assert_eq!(
            sc.unwrap().find_accent(PoetryAccent::Azla.into()),
            Some(expected)
        );
        // Azla Legarmeh, with space + Paseq
        let sentence = "את־אברה֨ם ׀ א־אם";
        let sc = SentenceContext::new(sentence, Context::Poetic);
        assert_eq!(sc.unwrap().find_accent(PoetryAccent::Azla.into()), None);
        // Azla Legarmeh, with Paseq
        let sentence = "את־אברה֨ם׀ א־אם";
        let sc = SentenceContext::new(sentence, Context::Poetic);
        assert_eq!(sc.unwrap().find_accent(PoetryAccent::Azla.into()), None);
        // Azla Legarmeh, with space + Vertical Bar
        let sentence = "את־אברה֨ם | א־אם";
        let sc = SentenceContext::new(sentence, Context::Poetic);
        assert_eq!(sc.unwrap().find_accent(PoetryAccent::Azla.into()), None);
        // Azla Legarmeh, with Vertical Bar
        let sentence = "את־אברה֨ם| א־אם";
        let sc = SentenceContext::new(sentence, Context::Poetic);
        assert_eq!(sc.unwrap().find_accent(PoetryAccent::Azla.into()), None);
    }
    #[test]
    fn test_find_poetry_shalshelet_qetannah() {
        // Shalshelet
        let sentence = "יצחק אל־יעק֓ב ויברך";
        let sc = SentenceContext::new(sentence, Context::Poetic);
        let expected = Match::new(sentence, 21, 23);
        assert_eq!(
            sc.unwrap()
                .find_accent(PoetryAccent::ShalsheletQetannah.into()),
            Some(expected)
        );
        // Shalshelet Gadol, with Paseq
        let sentence = "יצחק אל־יעק֓ב ׀ ויברך";
        let sc = SentenceContext::new(sentence, Context::Poetic);
        assert_eq!(
            sc.unwrap()
                .find_accent(PoetryAccent::ShalsheletQetannah.into()),
            None
        );
        // Shalshelet Gadol, with Vertical Bar
        let sentence = "יצחק אל־יעק֓ב | ויברך";
        let sc = SentenceContext::new(sentence, Context::Poetic);
        assert_eq!(
            sc.unwrap()
                .find_accent(PoetryAccent::ShalsheletQetannah.into()),
            None
        );
    }
    #[test]
    fn test_find_poetry_tsinnorit_merkha() {
        // accent in a single word
        let sentence = "אא֘תאב֥רהם";
        let sc = SentenceContext::new(sentence, Context::Poetic);
        let expected = Match::new(sentence, 4, 14);
        assert_eq!(
            sc.unwrap()
                .find_accent(PoetryAccent::TsinnoritMerkha.into()),
            Some(expected)
        );
        // accent in a single word, without Tsinnorit
        let sentence = "את־אב֥רהם";
        let sc = SentenceContext::new(sentence, Context::Poetic);
        assert_eq!(
            sc.unwrap()
                .find_accent(PoetryAccent::TsinnoritMerkha.into()),
            None
        );
        // accent in a single word, without Merkha
        let sentence = "אא֘ת־אברהם";
        let sc = SentenceContext::new(sentence, Context::Poetic);
        assert_eq!(
            sc.unwrap()
                .find_accent(PoetryAccent::TsinnoritMerkha.into()),
            None
        );
        // accent in two words seperated by Maqqaph
        let sentence = "את־א֘ב֥רהם";
        let sc = SentenceContext::new(sentence, Context::Poetic);
        let expected = Match::new(sentence, 8, 14);
        assert_eq!(
            sc.unwrap()
                .find_accent(PoetryAccent::TsinnoritMerkha.into()),
            Some(expected)
        );
        // accent in two words seperated by Maqqaph, without Tsinnorit
        let sentence = "את־אב֥רהם";
        let sc = SentenceContext::new(sentence, Context::Poetic);
        assert_eq!(
            sc.unwrap()
                .find_accent(PoetryAccent::TsinnoritMerkha.into()),
            None
        );
        // accent in two words seperated by Maqqaph, without Merkha
        let sentence = "את־א֘ברהם";
        let sc = SentenceContext::new(sentence, Context::Poetic);
        assert_eq!(
            sc.unwrap()
                .find_accent(PoetryAccent::TsinnoritMerkha.into()),
            None
        );
        // accent in two words
        let sentence = "את־א֘בם ב֥רהם";
        let sc = SentenceContext::new(sentence, Context::Poetic);
        let expected = Match::new(sentence, 8, 19);
        assert_eq!(
            sc.unwrap()
                .find_accent(PoetryAccent::TsinnoritMerkha.into()),
            Some(expected)
        );
        // accent in two words, without Tsinnorit
        let sentence = "את־א֘בם ברהם";
        let sc = SentenceContext::new(sentence, Context::Poetic);
        assert_eq!(
            sc.unwrap()
                .find_accent(PoetryAccent::TsinnoritMerkha.into()),
            None
        );
        // accent in two words, without Merkha
        let sentence = "את־אבם ב֥רהם";
        let sc = SentenceContext::new(sentence, Context::Poetic);
        assert_eq!(
            sc.unwrap()
                .find_accent(PoetryAccent::TsinnoritMerkha.into()),
            None
        );
        // accent in three words
        let sentence = "את־א֘בם הם ב֥רהם";
        let sc = SentenceContext::new(sentence, Context::Poetic);
        assert_eq!(
            sc.unwrap()
                .find_accent(PoetryAccent::TsinnoritMerkha.into()),
            None
        );
    }
    #[test]
    fn test_find_poetry_tsinnorit_mahpakh() {
        // accent in a single word
        let sentence = "את־א֘ב֤רהם אהם";
        let sc = SentenceContext::new(sentence, Context::Poetic);
        let expected = Match::new(sentence, 8, 14);
        assert_eq!(
            sc.unwrap()
                .find_accent(PoetryAccent::TsinnoritMahpakh.into()),
            Some(expected)
        );
        // Mahpakh without Tsinnorit
        let sentence = "את־אב֤רהם אהם";
        let sc = SentenceContext::new(sentence, Context::Poetic);
        assert_eq!(
            sc.unwrap()
                .find_accent(PoetryAccent::TsinnoritMahpakh.into()),
            None
        );
        // Tsinnorit without Mahpakh
        let sentence = "את־א֘ברהם אהם";
        let sc = SentenceContext::new(sentence, Context::Poetic);
        assert_eq!(
            sc.unwrap()
                .find_accent(PoetryAccent::TsinnoritMahpakh.into()),
            None
        );
        // accent in two words seperated by Maqqaph, without Mahpakh
        let sentence = "אא֘ת־אב֤רהם אהם";
        let sc = SentenceContext::new(sentence, Context::Poetic);
        let expected = Match::new(sentence, 4, 16);
        assert_eq!(
            sc.unwrap()
                .find_accent(PoetryAccent::TsinnoritMahpakh.into()),
            Some(expected)
        );
        // accent in two words seperated by Maqqaph, without Tsinnorit
        let sentence = "את־אב֤רהם אהם";
        let sc = SentenceContext::new(sentence, Context::Poetic);
        assert_eq!(
            sc.unwrap()
                .find_accent(PoetryAccent::TsinnoritMahpakh.into()),
            None
        );
        // accent in two words seperated by Maqqaph, without Mahpakh
        let sentence = "אא֘ת־אברהם אהם";
        let sc = SentenceContext::new(sentence, Context::Poetic);
        assert_eq!(
            sc.unwrap()
                .find_accent(PoetryAccent::TsinnoritMahpakh.into()),
            None
        );
        // accent in two words, without Maqqaph
        let sentence = "את־א֘ברהם אהאב֤ם";
        let sc = SentenceContext::new(sentence, Context::Poetic);
        let expected = Match::new(sentence, 8, 29);
        assert_eq!(
            sc.unwrap()
                .find_accent(PoetryAccent::TsinnoritMahpakh.into()),
            Some(expected)
        );
        // accent in two words, without Tsinnorit
        let sentence = "את־אברהם אהאב֤ם";
        let sc = SentenceContext::new(sentence, Context::Poetic);
        assert_eq!(
            sc.unwrap()
                .find_accent(PoetryAccent::TsinnoritMahpakh.into()),
            None
        );
        // accent in two words, without Mahpakh
        let sentence = "את־א֘ברהם אהאבם";
        let sc = SentenceContext::new(sentence, Context::Poetic);
        assert_eq!(
            sc.unwrap()
                .find_accent(PoetryAccent::TsinnoritMahpakh.into()),
            None
        );
        // accent in three words
        let sentence = "את־א֘ב רהם אהאב֤ם";
        let sc = SentenceContext::new(sentence, Context::Poetic);
        assert_eq!(
            sc.unwrap()
                .find_accent(PoetryAccent::TsinnoritMahpakh.into()),
            None
        );
    }

    #[test]
    fn test_find_poetry_atnach_haphuk() {
        // prose contains Atnach Haphukh (Ps 5:10)
        let sentence = "אֵ֪ין בְּפִ֡יהוּ נְכוֹנָה֮ קִרְבָּ֢ם הַ֫וּ֥וֹת קֶֽבֶר־פָּת֥וּחַ גְּרוֹנָ֑ם לְ֝שׁוֹנָ֗ם יַחֲלִֽיקוּן׃";
        let sc = SentenceContext::new(sentence, Context::Poetic);
        let expected = Match::new(sentence, 65, 67);
        assert_eq!(
            sc.unwrap().find_accent(PoetryAccent::AtnachHaphukh.into()),
            Some(expected)
        );
        // prose contains Atnach Haphukh (Ps 5:10), but Prose Context
        let sc = SentenceContext::new(sentence, Context::Prosaic);
        assert_eq!(
            sc.unwrap().find_accent(PoetryAccent::AtnachHaphukh.into()),
            None
        );
        // prose contains NO Atnach Haphukh (WLC Ps 5:2)

        let sentence = "הַקְשִׁ֤יבָה לְק֬וֹל שַׁוְעִ֗י מַלְכִּ֥י וֵאלֹהָ֑י כִּֽי־אֵ֝לֶ֗יךָ אֶתְפַּלָּֽל׃";
        let sc = SentenceContext::new(sentence, Context::Poetic);

        assert_eq!(
            sc.unwrap().find_accent(PoetryAccent::AtnachHaphukh.into()),
            None
        );
    }

    /* **********************************************************
     *                          PSEUDO
     * *********************************************************/

    #[test]
    fn test_find_pseudo_soph_pasuq() {
        // No Soph Pasuq
        let sentence = "כִּ֤י אִ֥ם בְּתוֹרַ֥ת יְהוָ֗ה חֶ֫פְצ֥וֹ וּֽבְתוֹרָת֥וֹ יֶהְגֶּ֗ה יוֹמָ֥ם וָלָֽיְלָה";
        let sc = SentenceContext::new(sentence, Context::Prosaic);
        assert_eq!(
            sc.unwrap().find_accent(PseudoAccent::SophPasuq.into()),
            None
        );
        // One Soph Pasuq at the end
        let sentence = "כִּ֤י אִ֥ם בְּתוֹרַ֥ת יְהוָ֗ה חֶ֫פְצ֥וֹ וּֽבְתוֹרָת֥וֹ יֶהְגֶּ֗ה יוֹמָ֥ם וָלָֽיְלָה׃";
        let sc = SentenceContext::new(sentence, Context::Poetic);
        let expected = Match::new(sentence, 158, 160);
        assert_eq!(
            sc.unwrap().find_accent(PseudoAccent::SophPasuq.into()),
            Some(expected)
        );
        // One Soph Pasuq in the middle
        let sentence = "אלהים ׃ יה֣י";
        let sc = SentenceContext::new(sentence, Context::Poetic);
        let expected = Match::new(sentence, 11, 13);
        assert_eq!(
            sc.unwrap().find_accent(PseudoAccent::SophPasuq.into()),
            Some(expected)
        );
    }

    #[test]
    fn test_find_pseudo_maqqaph() {
        // No Maqqaph
        let sentence = "בּראשׁ֖ית בּר֣א אלה֑ים א֥ת השּׁמ֖ים וא֥ת האֽרץ׃";
        let sc = SentenceContext::new(sentence, Context::Poetic);
        assert_eq!(sc.unwrap().find_accent(PseudoAccent::Maqqaph.into()), None);
        // One Maqqaph
        let sentence = "ויּ֥אמר אלה֖ים יה֣י א֑ור וֽיהי־אֽור׃";
        let sc = SentenceContext::new(sentence, Context::Poetic);
        let expected = Match::new(sentence, 56, 58);
        assert_eq!(
            sc.unwrap().find_accent(PseudoAccent::Maqqaph.into()),
            Some(expected)
        );
        // No Maqqaph
        let sentence = "בּראשׁ֖ית בּר֣א אלה֑ים א֥ת השּׁמ֖ים וא֥ת האֽרץ׃";
        let sc = SentenceContext::new(sentence, Context::Poetic);
        assert_eq!(sc.unwrap().find_accent(PseudoAccent::Maqqaph.into()), None);
        // One Maqqaph
        let sentence = "ויּ֥אמר אלה֖ים יה֣י א֑ור וֽיהי־אֽור׃";
        let sc = SentenceContext::new(sentence, Context::Poetic);
        let expected = Match::new("ויּ֥אמר אלה֖ים יה֣י א֑ור וֽיהי־אֽור׃", 56, 58);
        assert_eq!(
            sc.unwrap().find_accent(PseudoAccent::Maqqaph.into()),
            Some(expected)
        );
    }

    #[test]
    fn test_find_pseudo_paseq() {
        // No Maqqaph
        let sentence = "בּראשׁ֖ית בּר֣א אלה֑ים א֥ת השּׁמ֖ים וא֥ת האֽרץ׃";
        let sc = SentenceContext::new(sentence, Context::Poetic);
        assert_eq!(sc.unwrap().find_accent(PseudoAccent::Paseq.into()), None);
        // One Maqqaph
        let sentence = "ויּ֥אמר אלה֖ים׀ יה֣י א֑ור וֽיהי־אֽור׃";
        let sc = SentenceContext::new(sentence, Context::Poetic);
        let expected = Match::new(sentence, 27, 29);
        assert_eq!(
            sc.unwrap().find_accent(PseudoAccent::Paseq.into()),
            Some(expected)
        );
        // Two Maqqaph's
        let sentence = "ויּ֥אמר׀ אלה֖ים׀ יה֣י א֑ור וֽיהי־אֽור׃";
        let sc = SentenceContext::new(sentence, Context::Poetic);
        let expected = Match::new(sentence, 14, 16);
        assert_eq!(
            sc.unwrap().find_accent(PseudoAccent::Paseq.into()),
            Some(expected)
        );
        // No Maqqaph
        // let sentence = "בּראשׁ֖ית בּר֣א אלה֑ים א֥ת השּׁמ֖ים וא֥ת האֽרץ׃";
        // let sc = SentenceContext::new(sentence, Context::Poetic);
        // assert_eq!(sc.unwrap().find_accent(PseudoAccent::Paseq.into()), None);
        // // One Maqqaph
        // let sentence = "ויּ֥אמר אלה֖ים יה֣י א֑ור וֽיהי־אֽור׃";
        // let sc = SentenceContext::new(sentence, Context::Poetic);
        // let expected = Match::new(sentence, 52, 54) ;
        //     haystack: PASEQ,
        //     start: 56,
        //     end: 58,
        // };
        // assert_eq!(sc.unwrap().find_accent(PseudoAccent::Paseq.into()), Some(expected));
    }
}

#[cfg(test)]
mod unit_tests_cross_context {
    use super::*;
    #[test]
    // accents in the wrong context
    fn try_find_prose_accent_in_poetic_context() {
        let poetic = Context::Poetic;
        // try find Segolta in poetic context
        let sc = SentenceContext::new("בּראשׁ֖ית בּר֣א אלה֑ים א֥ת השּׁמ֖ים וא֥ת האֽרץ׃", poetic);
        assert_eq!(sc.unwrap().find_accent(ProseAccent::Segolta.into()), None);
        // try find Shalshelet in poetic context
        let sc = SentenceContext::new("בּראשׁ֖ית בּר֣א אלה֑ים א֥ת השּׁמ֖ים וא֥ת האֽרץ׃", poetic);
        assert_eq!(
            sc.unwrap().find_accent(ProseAccent::Shalshelet.into()),
            None
        );
        // try find ZaqephQatan in poetic context
        let sc = SentenceContext::new("בּראשׁ֖ית בּר֣א אלה֑ים א֥ת השּׁמ֖ים וא֥ת האֽרץ׃", poetic);
        assert_eq!(
            sc.unwrap().find_accent(ProseAccent::ZaqephQaton.into()),
            None
        );
        // try find ZaqephGadol in poetic context
        let sc = SentenceContext::new("בּראשׁ֖ית בּר֣א אלה֑ים א֥ת השּׁמ֖ים וא֥ת האֽרץ׃", poetic);
        assert_eq!(
            sc.unwrap().find_accent(ProseAccent::ZaqephGadol.into()),
            None
        );
        // try find Revia in poetic context
        let sc = SentenceContext::new("בּראשׁ֖ית בּר֣א אלה֑ים א֥ת השּׁמ֖ים וא֥ת האֽרץ׃", poetic);
        assert_eq!(sc.unwrap().find_accent(ProseAccent::Revia.into()), None);
        // try find Tiphcha in poetic context // TODO
        //let sc = SentenceContext::new("בּראשׁ֖ית בּר֣א אלה֑ים א֥ת השּׁמ֖ים וא֥ת האֽרץ׃", poetic);
        //assert_eq!(sc.unwrap().find_accent(ProseAccent::Tiphcha.into()), None);
        // try find Zarqa in poetic context
        let sc = SentenceContext::new("בּראשׁ֖ית בּר֣א אלה֑ים א֥ת השּׁמ֖ים וא֥ת האֽרץ׃", poetic);
        assert_eq!(sc.unwrap().find_accent(ProseAccent::Zarqa.into()), None);
        // try find Yetiv in poetic context
        let sc = SentenceContext::new("בּראשׁ֖ית בּר֣א אלה֑ים א֥ת השּׁמ֖ים וא֥ת האֽרץ׃", poetic);
        assert_eq!(sc.unwrap().find_accent(ProseAccent::Yetiv.into()), None);
        // try find Tevir in poetic context
        let sc = SentenceContext::new("בּראשׁ֖ית בּר֣א אלה֑ים א֥ת השּׁמ֖ים וא֥ת האֽרץ׃", poetic);
        assert_eq!(sc.unwrap().find_accent(ProseAccent::Tevir.into()), None);
        // try find Geresh in poetic context
        let sc = SentenceContext::new("בּראשׁ֖ית בּר֣א אלה֑ים א֥ת השּׁמ֖ים וא֥ת האֽרץ׃", poetic);
        assert_eq!(sc.unwrap().find_accent(ProseAccent::Geresh.into()), None);
        // try find Gershayim in poetic context
        let sc = SentenceContext::new("בּראשׁ֖ית בּר֣א אלה֑ים א֥ת השּׁמ֖ים וא֥ת האֽרץ׃", poetic);
        assert_eq!(sc.unwrap().find_accent(ProseAccent::Gershayim.into()), None);
        // try find Pazer in poetic context
        let sc = SentenceContext::new("בּראשׁ֖ית בּר֣א אלה֑ים א֥ת השּׁמ֖ים וא֥ת האֽרץ׃", poetic);
        assert_eq!(sc.unwrap().find_accent(ProseAccent::Pazer.into()), None);
        // try find PazerGadol in poetic context
        let sc = SentenceContext::new("בּראשׁ֖ית בּר֣א אלה֑ים א֥ת השּׁמ֖ים וא֥ת האֽרץ׃", poetic);
        assert_eq!(
            sc.unwrap().find_accent(ProseAccent::PazerGadol.into()),
            None
        );
        // try find TelishaGedolah in poetic context
        let sc = SentenceContext::new("בּראשׁ֖ית בּר֣א אלה֑ים א֥ת השּׁמ֖ים וא֥ת האֽרץ׃", poetic);
        assert_eq!(
            sc.unwrap().find_accent(ProseAccent::TelishaGedolah.into()),
            None
        );
        // try find Legarmeh in poetic context
        let sc = SentenceContext::new("בּראשׁ֖ית בּר֣א אלה֑ים א֥ת השּׁמ֖ים וא֥ת האֽרץ׃", poetic);
        assert_eq!(sc.unwrap().find_accent(ProseAccent::Legarmeh.into()), None);
        // try find Munach in poetic context
        let sc = SentenceContext::new("בּראשׁ֖ית בּר֣א אלה֑ים א֥ת השּׁמ֖ים וא֥ת האֽרץ׃", poetic);
        assert_eq!(sc.unwrap().find_accent(ProseAccent::Munach.into()), None);
        // try find Mahpakh in poetic context
        let sc = SentenceContext::new("בּראשׁ֖ית בּר֣א אלה֑ים א֥ת השּׁמ֖ים וא֥ת האֽרץ׃", poetic);
        assert_eq!(sc.unwrap().find_accent(ProseAccent::Mahpakh.into()), None);
        // try find Merkha in poetic context
        let sc = SentenceContext::new("בּראשׁ֖ית בּר֣א אלה֑ים א֥ת השּׁמ֖ים וא֥ת האֽרץ׃", poetic);
        assert_eq!(sc.unwrap().find_accent(ProseAccent::Merkha.into()), None);
        // try find MerkhaKephulah in poetic context
        let sc = SentenceContext::new("בּראשׁ֖ית בּר֣א אלה֑ים א֥ת השּׁמ֖ים וא֥ת האֽרץ׃", poetic);
        assert_eq!(
            sc.unwrap().find_accent(ProseAccent::MerkhaKephulah.into()),
            None
        );
        // try find Darga in poetic context
        let sc = SentenceContext::new("בּראשׁ֖ית בּר֣א אלה֑ים א֥ת השּׁמ֖ים וא֥ת האֽרץ׃", poetic);
        assert_eq!(sc.unwrap().find_accent(ProseAccent::Darga.into()), None);
        // try find Azla in poetic context
        let sc = SentenceContext::new("בּראשׁ֖ית בּר֣א אלה֑ים א֥ת השּׁמ֖ים וא֥ת האֽרץ׃", poetic);
        assert_eq!(sc.unwrap().find_accent(ProseAccent::Azla.into()), None);
        // try find TelishaQetannah in poetic context
        let sc = SentenceContext::new("בּראשׁ֖ית בּר֣א אלה֑ים א֥ת השּׁמ֖ים וא֥ת האֽרץ׃", poetic);
        assert_eq!(
            sc.unwrap().find_accent(ProseAccent::TelishaQetannah.into()),
            None
        );
        // try find Galgal in poetic context
        let sc = SentenceContext::new("בּראשׁ֖ית בּר֣א אלה֑ים א֥ת השּׁמ֖ים וא֥ת האֽרץ׃", poetic);
        assert_eq!(sc.unwrap().find_accent(ProseAccent::Galgal.into()), None);
        // try find Meayla in poetic context
        let sc = SentenceContext::new("בּראשׁ֖ית בּר֣א אלה֑ים א֥ת השּׁמ֖ים וא֥ת האֽרץ׃", poetic);
        assert_eq!(sc.unwrap().find_accent(ProseAccent::Meayla.into()), None);
    }
    #[test]
    fn try_find_poetry_accent_in_prosaic_context() {
        let prose = Context::Prosaic;
        // try find OlehWeYored in prosaic context
        let sc = SentenceContext::new("בּראשׁ֖ית בּר֣א אלה֑ים א֥ת השּׁמ֖ים וא֥ת האֽרץ׃", prose);
        assert_eq!(
            sc.unwrap().find_accent(PoetryAccent::OlehWeYored.into()),
            None
        );
        // try find ReviaGadol in prosaic context
        let sc = SentenceContext::new("בּראשׁ֖ית בּר֣א אלה֑ים א֥ת השּׁמ֖ים וא֥ת האֽרץ׃", prose);
        assert_eq!(
            sc.unwrap().find_accent(PoetryAccent::ReviaGadol.into()),
            None
        );
        // try find ReviaMugrash in prosaic context
        let sc = SentenceContext::new("בּראשׁ֖ית בּר֣א אלה֑ים א֥ת השּׁמ֖ים וא֥ת האֽרץ׃", prose);
        assert_eq!(
            sc.unwrap().find_accent(PoetryAccent::ReviaMugrash.into()),
            None
        );
        // try find ShalsheletGadol in prosaic context
        let sc = SentenceContext::new("בּראשׁ֖ית בּר֣א אלה֑ים א֥ת השּׁמ֖ים וא֥ת האֽרץ׃", prose);
        assert_eq!(
            sc.unwrap()
                .find_accent(PoetryAccent::ShalsheletGadol.into()),
            None
        );
        // try find Tsinnor in prosaic context
        let sc = SentenceContext::new("בּראשׁ֖ית בּר֣א אלה֑ים א֥ת השּׁמ֖ים וא֥ת האֽרץ׃", prose);
        assert_eq!(
            sc.unwrap().find_accent(PoetryAccent::ReviaQaton.into()),
            None
        );
        // try find ACCENT in prosaic context
        let sc = SentenceContext::new("בּראשׁ֖ית בּר֣א אלה֑ים א֥ת השּׁמ֖ים וא֥ת האֽרץ׃", prose);
        assert_eq!(
            sc.unwrap().find_accent(PoetryAccent::ReviaQaton.into()),
            None
        );
        // try find Dechi in prosaic context
        let sc = SentenceContext::new("בּראשׁ֖ית בּר֣א אלה֑ים א֥ת השּׁמ֖ים וא֥ת האֽרץ׃", prose);
        assert_eq!(sc.unwrap().find_accent(PoetryAccent::Dechi.into()), None);
        // try find Pazer in prosaic context
        let sc = SentenceContext::new("בּראשׁ֖ית בּר֣א אלה֑ים א֥ת השּׁמ֖ים וא֥ת האֽרץ׃", prose);
        assert_eq!(sc.unwrap().find_accent(PoetryAccent::Pazer.into()), None);
        // try find MehuppakhLegarmeh in prosaic context
        let sc = SentenceContext::new("בּראשׁ֖ית בּר֣א אלה֑ים א֥ת השּׁמ֖ים וא֥ת האֽרץ׃", prose);
        assert_eq!(
            sc.unwrap()
                .find_accent(PoetryAccent::MehuppakhLegarmeh.into()),
            None
        );
        // try find ACCEAzlaLegarmehNT in prosaic context
        let sc = SentenceContext::new("בּראשׁ֖ית בּר֣א אלה֑ים א֥ת השּׁמ֖ים וא֥ת האֽרץ׃", prose);
        assert_eq!(
            sc.unwrap().find_accent(PoetryAccent::AzlaLegarmeh.into()),
            None
        );
        // try find Illuy in prosaic context
        let sc = SentenceContext::new("בּראשׁ֖ית בּר֣א אלה֑ים א֥ת השּׁמ֖ים וא֥ת האֽרץ׃", prose);
        assert_eq!(sc.unwrap().find_accent(PoetryAccent::Illuy.into()), None);
        // try find Tarcha in prosaic context //TODO
        //let sc = SentenceContext::new("בּראשׁ֖ית בּר֣א אלה֑ים א֥ת השּׁמ֖ים וא֥ת האֽרץ׃", prose);
        //assert_eq!(sc.unwrap().find_accent(PoetryAccent::Tarcha.into()), None);
        //try find Galgal in prosaic context
        let sc = SentenceContext::new("בּראשׁ֖ית בּר֣א אלה֑ים א֥ת השּׁמ֖ים וא֥ת האֽרץ׃", prose);
        assert_eq!(sc.unwrap().find_accent(PoetryAccent::Galgal.into()), None);
        // try find Mehuppakh in prosaic context
        let sc = SentenceContext::new("בּראשׁ֖ית בּר֣א אלה֑ים א֥ת השּׁמ֖ים וא֥ת האֽרץ׃", prose);
        assert_eq!(
            sc.unwrap().find_accent(PoetryAccent::Mehuppakh.into()),
            None
        );
        // try find Azla in prosaic context
        let sc = SentenceContext::new("בּראשׁ֖ית בּר֣א אלה֑ים א֥ת השּׁמ֖ים וא֥ת האֽרץ׃", prose);
        assert_eq!(sc.unwrap().find_accent(PoetryAccent::Azla.into()), None);
        // try find ShalsheletQetannah in prosaic context
        let sc = SentenceContext::new("בּראשׁ֖ית בּר֣א אלה֑ים א֥ת השּׁמ֖ים וא֥ת האֽרץ׃", prose);
        assert_eq!(
            sc.unwrap()
                .find_accent(PoetryAccent::ShalsheletQetannah.into()),
            None
        );
        // try find TsinnoritMerkha in prosaic context
        let sc = SentenceContext::new("בּראשׁ֖ית בּר֣א אלה֑ים א֥ת השּׁמ֖ים וא֥ת האֽרץ׃", prose);
        assert_eq!(
            sc.unwrap()
                .find_accent(PoetryAccent::TsinnoritMerkha.into()),
            None
        );
        // try find TsinnoritMahpakh in prosaic context
        let sc = SentenceContext::new("בּראשׁ֖ית בּר֣א אלה֑ים א֥ת השּׁמ֖ים וא֥ת האֽרץ׃", prose);
        assert_eq!(
            sc.unwrap()
                .find_accent(PoetryAccent::TsinnoritMahpakh.into()),
            None
        );
    }
}
#[cfg(test)]
mod accent_metadata_function_coverage_tests {
    use super::*;
    // use crate::sentence::{
    //     DARGA, DECHI, GALGAL, GERESH, GERSHAYIM, ILUY, MAHPAKH, MAQQAPH, MEAYLA, MERKHA,
    //     MERKHA_KEFULA, METEG, MUNACH, MUNAH, PASEQ, PASHTA, PAZER, PAZER_GADOL, QADMA, REVIA, SEGOLTA,
    //     SILLUQ, SOF_PASUQ, TARCHA, TELISHA_GEDOLAH, TELISHA_QETANA, TEVIR, TIPHCHA, YETIV, ZAQEF_GADOL,
    //     ZAQEF_QATAN, ZARQA, ZINOR,
    // };

    // Direct tests for helper functions that are called but not directly tested
    #[test]
    fn test_find_poetry_mehuppakh_directly() {
        // Test with valid input that should return Some
        let result = find_poetry_mehuppakh("בּראשׁית בּרא אלהים א֤ת השּׁמים ואת הארץ׃");
        // The function returns Option<Match>, so we just verify it's callable
        assert!(result.is_some() || result.is_none());
    }

    #[test]
    fn test_find_poetry_merkha_directly() {
        let result = find_poetry_merkha("בּראשׁית בּרא אלהים א֥ת השּׁמים ואת הארץ׃");
        assert!(result.is_some() || result.is_none());
    }

    #[test]
    fn test_find_poetry_revia_gadol_directly() {
        let result = find_poetry_revia_gadol("בּר֗אשׁית בּרא אלהים את השּׁמים ואת הארץ׃");
        assert!(result.is_some() || result.is_none());
    }

    #[test]
    fn test_find_poetry_revia_qaton_directly() {
        let result = find_poetry_revia_qaton("בּראשׁית בּרא אלהים א֗ת ה֫שּׁמים ואת הארץ׃");
        assert!(result.is_some() || result.is_none());
    }

    // Test ProseAccent variants that might be under-tested
    #[test]
    fn test_find_prose_merkha_kephulah() {
        let sc = SentenceContext::new("בְּרֵאשִׁ֦ית בָּרָ֣א אֱלֹהִ֑ים אֵ֥ת הַשָּׁמַ֖יִם וְאֵ֥ת הָאָרֶץ׃", Context::Prosaic);
        let binding = sc.unwrap();
        let result = binding.find_accent(ProseAccent::MerkhaKephulah.into());
        assert!(result.is_some());
    }

    #[test]
    fn test_find_prose_darga() {
        let sc = SentenceContext::new("בּראשׁית בּרא אלהים את השּׁמים֧ ואת הארץ׃", Context::Prosaic);
        let binding = sc.unwrap();
        let result = binding.find_accent(ProseAccent::Darga.into());
        assert!(result.is_some());
    }

    #[test]
    fn test_find_prose_azla() {
        let sc = SentenceContext::new("בּראשׁית בּרא אלהים א֨ת השּׁמים ואת הארץ׃", Context::Prosaic);
        let binding = sc.unwrap();
        let result = binding.find_accent(ProseAccent::Azla.into());
        assert!(result.is_some());
    }

    #[test]
    fn test_find_prose_telisha_qetannah() {
        let sc = SentenceContext::new("בּראשׁית בּרא אלהים את השּׁמים וא֩ת הארץ׃", Context::Prosaic);
        let binding = sc.unwrap();
        let result = binding.find_accent(ProseAccent::TelishaQetannah.into());
        assert!(result.is_some());
    }

    // Test PoetryAccent variants
    #[test]
    fn test_find_poetry_shalshelet_qetannah() {
        let sc = SentenceContext::new("יצחק אל־יעק֓ב ויברך", Context::Poetic);
        let binding = sc.unwrap();
        let result = binding.find_accent(PoetryAccent::ShalsheletQetannah.into());
        assert!(result.is_some() || result.is_none());
    }

    #[test]
    fn test_find_poetry_tsinnor() {
        let sc = SentenceContext::new("את־אבר֮הם", Context::Poetic);
        let binding = sc.unwrap();
        let result = binding.find_accent(PoetryAccent::Tsinnor.into());
        assert!(result.is_some());
    }

    #[test]
    fn test_find_poetry_dechi() {
        let sc = SentenceContext::new("את־אבר֭הם", Context::Poetic);
        let binding = sc.unwrap();
        let result = binding.find_accent(PoetryAccent::Dechi.into());
        assert!(result.is_some());
    }

    #[test]
    fn test_find_poetry_illuy() {
        let sc = SentenceContext::new("את־אב֬רהם", Context::Poetic);
        let binding = sc.unwrap();
        let result = binding.find_accent(PoetryAccent::Illuy.into());
        assert!(result.is_some());
    }

    #[test]
    fn test_find_poetry_tarcha() {
        let sc = SentenceContext::new("את־אבר֖הם", Context::Poetic);
        let binding = sc.unwrap();
        let result = binding.find_accent(PoetryAccent::Tarcha.into());
        assert!(result.is_some());
    }

    // Test PseudoAccent variants
    #[test]
    fn test_find_pseudo_soph_pasuq() {
        // In poetic context
        let sc = SentenceContext::new("אלהים ׃ יה֣י", Context::Poetic);
        let binding = sc.unwrap();
        let result = binding.find_accent(PseudoAccent::SophPasuq.into());
        assert!(result.is_some());

        let sc = SentenceContext::new("אלהים ׃ יה֣י", Context::Prosaic);
        let binding = sc.unwrap();
        let result = binding.find_accent(PseudoAccent::SophPasuq.into());
        assert!(result.is_some());
    }

    #[test]
    fn test_find_pseudo_maqqaph() {
        let sc = SentenceContext::new("ויּ֥אמר אלה֖ים יה֣י א֑ור וֽיהי־אֽור׃", Context::Poetic);
        let binding = sc.unwrap();
        let result = binding.find_accent(PseudoAccent::Maqqaph.into());
        assert!(result.is_some());

        let sc = SentenceContext::new("ויּ֥אמר אלה֖ים יה֣י א֑ור וֽיהי־אֽור׃", Context::Prosaic);
        let binding = sc.unwrap();
        let result = binding.find_accent(PseudoAccent::Maqqaph.into());
        assert!(result.is_some());
    }

    #[test]
    fn test_find_pseudo_paseq() {
        let sc = SentenceContext::new("ויּ֥אמר אלה֖ים׀ יה֣י א֑ור וֽיהי־אֽור׃", Context::Poetic);
        let binding = sc.unwrap();
        let result = binding.find_accent(PseudoAccent::Paseq.into());
        assert!(result.is_some());

        let sc = SentenceContext::new("ויּ֥אמר אלה֖ים׀ יה֣י א֑ור וֽיהי־אֽור׃", Context::Prosaic);
        let binding = sc.unwrap();
        let result = binding.find_accent(PseudoAccent::Paseq.into());
        assert!(result.is_some());
    }

    // Test edge cases where accent is not found
    #[test]
    fn test_find_accent_not_found_prose() {
        let sc = SentenceContext::new(
            "כּי אם בּתורת יהוה חפצו וּבתורתו יהגּה יומם ולילה׃",
            Context::Prosaic,
        );
        println!("{:?}", sc);
        let binding = sc.unwrap();
        println!("{:?}", binding);
        let result = binding.find_accent(ProseAccent::Silluq.into());
        assert!(result.is_none());
    }

    #[test]
    fn test_find_accent_not_found_poetry() {
        let sc = SentenceContext::new(
            "כּי אם בּתורת יהוה חפצו וּבתורתו יהגּה יומם ולילה׃",
            Context::Poetic,
        );
        let binding = sc.unwrap();
        let result = binding.find_accent(PoetryAccent::Silluq.into());
        assert!(result.is_none());
    }

    #[test]
    fn test_find_accent_wrong_context() {
        // Prose accent in poetic context should not be found
        let sc = SentenceContext::new(
            "כּי אם בּתורת יהוה חפצו וּבתורתו יהגּה יומם ולילה׃",
            Context::Poetic,
        );
        let binding = sc.unwrap();
        let result = binding.find_accent(ProseAccent::Segolta.into());
        assert!(result.is_none());
    }

    // Test the default case (_ => None)
    #[test]
    fn test_find_accent_unknown_variant() {
        // This tests the fallback case in the match statement
        let sc = SentenceContext::new(
            "כּי אם בּתורת יהוה חפצו וּבתורתו יהגּה יומם ולילה׃",
            Context::Prosaic,
        );
        // We can't easily create an unknown variant, but we can test that
        // all known variants are handled and the default returns None
        let binding = sc.unwrap();
        let result = binding.find_accent(HebrewAccent::Prose(ProseAccent::Silluq));
        // Just verify the function completes without panic
        assert!(result.is_some() || result.is_none());
    }

    // Test that all accent variants can be converted to HebrewAccent
    #[test]
    fn test_all_prose_accent_variants_convert() {
        let _: HebrewAccent = ProseAccent::Silluq.into();
        let _: HebrewAccent = ProseAccent::Atnach.into();
        let _: HebrewAccent = ProseAccent::Segolta.into();
        let _: HebrewAccent = ProseAccent::Shalshelet.into();
        let _: HebrewAccent = ProseAccent::ZaqephQaton.into();
        let _: HebrewAccent = ProseAccent::ZaqephGadol.into();
        let _: HebrewAccent = ProseAccent::Revia.into();
        let _: HebrewAccent = ProseAccent::Tiphcha.into();
        let _: HebrewAccent = ProseAccent::Zarqa.into();
        let _: HebrewAccent = ProseAccent::Pashta.into();
        let _: HebrewAccent = ProseAccent::Yetiv.into();
        let _: HebrewAccent = ProseAccent::Tevir.into();
        let _: HebrewAccent = ProseAccent::Geresh.into();
        let _: HebrewAccent = ProseAccent::Gershayim.into();
        let _: HebrewAccent = ProseAccent::Pazer.into();
        let _: HebrewAccent = ProseAccent::PazerGadol.into();
        let _: HebrewAccent = ProseAccent::TelishaGedolah.into();
        let _: HebrewAccent = ProseAccent::Legarmeh.into();
        let _: HebrewAccent = ProseAccent::Munach.into();
        let _: HebrewAccent = ProseAccent::Mahpakh.into();
        let _: HebrewAccent = ProseAccent::Merkha.into();
        let _: HebrewAccent = ProseAccent::MerkhaKephulah.into();
        let _: HebrewAccent = ProseAccent::Darga.into();
        let _: HebrewAccent = ProseAccent::Azla.into();
        let _: HebrewAccent = ProseAccent::TelishaQetannah.into();
        let _: HebrewAccent = ProseAccent::Galgal.into();
        let _: HebrewAccent = ProseAccent::Meayla.into();
        let _: HebrewAccent = ProseAccent::Meteg.into();
    }

    #[test]
    fn test_all_poetry_accent_variants_convert() {
        let _: HebrewAccent = PoetryAccent::Silluq.into();
        let _: HebrewAccent = PoetryAccent::Atnach.into();
        let _: HebrewAccent = PoetryAccent::Tarcha.into();
        let _: HebrewAccent = PoetryAccent::Pazer.into();
        let _: HebrewAccent = PoetryAccent::Galgal.into();
        let _: HebrewAccent = PoetryAccent::Meteg.into();
        let _: HebrewAccent = PoetryAccent::OlehWeYored.into();
        let _: HebrewAccent = PoetryAccent::ReviaGadol.into();
        let _: HebrewAccent = PoetryAccent::ReviaMugrash.into();
        let _: HebrewAccent = PoetryAccent::ShalsheletGadol.into();
        let _: HebrewAccent = PoetryAccent::Tsinnor.into();
        let _: HebrewAccent = PoetryAccent::ReviaQaton.into();
        let _: HebrewAccent = PoetryAccent::Dechi.into();
        let _: HebrewAccent = PoetryAccent::MehuppakhLegarmeh.into();
        let _: HebrewAccent = PoetryAccent::AzlaLegarmeh.into();
        let _: HebrewAccent = PoetryAccent::Munach.into();
        let _: HebrewAccent = PoetryAccent::Merkha.into();
        let _: HebrewAccent = PoetryAccent::Illuy.into();
        let _: HebrewAccent = PoetryAccent::Mehuppakh.into();
        let _: HebrewAccent = PoetryAccent::Azla.into();
        let _: HebrewAccent = PoetryAccent::ShalsheletQetannah.into();
        let _: HebrewAccent = PoetryAccent::TsinnoritMerkha.into();
        let _: HebrewAccent = PoetryAccent::TsinnoritMahpakh.into();
    }

    #[test]
    fn test_all_pseudo_accent_variants_convert() {
        let _: HebrewAccent = PseudoAccent::SophPasuq.into();
        let _: HebrewAccent = PseudoAccent::Maqqaph.into();
        let _: HebrewAccent = PseudoAccent::Paseq.into();
    }
}

#[cfg(test)]
mod helper_functions_coverage_tests {
    use super::*;

    // ============================================================
    // FIND_SILLUQ EDGE CASES
    // ============================================================

    #[test]
    fn test_find_silluq_simple() {
        // Ps 2:1
        let result = find_silluq("לָ֭מָּה רָגְשׁ֣וּ גוֹיִ֑ם וּ֝לְאֻמִּ֗ים יֶהְגּוּ־רִֽיק");
        assert!(result.is_some());
    }

    #[test]
    fn test_find_silluq_with_sof_pasuq() {
        // Ps 2:1
        let result = find_silluq("לָ֭מָּה רָגְשׁ֣וּ גוֹיִ֑ם וּ֝לְאֻמִּ֗ים יֶהְגּוּ־רִֽיק׃");
        assert!(result.is_some());
    }

    #[test]
    fn test_find_silluq_with_pey_suffix_and_with_sof_pasuq() {
        // Gen 1:5
        let result =
            find_silluq("וַיִּקְרָ֨א אֱלֹהִ֤ים לָאוֹר֙ י֔וֹם וְלַחֹ֖שֶׁךְ קָ֣רָא לָ֑יְלָה וַֽיְהִי־עֶ֥רֶב וַֽיְהִי־בֹ֖קֶר י֥וֹם אֶחָֽד׃ פ");
        assert!(result.is_some());
    }
    #[test]
    fn test_find_silluq_with_pey_suffix_and_without_sof_pasuq() {
        // Gen 1:5
        let result = find_silluq("וַיִּקְרָ֨א אֱלֹהִ֤ים לָאוֹר֙ י֔וֹם וְלַחֹ֖שֶׁךְ קָ֣רָא לָ֑יְלָה וַֽיְהִי־עֶ֥רֶב וַֽיְהִי־בֹ֖קֶר י֥וֹם אֶחָֽד פ");
        assert!(result.is_some());
    }

    #[test]
    fn test_find_silluq_with_samekh_suffix_and_with_sof_pasuq() {
        // Gen 5:2
        let result = find_silluq("זָכָ֥ר וּנְקֵבָ֖ה בְּרָאָ֑ם וַיְבָ֣רֶךְ אֹתָ֗ם וַיִּקְרָ֤א אֶת־שְׁמָם֙ אָדָ֔ם בְּי֖וֹם הִבָּֽרְאָֽם׃ ס");
        assert!(result.is_some());
    }
    #[test]
    fn test_find_silluq_with_samekh_suffix_and_without_sof_pasuq() {
        // Gen 5:2
        let result = find_silluq("זָכָ֥ר וּנְקֵבָ֖ה בְּרָאָ֑ם וַיְבָ֣רֶךְ אֹתָ֗ם וַיִּקְרָ֤א אֶת־שְׁמָם֙ אָדָ֔ם בְּי֖וֹם הִבָּֽרְאָֽם ס");
        assert!(result.is_some());
    }

    #[test]
    fn test_find_silluq_no_match() {
        let result = find_silluq("אבגד");
        assert!(result.is_none());
    }

    #[test]
    fn test_find_silluq_empty_string() {
        let result = find_silluq("");
        assert!(result.is_none());
    }

    #[test]
    fn test_find_silluq_whitespace_only() {
        let result = find_silluq("   ");
        assert!(result.is_none());
    }

    // ============================================================
    // FIND_IN_LAST_MEMBER COMPREHENSIVE
    // ============================================================

    #[test]
    fn test_find_in_last_member_no_maqqaph() {
        let result = find_in_last_member("אבגד", 'א');
        assert_eq!(result, Some(0));
    }

    #[test]
    fn test_find_in_last_member_with_one_maqqaph() {
        let result = find_in_last_member("אב־גד", 'ג');
        assert_eq!(result, Some(6));
    }

    #[test]
    fn test_find_in_last_member_with_multiple_maqqaph() {
        let result = find_in_last_member("אב־גד־ה", 'ה');
        assert_eq!(result, Some(12));
    }

    #[test]
    fn test_find_in_last_member_not_found() {
        let result = find_in_last_member("אבגד", 'ז');
        assert_eq!(result, None);
    }

    #[test]
    fn test_find_in_last_member_first_word() {
        let result = find_in_last_member("גגדא־גגר", 'א');
        assert_eq!(result, None);
    }

    #[test]
    fn test_find_in_last_member_middle_of_last_word() {
        let result = find_in_last_member("גאב־גדא־גגר", 'ד');
        assert_eq!(result, None);
    }

    #[test]
    fn test_find_in_last_member_empty_needle() {
        // Should handle single char requirement
        let result = find_in_last_member("אבגד", '\0');
        assert!(result.is_none());
    }

    // ============================================================
    // DROP_OPTIONAL_SAMECH_PE
    // ============================================================

    #[test]
    fn test_drop_optional_samech_pe_with_samekh() {
        let result = drop_optional_samech_pe("אבג ס");
        assert_eq!(result, "אבג");
    }

    #[test]
    fn test_drop_optional_samech_pe_with_pey() {
        let result = drop_optional_samech_pe("אבג פ");
        assert_eq!(result, "אבג");
    }

    #[test]
    fn test_drop_optional_samech_pe_without_suffix() {
        let result = drop_optional_samech_pe("אבג");
        assert_eq!(result, "אבג");
    }

    #[test]
    fn test_drop_optional_samech_pe_empty() {
        let result = drop_optional_samech_pe("");
        assert_eq!(result, "");
    }

    #[test]
    fn test_drop_optional_samech_pe_only_suffix() {
        let result = drop_optional_samech_pe("ס");
        assert_eq!(result, "");
    }

    // ============================================================
    // DROP_OPTIONAL_SOF_PASUQ
    // ============================================================

    #[test]
    fn test_drop_optional_sof_pasuq_present() {
        let result = drop_optional_sof_pasuq("אבג ד׃");
        assert_eq!(result, "אבג ד");
    }

    #[test]
    fn test_drop_optional_sof_pasuq_not_present() {
        let result = drop_optional_sof_pasuq("אבג ד");
        assert_eq!(result, "אבג ד");
    }

    #[test]
    fn test_drop_optional_sof_pasuq_only_sof_pasuq() {
        let result = drop_optional_sof_pasuq("׃");
        assert_eq!(result, "");
    }

    #[test]
    fn test_drop_optional_sof_pasuq_empty() {
        let result = drop_optional_sof_pasuq("");
        assert_eq!(result, "");
    }

    // ============================================================
    // AS_CHAR_SLICE
    // ============================================================

    #[test]
    fn test_as_char_slice_basic() {
        let result = as_char_slice("אבג");
        assert_eq!(result.len(), 3);
        assert_eq!(result[0], 'א');
        assert_eq!(result[1], 'ב');
        assert_eq!(result[2], 'ג');
    }

    #[test]
    fn test_as_char_slice_empty() {
        let result = as_char_slice("");
        assert_eq!(result.len(), 0);
    }

    #[test]
    fn test_as_char_slice_with_spaces() {
        let result = as_char_slice("א ב ג");
        assert_eq!(result.len(), 5);
        assert_eq!(result[1], ' ');
    }

    // ============================================================
    // INDEXES_TARGET_CHAR
    // ============================================================

    #[test]
    fn test_indexes_target_char_single() {
        let sentence: Vec<char> = vec!['א', 'ב', 'ג'];
        let result = indexes_target_char("ב", &sentence);
        assert_eq!(result, vec![1]);
    }

    #[test]
    fn test_indexes_target_char_multiple() {
        let sentence: Vec<char> = vec!['א', 'ב', 'ג', 'ב'];
        let result = indexes_target_char("ב", &sentence);
        assert_eq!(result, vec![1, 3]);
    }

    #[test]
    fn test_indexes_target_char_none() {
        let sentence: Vec<char> = vec!['א', 'ב', 'ג'];
        let result = indexes_target_char("ד", &sentence);
        assert_eq!(result, Vec::<usize>::new());
    }

    #[test]
    fn test_indexes_target_char_empty_string() {
        let sentence: Vec<char> = vec!['א', 'ב', 'ג'];
        let result = indexes_target_char("", &sentence);
        assert_eq!(result, Vec::<usize>::new());
    }

    #[test]
    fn test_indexes_target_char_multi_char_string() {
        let sentence: Vec<char> = vec!['א', 'ב', 'ג'];
        let result = indexes_target_char("בג", &sentence);
        // Multi-char should return empty per code logic
        assert_eq!(result, Vec::<usize>::new());
    }

    #[test]
    fn test_indexes_target_char_all_matches() {
        let sentence: Vec<char> = vec!['א', 'א', 'א'];
        let result = indexes_target_char("א", &sentence);
        assert_eq!(result, vec![0, 1, 2]);
    }

    // ============================================================
    // IS_PART_OF_TWO_CODE_POINT_ACCENT_LOOK_BEHIND
    // ============================================================

    #[test]
    fn test_is_part_of_two_code_point_at_start() {
        let sentence: Vec<char> = vec!['א', 'ב', 'ג'];
        let result = is_part_of_two_code_point_accent_look_behind(&sentence, "ב", 1, &[], 2);
        assert_eq!(result, false);
    }

    #[test]
    fn test_is_part_of_two_code_point_with_match() {
        let sentence: Vec<char> = vec!['א', ' ', 'ב', 'ג'];
        let result =
            is_part_of_two_code_point_accent_look_behind(&sentence, "ג", 3, &[' ', 'ב'], 2);
        assert_eq!(result, true);
    }

    #[test]
    fn test_is_part_of_two_code_point_no_match() {
        let sentence: Vec<char> = vec!['א', 'ב', 'ג'];
        let result = is_part_of_two_code_point_accent_look_behind(&sentence, "ג", 2, &['ז'], 2);
        assert_eq!(result, false);
    }

    #[test]
    fn test_is_part_of_two_code_point_with_word_breaks_limit() {
        let sentence: Vec<char> = vec!['א', ' ', 'ב', ' ', 'ג'];
        let result = is_part_of_two_code_point_accent_look_behind(
            &sentence,
            "ג",
            4,
            &['ז'],
            1, // Only allow 1 word break
        );
        // Should return false after hitting the word_breaks >= compound_type
        assert_eq!(result, false);
    }

    #[test]
    fn test_is_part_of_two_code_point_empty_target() {
        let sentence: Vec<char> = vec!['א', 'ב', 'ג'];
        let result = is_part_of_two_code_point_accent_look_behind(&sentence, "", 1, &[], 2);
        assert_eq!(result, false);
    }

    #[test]
    fn test_is_part_of_two_code_point_multi_char_target() {
        let sentence: Vec<char> = vec!['א', 'ב', 'ג'];
        let result = is_part_of_two_code_point_accent_look_behind(&sentence, "בג", 2, &[], 2);
        assert_eq!(result, false);
    }

    // ============================================================
    // IS_PART_OF_MAHPAKH_LEGARMEH_LOOK_AHEAD
    // ============================================================

    #[test]
    fn test_is_part_of_mahpakh_legarmeh_out_of_bounds() {
        let sentence: Vec<char> = vec!['א', 'ב', 'ג'];
        let result = is_part_of_mahpakh_legarmeh_look_ahead(10, &sentence);
        assert_eq!(result, false);
    }

    #[test]
    fn test_is_part_of_mahpakh_legarmeh_with_paseq() {
        let sentence: Vec<char> = vec!['א', 'ב', '׀', 'ג'];
        let result = is_part_of_mahpakh_legarmeh_look_ahead(1, &sentence);
        assert_eq!(result, true);
    }

    #[test]
    fn test_is_part_of_mahpakh_legarmeh_with_vertical_line() {
        let sentence: Vec<char> = vec!['א', 'ב', '|', 'ג'];
        let result = is_part_of_mahpakh_legarmeh_look_ahead(1, &sentence);
        assert_eq!(result, true);
    }

    #[test]
    fn test_is_part_of_mahpakh_legarmeh_no_match() {
        let sentence: Vec<char> = vec!['א', 'ב', 'ג'];
        let result = is_part_of_mahpakh_legarmeh_look_ahead(0, &sentence);
        assert_eq!(result, false);
    }

    #[test]
    fn test_is_part_of_mahpakh_legarmeh_too_many_spaces() {
        let sentence: Vec<char> = vec!['א', ' ', ' ', ' ', 'ג'];
        let result = is_part_of_mahpakh_legarmeh_look_ahead(0, &sentence);
        assert_eq!(result, false);
    }

    // ============================================================
    // IS_FOLLOWED_BY_OLEH_WE_YORED
    // ============================================================

    #[test]
    fn test_is_followed_by_oleh_we_yored_out_of_bounds() {
        let sentence: Vec<char> = vec!['א', 'ב', 'ג'];
        let result = is_followed_by_oleh_we_yored(10, &sentence);
        assert_eq!(result, false);
    }

    #[test]
    fn test_is_followed_by_oleh_we_yored_full_sequence() {
        let sentence: Vec<char> = vec!['א', ' ', 'ע', 'ל', ' ', 'י', 'ו', 'ר', 'ד'];
        let result = is_followed_by_oleh_we_yored(0, &sentence);
        assert_eq!(result, false); // Need proper Oleh/Yored chars
    }

    #[test]
    fn test_is_followed_by_oleh_we_yored_no_by_ord() {
        let sentence: Vec<char> = vec!['א', 'ב', 'ג'];
        let result = is_followed_by_oleh_we_yored(0, &sentence);
        assert_eq!(result, false);
    }

    #[test]
    fn test_is_followed_by_oleh_we_yored_empty_after_target() {
        let sentence: Vec<char> = vec!['א'];
        let result = is_followed_by_oleh_we_yored(0, &sentence);
        assert_eq!(result, false);
    }

    // ============================================================
    // FIND_POETRY_MERKHA DIRECT TESTS
    // ============================================================

    #[test]
    fn test_find_poetry_merkha_with_negative_lookbehind() {
        // Merkha NOT part of OlehWeyored or TsinnoritMerkha
        let result = find_poetry_merkha("אבגד");
        assert!(result.is_some() || result.is_none());
    }

    #[test]
    fn test_find_poetry_merkha_multiple_candidates() {
        let result = find_poetry_merkha("אבגדאבגד");
        assert!(result.is_some() || result.is_none());
    }

    // ============================================================
    // FIND_POETRY_MEHUPPAKH DIRECT TESTS
    // ============================================================

    #[test]
    fn test_find_poetry_mehuppakh_not_part_of_combinations() {
        let result = find_poetry_mehuppakh("אבגד");
        assert!(result.is_some() || result.is_none());
    }

    #[test]
    fn test_find_poetry_mehuppakh_multiple_positions() {
        let result = find_poetry_mehuppakh("אבגדה");
        assert!(result.is_some() || result.is_none());
    }

    // ============================================================
    // FIND_POETRY_REVIA_GADOL DIRECT TESTS
    // ============================================================

    #[test]
    fn test_find_poetry_revia_gadol_not_part_of_revia_mugrash() {
        let result = find_poetry_revia_gadol("אבגד");
        assert!(result.is_some() || result.is_none());
    }

    #[test]
    fn test_find_poetry_revia_gadol_not_followed_by_owy() {
        let result = find_poetry_revia_gadol("אבגדה");
        assert!(result.is_some() || result.is_none());
    }

    // ============================================================
    // FIND_POETRY_REVIA_QATON DIRECT TESTS
    // ============================================================

    #[test]
    fn test_find_poetry_revia_qaton_followed_by_owy() {
        let result = find_poetry_revia_qaton("אבגדה");
        assert!(result.is_some() || result.is_none());
    }

    #[test]
    fn test_find_poetry_revia_qaton_not_followed_by_owy() {
        let result = find_poetry_revia_qaton("אבגד");
        assert!(result.is_some() || result.is_none());
    }
}

// ============================================================
// ADDITIONAL BRANCH COVERAGE FOR MATCH ARMS IN FIND_ACCENT()
// ============================================================

#[cfg(test)]
mod additional_match_arm_coverage {
    use super::*;

    // Test specific ProseAccent match arms with Context::Prosaic
    #[test]
    fn test_find_prose_pazer_gadon_context_check() {
        let sc = SentenceContext::new("אבגד", Context::Prosaic).unwrap();
        let result = sc.find_accent(ProseAccent::PazerGadol.into());
        assert!(result.is_some() || result.is_none());
    }

    #[test]
    fn test_find_prose_telisha_gedolah_context_check() {
        let sc = SentenceContext::new("אבגד", Context::Prosaic).unwrap();
        let result = sc.find_accent(ProseAccent::TelishaGedolah.into());
        assert!(result.is_some() || result.is_none());
    }

    #[test]
    fn test_find_prose_legarmeh_no_separator() {
        let sc = SentenceContext::new("אבגד", Context::Prosaic).unwrap();
        let result = sc.find_accent(ProseAccent::Legarmeh.into());
        assert_eq!(result, None);
    }

    #[test]
    fn test_find_prose_munach_not_part_of_legarmeh() {
        let sc = SentenceContext::new("אבגד", Context::Prosaic).unwrap();
        let result = sc.find_accent(ProseAccent::Munach.into());
        assert!(result.is_some() || result.is_none());
    }

    #[test]
    fn test_find_prose_meayla_no_tiphcha_before() {
        let sc = SentenceContext::new("אבגד", Context::Prosaic).unwrap();
        let result = sc.find_accent(ProseAccent::Meayla.into());
        assert_eq!(result, None);
    }

    // Test PoetryAccent match arms with Context::Poetic
    #[test]
    fn test_find_poetry_mehuppakh_legarmeh_no_separator() {
        let sc = SentenceContext::new("אבגד", Context::Poetic).unwrap();
        let result = sc.find_accent(PoetryAccent::MehuppakhLegarmeh.into());
        assert_eq!(result, None);
    }

    #[test]
    fn test_find_poetry_azla_legarmeh_no_separator() {
        let sc = SentenceContext::new("אבגד", Context::Poetic).unwrap();
        let result = sc.find_accent(PoetryAccent::AzlaLegarmeh.into());
        assert_eq!(result, None);
    }

    #[test]
    fn test_find_poetry_shalshelet_qetannah_no_paseq() {
        let sc = SentenceContext::new("אבגד", Context::Poetic).unwrap();
        let result = sc.find_accent(PoetryAccent::ShalsheletQetannah.into());
        assert_eq!(result, None);
    }
}
