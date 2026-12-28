//! Intent-scoped promise naming, compact identifiers, and backend name limits.
//!
//! This module stays runtime-neutral and defines validated naming types with
//! no unchecked constructors.

use crate::durable::promises::shared::error::PromiseStoreError;
use crate::durable::promises::shared::types::{PromiseId, TaskId};
use core::fmt;
use foundation_compact::crypto::Blake3Hasher;
use foundation_compact::uuid::UuidV8;
use serde::{Deserialize, Serialize};

/// Reserved prefix for linked task names.
const TASK_PREFIX: &str = "task::";

/// Request for Comments (RFC) 4648 lowercase Base32 alphabet with no padding.
const BASE32_LOWER_ALPHABET: &[u8; 32] = b"abcdefghijklmnopqrstuvwxyz234567";

/// Default character count for a 128-bit [`CompactId`] in lowercase Base32.
pub const DEFAULT_COMPACT_ID_CHARS: usize = 26;

/// Maximum allowed character length for a [`CompactId`].
const MAX_COMPACT_ID_LEN: usize = 128;

/// Maximum raw digest bytes needed to encode [`MAX_COMPACT_ID_LEN`] Base32 characters.
const MAX_COMPACT_ID_DIGEST_BYTES: usize = (MAX_COMPACT_ID_LEN * 5).div_ceil(8);

/// Encodes `bytes` into lowercase RFC 4648 Base32 with no padding.
fn encode_base32_lower(bytes: &[u8]) -> String {
    let mut out = String::with_capacity((bytes.len() * 8).div_ceil(5));
    let mut buffer: u16 = 0;
    let mut bits_in_buffer: u8 = 0;

    for &byte in bytes {
        buffer = (buffer << 8) | u16::from(byte);
        bits_in_buffer += 8;
        while bits_in_buffer >= 5 {
            bits_in_buffer -= 5;
            let idx = usize::from((buffer >> bits_in_buffer) & 0x1F);
            out.push(char::from(BASE32_LOWER_ALPHABET[idx]));
        }
        buffer &= (1u16 << bits_in_buffer) - 1;
    }

    if bits_in_buffer > 0 {
        let idx = usize::from((buffer << (5 - bits_in_buffer)) & 0x1F);
        out.push(char::from(BASE32_LOWER_ALPHABET[idx]));
    }

    out
}

/// Backend-owned bounds for promise names, segments, and nesting depth.
///
/// Each [`crate::durable::promises::shared::PromiseStore`] backend returns its
/// bounds by value from `store.name_limits()`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct NameLimits {
    /// Maximum 8-bit Unicode Transformation Format (UTF-8) byte length of a full promise name.
    pub max_name_bytes: usize,
    /// Maximum UTF-8 byte length of a single root or child segment.
    pub max_segment_bytes: usize,
    /// Maximum number of child segments below the root segment.
    pub max_nesting_depth: usize,
}

impl NameLimits {
    /// Default limits for [`crate::durable::promises::shared::MemoryPromiseStore`].
    ///
    /// Sets `max_name_bytes` to 1,024, `max_segment_bytes` to 128, and
    /// `max_nesting_depth` to 32.
    #[must_use]
    pub const fn in_memory_default() -> Self {
        Self {
            max_name_bytes: 1_024,
            max_segment_bytes: 128,
            max_nesting_depth: 32,
        }
    }

    /// Validates and builds a [`NameLimits`] value.
    ///
    /// # Errors
    ///
    /// Returns [`PromiseStoreError::InvalidNameLimits`] when `max_segment_bytes`
    /// is zero or when `max_name_bytes` is smaller than `max_segment_bytes`.
    pub fn new(
        max_name_bytes: usize,
        max_segment_bytes: usize,
        max_nesting_depth: usize,
    ) -> Result<Self, PromiseStoreError> {
        let limits = Self {
            max_name_bytes,
            max_segment_bytes,
            max_nesting_depth,
        };
        limits.validate()?;
        Ok(limits)
    }

