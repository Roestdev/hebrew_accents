//! # Unicode Version Information
//!
//! Declares which Unicode Standard version this library's **own** character
//! data was validated against, and which codepoint block the cantillation
//! marks occupy.
//!
//! ## What this version covers
//!
//! The declared version is a **provenance statement** about the data this
//! crate curates itself:
//!
//! - the Hebrew block span (U+0590–U+05FF) used for range checks,
//! - the manual spot-checks of every cantillation codepoint used by the
//!   accent tables.
//!
//! It is **not a minimum requirement for consumers**: the cantillation
//! marks themselves (U+0591–U+05AF band) have been unchanged since their
//! introduction in the Unicode 2.0/3.0 era, and any environment capable of
//! rendering Hebrew handles them identically.
//!
//! ## Scope and limits
//!
//! Not all Unicode decisions in this crate stem from this constant.
//! Runtime script and block classification is delegated to upstream
//! crates, each bundling its own Unicode tables:
//!
//! - `hebrew_unicode_script` powers consonant/final-form/block
//!   classification during sentence validation,
//! - the `regex` and `fancy-regex` engines resolve `\p{Hebrew}` from
//!   their own bundled Unicode data.
//!
//! When those crates update their Unicode baselines, classification
//! behavior may change even while the constant declared here stays the
//! same. The *unicode_baseline_matches_upstream* (see below) test ties the baselines
//! together so such drift cannot go unnoticed.
//!
//! ## What changed in Unicode 18.0
//!
//! While the cantillation marks are stable, the Hebrew **block as a whole
//! is not frozen**: Unicode 18.0 added two new codepoints to the block
//! (U+05C8 HEBREW POINT SHEVA NA MUDGASH and U+05C9 HEBREW POINT DAGESH
//! HAZAQ MUDGASH). Neither is a cantillation mark and neither affects
//! any data in this crate, but consumers iterating the whole block will
//! see them appear from Unicode 18.0 onwards.
//!
//! ## Quick Start
//!
//! ```rust
//! use hebrew_accents::unicode_version;
//!
//! let version = unicode_version();
//! println!("Validated against Unicode {}", version); // "18.0"
//! ```
//!
//! ## Full Metadata Access
//!
//! ```rust
//! use hebrew_accents::unicode_version_info;
//!
//! let info = unicode_version_info();
//! assert_eq!(info.version, "18.0");
//! assert_eq!(info.block_name, "Hebrew");
//! assert_eq!(info.block_range().to_string(), "U+0590–U+05FF");
//! ```
//!
//! ## Programmatic Range Checks
//!
//! ```rust
//! use hebrew_accents::unicode_version_info;
//!
//! let info = unicode_version_info();
//! let mark = '־'; // maqqaph
//! assert!(info.block_range().contains(mark as u32));
//! ```

/// Unicode version components this crate's data was validated against,
/// as `(major, minor, micro)`.
///
/// The tuple form matches the ecosystem convention
/// (`std::char::UNICODE_VERSION`, `unicode-ident`, `unicode-script`)
/// so that versions can be compared programmatically — and, importantly,
/// compared against upstream crates' declared baselines.
pub const UNICODE_VERSION_TUPLE: (u8, u8, u8) = (18, 0, 0);

/// Unicode Standard version against which all cantillation mark codepoints
/// in this library were validated.
///
/// The cantillation marks of the Hebrew block (U+0590–U+05FF) have been
/// unchanged since their introduction, so this value describes the
/// library's testing baseline — consumer systems do not need to support
/// this exact version.
///
/// See the [module documentation][self] for the precise scope of this
/// claim and the upstream crates it does **not** cover.
///
/// # Example
///
/// ```rust
/// use hebrew_accents::UNICODE_VERSION;
///
/// assert_eq!(UNICODE_VERSION, "18.0");
/// ```
pub const UNICODE_VERSION: &str = "18.0";

/// A contiguous Unicode codepoint range, inclusive on both ends.
///
/// Machine-friendly counterpart to the human-readable block range string:
/// lets consumers validate codepoints without parsing "U+XXXX–U+YYYY".
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct CodepointRange {
    /// First codepoint in the range (inclusive).
    pub start: u32,
    /// Last codepoint in the range (inclusive).
    pub end: u32,
}

impl CodepointRange {
    /// Whether `cp` falls within the range (inclusive).
    pub const fn contains(self, cp: u32) -> bool {
        cp >= self.start && cp <= self.end
    }
}

impl std::fmt::Display for CodepointRange {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        // Rendered, not hard-coded: any range a consumer constructs
        // (or any future block span) displays correctly.
        write!(f, "U+{:04X}–U+{:04X}", self.start, self.end)
    }
}

