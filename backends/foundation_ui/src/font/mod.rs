//! Cross-platform font inspection, Web Open Font Format (WOFF) decompression, and emoji run splitting.
//!
//! This module works in `no_std` with `alloc` when the `font` or `woff-gate` feature is active.
//! Enable the `woff` feature to link the pure-Rust `wuff` WOFF and WOFF2 decoder directly.

pub mod emoji;
pub mod metadata;
pub mod woff;

use alloc::borrow::Cow;
use alloc::string::String;
use alloc::vec::Vec;
use core::fmt;

pub use emoji::{
    for_each_italic_run, is_emoji_presentation, measure_with_trailing_whitespace,
    split_italic_runs, StyledTextRun,
};
pub use foundation_ui_wire::font_stack::{
    first_platform_family, font_families, for_each_font_family, for_each_platform_candidate,
    generic_family_candidates, is_css_generic_keyword, resolve_primary_family, FamilyName,
    FontPlatform,
};
pub use metadata::{
    inspect_font_metadata, parse_font_family, FontMetadata, WeightRange,
};
pub use woff::{
    is_woff, names_woff, woff_tables_size, WoffDecodeFn, WoffLimits,
};

/// Errors produced during font decompression or metadata inspection.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FontError {
    /// A WOFF table directory declared more uncompressed bytes than `WoffLimits` allows.
    WoffTableSizeLimitExceeded {
        /// Total uncompressed bytes declared across all WOFF tables.
        declared: u64,
        /// Configured upper bound from [`WoffLimits`].
        limit: u64,
    },
    /// A WOFF table declared a compressed length larger than its uncompressed length.
    InvalidWoffTableLength {
        /// Zero-based table index in the WOFF directory.
        table_index: usize,
        /// Declared compressed byte length (`compLength`).
        compressed: u32,
        /// Declared uncompressed byte length (`origLength`).
        original: u32,
    },
    /// Input bytes did not start with a `wOFF` or `wOF2` header.
    NotWoff,
    /// No WOFF decoder was linked or supplied (for example under `woff-gate` before loading).
    DecoderUnavailable,
    /// WOFF or WOFF2 decompression failed.
    DecompressionFailed(String),
    /// OpenType or TrueType font parsing failed.
    InvalidFont(String),
    /// The font did not contain a readable Unicode family name record.
    MissingFamilyName,
}

impl fmt::Display for FontError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::WoffTableSizeLimitExceeded { declared, limit } => write!(
                f,
                "WOFF tables declare {declared} bytes, which exceeds the {limit}-byte limit"
            ),
            Self::InvalidWoffTableLength {
                table_index,
                compressed,
                original,
            } => write!(
                f,
                "WOFF table {table_index} is larger compressed ({compressed} bytes) than uncompressed ({original} bytes)"
            ),
            Self::NotWoff => f.write_str("input is not a WOFF or WOFF2 font"),
            Self::DecoderUnavailable => f.write_str("WOFF decoder is not available"),
            Self::DecompressionFailed(detail) => {
                write!(f, "WOFF font decompression failed: {detail}")
            }
            Self::InvalidFont(detail) => write!(f, "invalid font data: {detail}"),
            Self::MissingFamilyName => f.write_str("font has no readable family name"),
        }
    }
}

/// Configurable loader that unwraps WOFF/WOFF2 containers, deduplicates font bytes, and reads metadata.
#[derive(Debug, Clone)]
pub struct FontLoader {
    limits: WoffLimits,
    decoder: Option<WoffDecodeFn>,
}

impl Default for FontLoader {
    fn default() -> Self {
        Self::new()
    }
}

impl FontLoader {
    /// Create a loader with default [`WoffLimits`] and the linked decoder when available.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            limits: WoffLimits::new(),
            decoder: woff::linked_decoder(),
        }
    }

    /// Replace the WOFF decompression limits.
    #[must_use]
    pub const fn with_limits(mut self, limits: WoffLimits) -> Self {
        self.limits = limits;
        self
    }

    /// Inject a custom WOFF/WOFF2 decoder function (required under `woff-gate`).
    #[must_use]
    pub const fn with_decoder(mut self, decoder: WoffDecodeFn) -> Self {
        self.decoder = Some(decoder);
        self
    }

    /// Remove any configured WOFF/WOFF2 decoder.
    #[must_use]
    pub const fn without_decoder(mut self) -> Self {
        self.decoder = None;
        self
    }

    /// Return the active [`WoffLimits`].
    #[must_use]
    pub const fn limits(&self) -> &WoffLimits {
        &self.limits
    }

    /// Return `true` when a WOFF/WOFF2 decoder is available.
    #[must_use]
    pub const fn has_decoder(&self) -> bool {
        self.decoder.is_some()
    }

    /// Return raw TrueType or OpenType bytes, decompressing WOFF or WOFF2 inputs first.
    ///
    /// # Errors
    ///
    /// Returns [`FontError`] if WOFF bounds validation fails, no decoder is available,
    /// or decompression fails.
    pub fn unwrap_font_data<'a>(&self, data: &'a [u8]) -> Result<Cow<'a, [u8]>, FontError> {
        if !is_woff(data) {
            return Ok(Cow::Borrowed(data));
        }
        if data.get(..4) == Some(b"wOFF") {
            if let Some(declared) = woff_tables_size(data)? {
                if declared > self.limits.max_table_bytes() {
                    return Err(FontError::WoffTableSizeLimitExceeded {
                        declared,
                        limit: self.limits.max_table_bytes(),
                    });
                }
            }
        }
        let decode = self.decoder.ok_or(FontError::DecoderUnavailable)?;
        decode(data, &self.limits).map(Cow::Owned)
    }

    /// Unwrap `data` if needed and inspect its OpenType metadata with `skrifa`.
    ///
    /// # Errors
    ///
    /// Returns [`FontError`] if decompression or font table parsing fails.
    pub fn inspect<'a>(&self, data: &'a [u8]) -> Result<(Cow<'a, [u8]>, FontMetadata), FontError> {
        let raw = self.unwrap_font_data(data)?;
        let metadata = inspect_font_metadata(&raw)?;
        Ok((raw, metadata))
    }

    /// Unwrap `data` if needed and return its preferred family name.
    ///
    /// # Errors
    ///
    /// Returns [`FontError`] if decompression fails or the font lacks a family name.
    pub fn family_name(&self, data: &[u8]) -> Result<String, FontError> {
        let raw = self.unwrap_font_data(data)?;
        parse_font_family(&raw)
    }
}

/// Keep a registered font byte buffer only once in `fonts`.
///
/// Returns `true` when `data` was added and `false` when identical bytes are already present.
pub fn keep_font_once(fonts: &mut Vec<Vec<u8>>, data: &[u8]) -> bool {
    if fonts.iter().any(|existing| existing.as_slice() == data) {
        return false;
    }
    fonts.push(data.to_vec());
    true
}