    /// Checks that these limits satisfy `max_segment_bytes >= 1` and
    /// `max_name_bytes >= max_segment_bytes`.
    ///
    /// # Errors
    ///
    /// Returns [`PromiseStoreError::InvalidNameLimits`] when any bound is invalid.
    pub fn validate(&self) -> Result<(), PromiseStoreError> {
        if self.max_segment_bytes == 0 || self.max_name_bytes < self.max_segment_bytes {
            return Err(PromiseStoreError::InvalidNameLimits);
        }
        Ok(())
    }

    /// Returns the maximum UTF-8 byte length of a linked task name (`task::{promise_name}`).
    #[must_use]
    pub const fn max_task_name_bytes(&self) -> usize {
        self.max_name_bytes.saturating_add(TASK_PREFIX.len())
    }
}

impl Default for NameLimits {
    fn default() -> Self {
        Self::in_memory_default()
    }
}

/// Deterministic lowercase Base32 compact identifier derived from BLAKE3 or
/// universally unique identifier (UUID) bytes.
///
/// Contains only American Standard Code for Information Interchange (ASCII)
/// lowercase RFC 4648 Base32 characters (`a-z`, `2-7`) with no padding.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct CompactId(String);

/// Encodes `version` and `content` using little-endian length-prefixed framing.
fn frame_versioned_bytes(version: &str, content: &[u8]) -> Vec<u8> {
    let version_bytes = version.as_bytes();
    let version_len = u64::try_from(version_bytes.len()).unwrap_or(u64::MAX);
    let content_len = u64::try_from(content.len()).unwrap_or(u64::MAX);
    let mut framed = Vec::with_capacity(
        8usize
            .saturating_add(version_bytes.len())
            .saturating_add(8)
            .saturating_add(content.len()),
    );
    framed.extend_from_slice(&version_len.to_le_bytes());
    framed.extend_from_slice(version_bytes);
    framed.extend_from_slice(&content_len.to_le_bytes());
    framed.extend_from_slice(content);
    framed
}

impl CompactId {
    /// Hashes `version` and `content` with length-prefixed BLAKE3 into a 26-character compact identifier.
    #[must_use]
    pub fn from_bytes(version: &str, content: &[u8]) -> Self {
        let framed = frame_versioned_bytes(version, content);
        let mut digest = [0u8; 16];
        Blake3Hasher::hash_xof(&framed, &mut digest);
        Self(encode_base32_lower(&digest))
    }

    /// Hashes `version` and `content` with length-prefixed BLAKE3 and encodes an exact `char_len` identifier.
    ///
    /// # Errors
    ///
    /// Returns [`PromiseStoreError::InvalidCompactIdLength`] when `char_len` is
    /// outside `1..=128`.
    pub fn from_bytes_with_len(
        version: &str,
        content: &[u8],
        char_len: usize,
    ) -> Result<Self, PromiseStoreError> {
        if char_len == 0 || char_len > MAX_COMPACT_ID_LEN {
            return Err(PromiseStoreError::InvalidCompactIdLength);
        }
        let framed = frame_versioned_bytes(version, content);
        let raw_bytes = (char_len * 5).div_ceil(8);
        let mut digest = [0u8; MAX_COMPACT_ID_DIGEST_BYTES];
        Blake3Hasher::hash_xof(&framed, &mut digest[..raw_bytes]);
        let mut encoded = encode_base32_lower(&digest[..raw_bytes]);
        encoded.truncate(char_len);
        Ok(Self(encoded))
    }

    /// Encodes a version eight UUID as a 26-character lowercase Base32 compact identifier.
    #[must_use]
    pub fn from_uuid(uuid: UuidV8) -> Self {
        Self::from_uuid_bytes(*uuid.as_uuid().as_bytes())
    }

    /// Encodes 16 raw UUID bytes as a 26-character lowercase Base32 compact identifier.
    #[must_use]
    pub fn from_uuid_bytes(bytes: [u8; 16]) -> Self {
        Self(encode_base32_lower(&bytes))
    }

    /// Borrows the compact identifier string.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl AsRef<str> for CompactId {
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl fmt::Display for CompactId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// Trait for domain values that produce deterministic intent-key bytes.
pub trait IntentKey {
    /// Appends canonical intent bytes for this value into `out`.
    fn write_intent_bytes(&self, out: &mut Vec<u8>);