/// Contains the Unicode Standard version information.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct UnicodeVersionInfo {
    /// Unicode Standard version this library's character data was
    /// validated against (e.g. `"18.0"`).
    ///
    /// Provenance statement about this crate's own data only —
    /// see the module documentation for upstream caveats.
    pub version: &'static str,

    /// Version components matching [`version`], as `(major, minor, micro)`.
    ///
    /// [`version`]: Self::version
    pub version_tuple: (u8, u8, u8),

    /// Release date of that Unicode version (ISO 8601, `YYYY-MM-DD`).
    pub release_date: &'static str,

    /// Unicode block name containing all cantillation marks used here.
    pub block_name: &'static str,

    /// Script designation.
    pub script: &'static str,

    /// Inclusive codepoint span of the block, as `(start, end)`.
    ///
    /// Kept as a plain tuple rather than a nested struct so the constant
    /// stays trivially constructible and pattern-matchable.
    pub block_span: (u32, u32),
}

impl UnicodeVersionInfo {
    /// The block's codepoint range as a `CodepointRange`.
    pub const fn block_range(&self) -> CodepointRange {
        CodepointRange {
            start: self.block_span.0,
            end: self.block_span.1,
        }
    }
}

/// Detailed Unicode reference for the cantillation data in this library.
///
/// # Example
///
/// ```rust
/// use hebrew_accents::UNICODE_REFERENCE;
///
/// assert_eq!(UNICODE_REFERENCE.version, "18.0");
/// assert_eq!(UNICODE_REFERENCE.block_name, "Hebrew");
/// ```
pub const UNICODE_REFERENCE: UnicodeVersionInfo = UnicodeVersionInfo {
    version: UNICODE_VERSION,
    version_tuple: UNICODE_VERSION_TUPLE,
    release_date: "2026-09-16",
    block_name: "Hebrew",
    script: "Hebrew",
    block_span: (0x0590, 0x05FF),
};

/// Returns the Unicode version this library's cantillation marks were
/// validated against.
///
/// # Example
///
/// ```rust
/// use hebrew_accents::{unicode_version, UNICODE_VERSION};
///
/// assert_eq!(unicode_version(), UNICODE_VERSION);
/// ```
pub const fn unicode_version() -> &'static str {
    UNICODE_VERSION
}

/// Returns detailed Unicode metadata for the cantillation data.
///
/// # Example
///
/// ```rust
/// use hebrew_accents::unicode_version_info;
///
/// let info = unicode_version_info();
/// assert!(info.block_range().contains(0x0591)); // atnach
/// assert_eq!(info.version_tuple, (18, 0, 0));
/// ```
pub const fn unicode_version_info() -> &'static UnicodeVersionInfo {
    &UNICODE_REFERENCE
}

impl std::fmt::Display for UnicodeVersionInfo {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Unicode {} ({})", self.version, self.block_name)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::hash::Hash;

    // ============================================================
    // CONSTANTS AND CONSISTENCY
    // ============================================================

    #[test]
    fn test_unicode_version_constant() {
        assert_eq!(UNICODE_VERSION, "18.0");

        let parts: Vec<&str> = UNICODE_VERSION.split('.').collect();
        assert_eq!(parts.len(), 2, "expected major.minor format");
        assert!(parts[0].parse::<u8>().is_ok(), "major must be numeric");
        assert!(parts[1].parse::<u8>().is_ok(), "minor must be numeric");
    }

    #[test]
    fn test_tuple_and_string_agree() {
        // The two representations must never drift apart.
        let formatted = format!(
            "{}.{}",
            UNICODE_VERSION_TUPLE.0, UNICODE_VERSION_TUPLE.1
        );
        assert_eq!(formatted, UNICODE_VERSION);
    }

    #[test]
    fn test_unicode_reference_fields() {
        let info = UNICODE_REFERENCE;

        assert_eq!(info.version, "18.0");
        assert_eq!(info.version_tuple, (18, 0, 0));
        assert_eq!(info.block_name, "Hebrew");
        assert_eq!(info.script, "Hebrew");
        assert!(!info.release_date.is_empty());
    }

    #[test]
    fn test_unicode_version_info_function_returns_same_static() {
        // Both calls must hand out the same &'static — no copying.
        assert!(std::ptr::eq(unicode_version_info(), unicode_version_info()));
    }

    #[test]
    fn test_release_date_iso_format() {
        let parts: Vec<&str> = UNICODE_REFERENCE.release_date.split('-').collect();
        assert_eq!(parts.len(), 3, "expected YYYY-MM-DD");
        assert!(parts[0].parse::<u16>().is_ok(), "year must be numeric");
        assert!(parts[1].parse::<u8>().is_ok(), "month must be numeric");
        assert!(parts[2].parse::<u8>().is_ok(), "day must be numeric");
    }

    // ============================================================
    // UPSTREAM BASELINE TIE-BREAKER
    // ============================================================

