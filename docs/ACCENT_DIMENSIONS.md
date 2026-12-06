# The phonological and syntactic dimensions of an accent.

This page collects the conceptual background behind
 - [`Accent::kind`](crate::Accent::kind),
 - [`Accent::category`](crate::Accent::category),
 - [`Accent::rank`](crate::Accent::rank) and
 - [`Accent::tier`](crate::Accent::tier).

# Two distinct dimensions

In the Masoretic Text of the Tanakh, each word carries a cantillation mark
(ta'am) that fulfills two roles: most marks identify the word's stressed
syllable (typically the ultima), while simultaneously marking the word's
syntactic function as either conjunctive (connecting) or disjunctive
(pausal).

These are distinct dimensions — one phonological, one grammatical — and
should not be conflated:

- The **phonological** dimension is exposed by
  [`Accent::kind`](crate::Accent::kind) (primary vs. secondary stress).
- The **grammatical** dimension is exposed by
  [`Accent::category`](crate::Accent::category) (disjunctive vs.
  conjunctive).

# Primary vs. secondary accents (Beckman's framework)

The [`AccentKind`](crate::AccentKind) distinction indicates the
(primary versus secondary) stress — phonetic only: the one main ta'am per
word vs. auxiliary marks like meteg/ga'ya.

## Primary accents

- carry the main stress on a word (e.g., silluq, munach, pashta).
- also perform syntactic work (tipcha marks a break; munach marks a join)
- determine which syllable gets the prominent beat in recitation

Every accentuated word has exactly one primary accent, whether disjunctive
or conjunctive. This is the main stress of the word, and it simultaneously
does the syntactic work. So in Beckman's framework, "primary" doesn't rank
disjunctives against each other at all — a word with a lowly conjunctive
munach still has that as its primary accent. All accents are equal
candidates for the primary slot.

## Secondary accents 

- appear on long words with unstressed syllables at some distance from the
  main stress (as a rule of thumb, words with three or more syllables might
  contain a secondary accent)
- have a core job that is phonological, not the musical-syntactic layer
- can also clarify parsing — a classic example is marking a word as a
  construct noun or resolving vocal shewa vs. silent shewa ambiguities
  (two adjacent shewas: which one is vocal? Meteg answers).
- are not part of the cantillation hierarchy
- are sometimes indicated as auxiliary marks

Secondary accents such as meteg (also called ga'ya) mark weaker stress or
vowel lengthening, often functioning as a "subordinate" stress marker
alongside or in place of another accent. They can indicate where a
secondary stress falls within a word or help resolve ambiguities like
vocal sheva vs. silent sheva.

# Rank and tier: the disjunctive hierarchy

Separately from the stress dimension, disjunctive accents form a hierarchy
of pause strength:

- [`Accent::rank`](crate::Accent::rank) gives the fine-grained,
  BHS *Tabula Accentum* ordering, where `1` is the strongest pause and
  higher numbers are progressively weaker.
- [`Accent::tier`](crate::Accent::tier) groups those fine-grained ranks
  into four coarse tiers for prose (three for poetry), per the Futato
  classification.

Both apply to disjunctive accents only; conjunctive and pseudo accents
return `None` for both. Note that this hierarchy is about pause strength,
not about primary vs. secondary stress — the two scales are unrelated (see
the Beckman section above: even a conjunctive accent is the primary accent
of its word).

# Terminology

- **Kind** — primary vs. secondary (stress; phonological)
- **Category** — disjunctive vs. conjunctive (syntax; grammatical)
- **Rank** — fine-grained disjunctive pause strength (BHS ordering)
- **Tier** — coarse grouping of ranks (Futato classification)

"Strength" and "rank" refer to the same scale on this page and in the API;
neither should be confused with *stress*, which is the domain of
[`AccentKind`](crate::AccentKind).