    /// Derives the default 26-character [`CompactId`] from `version` and this intent key.
    fn compact_id(&self, version: &str) -> CompactId {
        let mut bytes = Vec::new();
        self.write_intent_bytes(&mut bytes);
        CompactId::from_bytes(version, &bytes)
    }

    /// Derives a [`CompactId`] with `char_len` characters from `version` and this intent key.
    ///
    /// # Errors
    ///
    /// Returns [`PromiseStoreError::InvalidCompactIdLength`] when `char_len` is
    /// outside `1..=128`.
    fn compact_id_with_len(
        &self,
        version: &str,
        char_len: usize,
    ) -> Result<CompactId, PromiseStoreError> {
        let mut bytes = Vec::new();
        self.write_intent_bytes(&mut bytes);
        CompactId::from_bytes_with_len(version, &bytes, char_len)
    }

    /// Joins `label` with this key's versioned compact identifier into a validated [`NameSegment`].
    ///
    /// # Errors
    ///
    /// Returns a validation error when `label` is invalid or the combined segment
    /// exceeds `limits.max_segment_bytes`.
    fn to_segment(
        &self,
        label: &str,
        version: &str,
        limits: NameLimits,
    ) -> Result<NameSegment, PromiseStoreError> {
        NameSegment::from_label_and_intent(label, version, self, limits)
    }
}

/// Returns `true` when `ch` is a Unicode general category Format (`Cf`) character.
const fn is_unicode_format_char(ch: char) -> bool {
    matches!(
        ch,
        '\u{00AD}'
            | '\u{0600}'..='\u{0605}'
            | '\u{061C}'
            | '\u{06DD}'
            | '\u{070F}'
            | '\u{0890}'..='\u{0891}'
            | '\u{08E2}'
            | '\u{180E}'
            | '\u{200B}'..='\u{200F}'
            | '\u{202A}'..='\u{202E}'
            | '\u{2060}'..='\u{206F}'
            | '\u{FEFF}'
            | '\u{FFF9}'..='\u{FFFB}'
            | '\u{110BD}'
            | '\u{110CD}'
            | '\u{13430}'..='\u{1343F}'
            | '\u{1BCA0}'..='\u{1BCA3}'
            | '\u{1D173}'..='\u{1D17A}'
            | '\u{E0001}'
            | '\u{E0020}'..='\u{E007F}'
    )
}

/// Returns `true` when `raw` is nonempty and contains only allowed segment characters.
fn has_valid_segment_chars(raw: &str) -> bool {
    !raw.is_empty()
        && !raw.chars().any(|ch| {
            ch == '.'
                || ch == ':'
                || ch.is_whitespace()
                || ch.is_control()
                || is_unicode_format_char(ch)
        })
}

/// Validated nonempty root or child segment of a [`PromiseName`].
///
/// Forbids dots, colons, whitespace, and Unicode control or format characters.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct NameSegment(String);

impl NameSegment {
    /// Normalizes `raw` to lowercase and validates it against `limits`.
    ///
    /// # Errors
    ///
    /// Returns [`PromiseStoreError::InvalidNameLimits`], [`PromiseStoreError::InvalidSegment`],
    /// or [`PromiseStoreError::SegmentTooLong`] on validation failure.
    pub fn parse(raw: &str, limits: NameLimits) -> Result<Self, PromiseStoreError> {
        limits.validate()?;
        let normalized = raw.to_lowercase();
        if !has_valid_segment_chars(&normalized) {
            return Err(PromiseStoreError::InvalidSegment);
        }
        if normalized.len() > limits.max_segment_bytes {
            return Err(PromiseStoreError::SegmentTooLong);
        }
        Ok(Self(normalized))
    }

