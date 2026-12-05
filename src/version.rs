//! # Unicode Version Information
//!
//! Declares which Unicode Standard version the cantillation marks in this
//! library were validated against, and which codepoint block they occupy.
//!
//! ## What the version means
//!
//! Every hebrew mark in this library lives in the Hebrew block (U+0590–U+05FF),
//! whose codepoints have been stable since Unicode 3.0. The declared
//! version is therefore **not a requirement for consumers**: it is the
//! version the library's character data was checked against. Most modern
//! environments — well past the versions in widespread use — handle these
//! codepoints correctly.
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

/// A contiguous Unicode codepoint range, inclusive on both ends.
///
/// Machine-friendly counterpart to the human-readable block range string:
/// lets consumers validate codepoints without parsing "U+XXXX–U+YYYY".
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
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

    /// Human-readable form, e.g. `"U+0590–U+05FF"` (en dash).
    pub const fn display(self) -> &'static str {
        // Single fixed rendering; ranges are hard-coded below.
        match (self.start, self.end) {
            (0x0590, 0x05FF) => "U+0590–U+05FF",
            _ => "unknown range",
        }
    }
}

impl std::fmt::Display for CodepointRange {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.display())
    }
}

/// Unicode metadata for the cantillation marks in this library.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UnicodeVersionInfo {
    /// Unicode Standard version this library's character data was
    /// validated against (e.g. `"18.0"`).
    ///
    /// This is a provenance statement,
    /// not a minimum requirement for consumers.
    pub version: &'static str,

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
    /// The block's codepoint range as a [`CodepointRange`].
    pub const fn block_range(&self) -> CodepointRange {
        CodepointRange {
            start: self.block_span.0,
            end: self.block_span.1,
        }
    }
}

/// Unicode Standard version against which all cantillation mark codepoints
/// in this library were validated.
///
/// The Hebrew block (U+0590–U+05FF) has been stable since Unicode 3.0, so
/// this value describes the library's testing baseline — consumer systems
/// do not need to support this exact version.
///
/// # Example
///
/// ```rust
/// use hebrew_accents::UNICODE_VERSION;
///
/// assert_eq!(UNICODE_VERSION, "18.0");
/// ```
pub const UNICODE_VERSION: &str = "18.0";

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

    #[test]
    fn test_unicode_version_constant() {
        assert_eq!(UNICODE_VERSION, "18.0");

        let parts: Vec<&str> = UNICODE_VERSION.split('.').collect();
        assert_eq!(parts.len(), 2, "expected major.minor format");
        assert!(parts[0].parse::<u8>().is_ok(), "major must be numeric");
        assert!(parts[1].parse::<u8>().is_ok(), "minor must be numeric");
    }

    #[test]
    fn test_unicode_version_function_agrees_with_constant() {
        assert_eq!(unicode_version(), UNICODE_VERSION);
    }

    #[test]
    fn test_unicode_reference_fields() {
        let info = UNICODE_REFERENCE;

        assert_eq!(info.version, "18.0");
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

    #[test]
    fn test_codepoint_range_contains() {
        let range = UNICODE_REFERENCE.block_range();

        // Endpoints and interior codepoints — actual marks used by the crate.
        assert!(range.contains(0x0590), "range start");
        assert!(range.contains(0x05FF), "range end");
        assert!(range.contains('\u{0591}' as u32), "atnach");
        assert!(range.contains('־' as u32), "maqqaph");
        assert!(range.contains('׃' as u32), "soph pasuq");

        // Outside the block.
        assert!(!range.contains(0x058F), "below block");
        assert!(!range.contains(0x0600), "above block");
    }

    #[test]
    fn test_codepoint_range_display() {
        assert_eq!(UNICODE_REFERENCE.block_range().to_string(), "U+0590–U+05FF");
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

    #[test]
    fn test_const_context_usable() {
        const RANGE: CodepointRange = unicode_version_info().block_range();
        const CONTAINS_ATNACH: bool = RANGE.contains(0x0591);
        assert!(CONTAINS_ATNACH);
    }

    #[test]
    fn test_traits_available() {
        fn assert_traits<T: std::fmt::Debug + Clone + Copy + PartialEq + Eq>() {}
        assert_traits::<UnicodeVersionInfo>();
        assert_traits::<CodepointRange>();
    }
}
#[cfg(test)]
mod coverage_tests {
    use super::*;

    #[test]
    fn test_codepoint_range_fallback_display() {
        // Covers the `_ =>` arm of display() with a range that isn't
        // the Hebrew block.
        let odd = CodepointRange {
            start: 0x10,
            end: 0x20,
        };
        assert_eq!(odd.display(), "unknown range");
        assert_eq!(odd.to_string(), "unknown range");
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
    fn test_codepoint_range_boundary_exclusivity() {
        // Exactly one step outside each endpoint — tightens the
        // inclusive-bounds contract beyond the current ±1 checks.
        let range = UNICODE_REFERENCE.block_range();
        assert!(range.contains(0x0590) && !range.contains(0x058F));
        assert!(range.contains(0x05FF) && !range.contains(0x0600));
    }
}