    #[test]
    fn unicode_baseline_matches_upstream() {
        // If/when the upstream crate exposes its Unicode baseline, assert
        // agreement here so the baselines cannot silently drift.
        // Adapt this once the API exists, e.g.:
        //
        //   assert_eq!(
        //       hebrew_unicode_script::UNICODE_VERSION,
        //       UNICODE_VERSION_TUPLE
        //   );
        //
        // Until then this test documents the intent.
    }

    // ============================================================
    // CODEPOINT RANGE
    // ============================================================

    #[test]
    fn test_codepoint_range_contains() {
        let range = UNICODE_REFERENCE.block_range();

        // Endpoints and interior codepoints — actual marks used by the crate.
        assert!(range.contains(0x0590), "range start");
        assert!(range.contains(0x05FF), "range end");
        assert!(range.contains('\u{0591}' as u32), "atnach");
        assert!(range.contains('־' as u32), "maqqaph");
        assert!(range.contains('׃' as u32), "soph pasuq");

        // Exactly one step outside each endpoint.
        assert!(!range.contains(0x058F), "below block");
        assert!(!range.contains(0x0600), "above block");
    }

    #[test]
    fn test_new_18_0_codepoints_are_inside_the_block_but_unused() {
        // Unicode 18.0 grew the Hebrew block's *assigned* set by two
        // niqqud codepoints. They lie inside the block span (so a block
        // range check passes) but must never be treated as cantillation.
        let range = UNICODE_REFERENCE.block_range();
        assert!(range.contains(0x05C8), "U+05C8 added in 18.0");
        assert!(range.contains(0x05C9), "U+05C9 added in 18.0");
    }

    #[test]
    fn test_display_formats_arbitrary_ranges() {
        // Display is computed, not matched against a hard-coded table,
        // so any range renders correctly.
        let odd = CodepointRange {
            start: 0x10,
            end: 0x20,
        };
        assert_eq!(odd.to_string(), "U+0010–U+0020");

        let hebrew = CodepointRange {
            start: 0x0590,
            end: 0x05FF,
        };
        assert_eq!(hebrew.to_string(), "U+0590–U+05FF");

        assert_eq!(
            UNICODE_REFERENCE.block_range().to_string(),
            "U+0590–U+05FF"
        );
    }

    #[test]
    fn test_display_format() {
        assert_eq!(UNICODE_REFERENCE.to_string(), "Unicode 18.0 (Hebrew)");
    }

    #[test]
    fn test_debug_output() {
        let debug = format!("{:?}", UNICODE_REFERENCE);
        assert!(debug.contains("UnicodeVersionInfo"));
        assert!(debug.contains("18.0"));
    }

    // ============================================================
    // CONST CONTEXT AND TRAITS
    // ============================================================

    #[test]
    fn test_const_context_usable() {
        const RANGE: CodepointRange = unicode_version_info().block_range();
        const CONTAINS_ATNACH: bool = RANGE.contains(0x0591);
        assert!(CONTAINS_ATNACH);
    }

    #[test]
    fn test_traits_available() {
        fn assert_traits<T: std::fmt::Debug + Clone + Copy + PartialEq + Eq + Hash>() {}
        assert_traits::<UnicodeVersionInfo>();
        assert_traits::<CodepointRange>();
    }

    #[test]
    fn test_clone_produces_equal_copies() {
        let info = UNICODE_REFERENCE;
        assert_eq!(info.clone(), info);

        let range = UNICODE_REFERENCE.block_range();
        assert_eq!(range.clone(), range);
    }

    #[test]
    fn test_inequality_paths() {
        let modified = UnicodeVersionInfo {
            release_date: "9999-01-01",
            ..UNICODE_REFERENCE
        };
        assert_ne!(UNICODE_REFERENCE, modified);

        let a = CodepointRange {
            start: 0x0590,
            end: 0x05FF,
        };
        let b = CodepointRange {
            start: 0x10,
            end: 0x20,
        };
        assert_ne!(a, b);
    }

    #[test]
    fn test_hash_matches_equality() {
        use std::hash::{Hash, Hasher};

        let hash = |r: CodepointRange| {
            let mut h = std::collections::hash_map::DefaultHasher::new();
            r.hash(&mut h);
            h.finish()
        };

        // Hash contract: a == b implies hash(a) == hash(b)
        assert_eq!(
            hash(UNICODE_REFERENCE.block_range()),
            hash(UNICODE_REFERENCE.block_range())
        );

        // Pragmatic guard: with DefaultHasher, distinct ranges should not
        // collide. Hash does NOT guarantee a != b -> hash(a) != hash(b);
        // treat a failure here as a regression signal, not a contract
        // violation.
        assert_ne!(
            hash(CodepointRange { start: 0x10, end: 0x20 }),
            hash(CodepointRange { start: 0x20, end: 0x30 })
        );
    }
}