    /// Normalizes `label` to lowercase, joins it with `id` using `-`, and validates against `limits`.
    ///
    /// # Errors
    ///
    /// Returns a validation error when `label` is invalid or the combined segment
    /// exceeds `limits.max_segment_bytes`.
    pub fn from_label_and_compact_id(
        label: &str,
        id: &CompactId,
        limits: NameLimits,
    ) -> Result<Self, PromiseStoreError> {
        limits.validate()?;
        let normalized_label = label.to_lowercase();
        if !has_valid_segment_chars(&normalized_label) {
            return Err(PromiseStoreError::InvalidSegment);
        }
        let combined_len = normalized_label
            .len()
            .saturating_add(1)
            .saturating_add(id.as_str().len());
        if combined_len > limits.max_segment_bytes {
            return Err(PromiseStoreError::SegmentTooLong);
        }
        let mut combined = String::with_capacity(combined_len);
        combined.push_str(&normalized_label);
        combined.push('-');
        combined.push_str(id.as_str());
        Ok(Self(combined))
    }

    /// Joins `label` and a 16-byte UUID with `-` and validates the combined segment.
    ///
    /// # Errors
    ///
    /// Returns a validation error when `label` is invalid or the combined segment
    /// exceeds `limits.max_segment_bytes`.
    pub fn from_label_and_uuid(
        label: &str,
        uuid_bytes: [u8; 16],
        limits: NameLimits,
    ) -> Result<Self, PromiseStoreError> {
        let compact = CompactId::from_uuid_bytes(uuid_bytes);
        Self::from_label_and_compact_id(label, &compact, limits)
    }

    /// Joins `label` and a versioned [`IntentKey`] with `-` and validates the combined segment.
    ///
    /// # Errors
    ///
    /// Returns a validation error when `label` is invalid or the combined segment
    /// exceeds `limits.max_segment_bytes`.
    pub fn from_label_and_intent<K: IntentKey + ?Sized>(
        label: &str,
        version: &str,
        key: &K,
        limits: NameLimits,
    ) -> Result<Self, PromiseStoreError> {
        limits.validate()?;
        if !has_valid_segment_chars(label) {
            return Err(PromiseStoreError::InvalidSegment);
        }
        let compact = key.compact_id(version);
        Self::from_label_and_compact_id(label, &compact, limits)
    }

    /// Borrows the validated segment string.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl AsRef<str> for NameSegment {
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl fmt::Display for NameSegment {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// Validated linked task name of the form `task::{promise_name}`.
///
/// Constructed only via [`PromiseName::task_name`].
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct TaskName(String);

impl TaskName {
    /// Borrows the full linked task name string.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// Returns the UTF-8 byte length of the linked task name.
    #[must_use]
    pub fn len(&self) -> usize {
        self.0.len()
    }

    /// Returns `true` when the linked task name is empty.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

impl AsRef<str> for TaskName {
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl fmt::Display for TaskName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// Validated intent-scoped promise name encoding root scope and nesting lineage.
///
/// Grammar:
/// - Root: `{root_name}` (depth 0)
/// - Direct child: `{root_name}.{child_name}` (depth 1)
/// - Nested sub-child: `{root_name}.{child_name}::{sub_childname}` (depth >= 2)
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct PromiseName {
    full: String,
    segments: Vec<NameSegment>,
}

impl PromiseName {
    /// Normalizes `raw` to lowercase and validates it against `limits`.
    ///
    /// Checks a leading `task::` prefix after lowercasing and rejects it with
    /// [`PromiseStoreError::ReservedTaskPrefix`].
    ///
    /// # Errors
    ///
    /// Returns a typed [`PromiseStoreError`] on any grammar or bound violation.
    pub fn parse(raw: &str, limits: NameLimits) -> Result<Self, PromiseStoreError> {
        limits.validate()?;
        let normalized = raw.to_lowercase();
        if normalized.starts_with(TASK_PREFIX) {
            return Err(PromiseStoreError::ReservedTaskPrefix);
        }
        if normalized.is_empty() {
            return Err(PromiseStoreError::InvalidPromiseName);
        }
        if normalized.len() > limits.max_name_bytes {
            return Err(PromiseStoreError::NameTooLong);
        }

        let mut segments = Vec::new();
        if let Some((root_raw, child_path)) = normalized.split_once('.') {
            if root_raw.is_empty() || child_path.is_empty() || child_path.contains('.') {
                return Err(PromiseStoreError::InvalidPromiseName);
            }
            segments.push(NameSegment::parse(root_raw, limits)?);
            let mut depth = 0usize;
            for part in child_path.split("::") {
                if part.is_empty() {
                    return Err(PromiseStoreError::InvalidPromiseName);
                }
                depth = depth.saturating_add(1);
                if depth > limits.max_nesting_depth {
                    return Err(PromiseStoreError::NestingDepthExceeded);
                }
                segments.push(NameSegment::parse(part, limits)?);
            }
        } else {
            segments.push(NameSegment::parse(&normalized, limits)?);
        }

        Ok(Self {
            full: normalized,
            segments,
        })
    }

    /// Builds a validated root promise name from a single [`NameSegment`].
    ///
    /// # Errors
    ///
    /// Returns a typed [`PromiseStoreError`] when `limits` are invalid or bounds fail.
    pub fn root(segment: NameSegment, limits: NameLimits) -> Result<Self, PromiseStoreError> {
        limits.validate()?;
        if segment.as_str().len() > limits.max_segment_bytes {
            return Err(PromiseStoreError::SegmentTooLong);
        }
        if segment.as_str().len() > limits.max_name_bytes {
            return Err(PromiseStoreError::NameTooLong);
        }
        let full = segment.0.clone();
        Ok(Self {
            full,
            segments: vec![segment],
        })
    }

    /// Appends a child segment to this promise name and validates all bounds.
    ///
    /// Uses `.` at depth zero and `::` at depth one or greater.
    ///
    /// # Errors
    ///
    /// Returns a typed [`PromiseStoreError`] when depth or byte bounds fail.
    pub fn child(
        &self,
        segment: NameSegment,
        limits: NameLimits,
    ) -> Result<Self, PromiseStoreError> {
        limits.validate()?;
        if segment.as_str().len() > limits.max_segment_bytes {
            return Err(PromiseStoreError::SegmentTooLong);
        }
        let next_depth = self.depth().saturating_add(1);
        if next_depth > limits.max_nesting_depth {
            return Err(PromiseStoreError::NestingDepthExceeded);
        }
        let separator = if self.depth() == 0 { "." } else { "::" };
        let next_len = self
            .full
            .len()
            .saturating_add(separator.len())
            .saturating_add(segment.as_str().len());
        if next_len > limits.max_name_bytes {
            return Err(PromiseStoreError::NameTooLong);
        }

        let mut full = String::with_capacity(next_len);
        full.push_str(&self.full);
        full.push_str(separator);
        full.push_str(segment.as_str());

        let mut segments = Vec::with_capacity(self.segments.len() + 1);
        segments.extend(self.segments.iter().cloned());
        segments.push(segment);

        Ok(Self { full, segments })
    }

    /// Borrows the canonical full promise name string.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.full
    }

    /// Borrows the root segment name.
    #[must_use]
    pub fn root_name(&self) -> &str {
        self.segments.first().map_or("", NameSegment::as_str)
    }

    /// Borrows the immediate parent promise name, or `None` for a root promise.
    #[must_use]
    pub fn parent_name(&self) -> Option<&str> {
        match self.segments.len() {
            0 | 1 => None,
            2 => Some(self.root_name()),
            _ => self.full.rsplit_once("::").map(|(parent, _)| parent),
        }
    }

    /// Returns the nesting depth (count of child segments below the root).
    #[must_use]
    pub fn depth(&self) -> usize {
        self.segments.len().saturating_sub(1)
    }

    /// Borrows all validated segments starting with the root segment.
    #[must_use]
    pub fn segments(&self) -> &[NameSegment] {
        &self.segments
    }

    /// Builds the linked [`TaskName`] (`task::{promise_name}`).
    #[must_use]
    pub fn task_name(&self) -> TaskName {
        TaskName(TaskId::task_name_for(&self.full))
    }

    /// Derives the deterministic [`PromiseId`] for this promise name.
    #[must_use]
    pub fn promise_id(&self) -> PromiseId {
        PromiseId::from_unique_name(&self.full)
    }

    /// Derives the deterministic [`TaskId`] for this promise name.
    #[must_use]
    pub fn task_id(&self) -> TaskId {
        TaskId::from_promise_name(&self.full)
    }
}

impl AsRef<str> for PromiseName {
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl fmt::Display for PromiseName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.full)
    }
}
