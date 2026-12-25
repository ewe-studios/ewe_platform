//! Platform-independent lexical path types for `no_std` environments.
//!
//! [`PurePath`] and [`PurePathBuf`] mirror the lexical operations of Python's
//! `pathlib.PurePath` and Rust's `std::path::Path` without performing any
//! filesystem or operating-system calls. Both `/` and `\` are recognized as
//! path separators so embedded asset paths, URL paths, and Windows-style
//! relative paths behave consistently across targets.

use alloc::borrow::ToOwned;
use alloc::string::String;
use alloc::vec::Vec;
use core::borrow::Borrow;
use core::cmp::Ordering;
use core::fmt;
use core::hash::{Hash, Hasher};
use core::ops::Deref;

/// Returns `true` when `byte` is a lexical path separator (`/` or `\`).
#[inline]
const fn is_separator(byte: u8) -> bool {
    byte == b'/' || byte == b'\\'
}

/// Iterator over normalized lexical components of a [`PurePath`].
///
/// Yields `"/"` as the first item for absolute paths, skips empty segments and
/// `"."` segments, and preserves `".."` segments.
#[derive(Clone, Debug)]
pub struct Components<'a> {
    rest: &'a str,
    yield_root: bool,
}

impl<'a> Components<'a> {
    fn new(path: &'a str) -> Self {
        let is_abs = path.as_bytes().first().is_some_and(|&b| is_separator(b));
        let trimmed = trim_separators_leading(path);
        Self {
            rest: trimmed,
            yield_root: is_abs,
        }
    }
}

fn trim_separators_leading(mut s: &str) -> &str {
    while let Some((&first, tail)) = s.as_bytes().split_first() {
        if is_separator(first) {
            s = &s[1..];
            let _ = tail;
        } else {
            break;
        }
    }
    s
}

fn trim_separators_trailing(mut s: &str) -> &str {
    while let Some((&last, _)) = s.as_bytes().split_last() {
        if is_separator(last) {
            s = &s[..s.len() - 1];
        } else {
            break;
        }
    }
    s
}

impl<'a> Iterator for Components<'a> {
    type Item = &'a str;

    fn next(&mut self) -> Option<Self::Item> {
        if self.yield_root {
            self.yield_root = false;
            return Some("/");
        }
        loop {
            self.rest = trim_separators_leading(self.rest);
            if self.rest.is_empty() {
                return None;
            }
            let bytes = self.rest.as_bytes();
            let end = bytes
                .iter()
                .position(|&b| is_separator(b))
                .unwrap_or(bytes.len());
            let seg = &self.rest[..end];
            self.rest = &self.rest[end..];
            if seg == "." {
                continue;
            }
            return Some(seg);
        }
    }
}

impl DoubleEndedIterator for Components<'_> {
    fn next_back(&mut self) -> Option<Self::Item> {
        loop {
            self.rest = trim_separators_trailing(self.rest);
            if self.rest.is_empty() {
                if self.yield_root {
                    self.yield_root = false;
                    return Some("/");
                }
                return None;
            }
            let bytes = self.rest.as_bytes();
            let start = bytes
                .iter()
                .rposition(|&b| is_separator(b))
                .map_or(0, |pos| pos + 1);
            let seg = &self.rest[start..];
            self.rest = &self.rest[..start];
            if seg == "." {
                continue;
            }
            return Some(seg);
        }
    }
}

/// Borrowed slice of a lexical path, analogous to `std::path::Path`.
#[repr(transparent)]
#[derive(Debug)]
pub struct PurePath(str);

impl PurePath {
    /// Wrap a string slice as a [`PurePath`] without allocation.
    #[must_use]
    pub fn new<S: AsRef<str> + ?Sized>(s: &S) -> &Self {
        Self::from_str(s.as_ref())
    }

    /// Wrap a `&str` as a [`PurePath`] in a `const` context.
    #[must_use]
    pub const fn from_str(s: &str) -> &Self {
        // SAFETY: `PurePath` is `#[repr(transparent)]` over `str`.
        unsafe { &*(core::ptr::from_ref::<str>(s) as *const Self) }
    }

    /// Return the underlying string slice.
    #[must_use]
    pub const fn as_str(&self) -> &str {
        &self.0
    }

    /// Return `true` if the path string is empty.
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// Return `true` if the path starts with `/` or `\`.
    #[must_use]
    pub const fn is_absolute(&self) -> bool {
        let bytes = self.0.as_bytes();
        !bytes.is_empty() && is_separator(bytes[0])
    }

    /// Return `true` if the path is relative.
    #[must_use]
    pub const fn is_relative(&self) -> bool {
        !self.is_absolute()
    }

    /// Iterate over the normalized components of this path.
    #[must_use]
    pub fn components(&self) -> Components<'_> {
        Components::new(&self.0)
    }

    /// Return `true` if any segment in this path is `..`.
    #[must_use]
    pub const fn has_parent_traversal(&self) -> bool {
        let bytes = self.0.as_bytes();
        let mut i = 0;
        let mut seg_start = 0;
        while i <= bytes.len() {
            if i == bytes.len() || is_separator(bytes[i]) {
                let seg_len = i - seg_start;
                if seg_len == 2 && bytes[seg_start] == b'.' && bytes[seg_start + 1] == b'.' {
                    return true;
                }
                seg_start = i + 1;
            }
            i += 1;
        }
        false
    }

    /// Return the final component of this path, if it is a normal file or directory name.
    ///
    /// Returns `None` for empty paths, root paths, or paths whose last component is `..`.
    #[must_use]
    pub fn file_name(&self) -> Option<&str> {
        match self.components().next_back() {
            Some("/" | "..") | None => None,
            Some(name) => Some(name),
        }
    }

    /// Return the file name without its final extension.
    ///
    /// A leading dot (such as `.gitignore`) is kept as part of the stem.
    #[must_use]
    pub fn file_stem(&self) -> Option<&str> {
        let name = self.file_name()?;
        match name.rsplit_once('.') {
            Some((stem, _)) if !stem.is_empty() => Some(stem),
            _ => Some(name),
        }
    }

    /// Return the final extension of [`Self::file_name`], without the leading dot.
    #[must_use]
    pub fn extension(&self) -> Option<&str> {
        let name = self.file_name()?;
        match name.rsplit_once('.') {
            Some((stem, ext)) if !stem.is_empty() => Some(ext),
            _ => None,
        }
    }

    /// Return the parent path, or `None` when at the root or empty path.
    #[must_use]
    pub fn parent(&self) -> Option<&PurePath> {
        let last = self.components().next_back()?;
        if last == "/" {
            return None;
        }
        let s = &self.0;
        // Find the byte slice of `last` from the end of `s`, skipping trailing separators and `.`.
        let mut end = s.len();
        loop {
            while end > 0 && is_separator(s.as_bytes()[end - 1]) {
                end -= 1;
            }
            let head = &s[..end];
            let seg_start = head
                .as_bytes()
                .iter()
                .rposition(|&b| is_separator(b))
                .map_or(0, |pos| pos + 1);
            let seg = &head[seg_start..];
            if seg == "." {
                end = seg_start;
                continue;
            }
            let mut prefix_end = seg_start;
            if prefix_end == 0 {
                return Some(PurePath::from_str(""));
            }
            while prefix_end > 1 && is_separator(s.as_bytes()[prefix_end - 1]) {
                prefix_end -= 1;
            }
            if prefix_end == 1 && is_separator(s.as_bytes()[0]) {
                return Some(PurePath::from_str("/"));
            }
            // Also trim if prefix_end > 0 and all bytes before prefix_end are separators.
            if s[..prefix_end].bytes().all(is_separator) {
                return Some(PurePath::from_str("/"));
            }
            return Some(PurePath::from_str(&s[..prefix_end]));
        }
    }

    /// Return `true` when `self` starts with all components of `base`.
    #[must_use]
    pub fn starts_with<P: AsRef<PurePath> + ?Sized>(&self, base: &P) -> bool {
        let mut self_comps = self.components();
        for base_comp in base.as_ref().components() {
            match self_comps.next() {
                Some(c) if c == base_comp => {}
                _ => return false,
            }
        }
        true
    }

    /// Strip `base` from the start of `self` on component boundaries.
    ///
    /// Returns `None` if `self` does not start with `base`.
    #[must_use]
    pub fn strip_prefix<P: AsRef<PurePath> + ?Sized>(&self, base: &P) -> Option<&PurePath> {
        let base = base.as_ref();
        let mut base_comps = base.components();
        let mut rest = &self.0;

        if let Some(first_base) = base_comps.next() {
            if first_base == "/" {
                if !self.is_absolute() {
                    return None;
                }
                rest = trim_separators_leading(rest);
            } else {
                if self.is_absolute() {
                    return None;
                }
                rest = advance_matching_segment(rest, first_base)?;
            }
        } else {
            return Some(self);
        }

        for base_comp in base_comps {
            rest = advance_matching_segment(rest, base_comp)?;
        }

        rest = trim_separators_leading(rest);
        Some(PurePath::from_str(rest))
    }

    /// Join `path` onto `self`, returning an owned [`PurePathBuf`].
    ///
    /// If `path` is absolute, it replaces `self`.
    #[must_use]
    pub fn join<P: AsRef<PurePath> + ?Sized>(&self, path: &P) -> PurePathBuf {
        let other = path.as_ref();
        if other.is_absolute() || self.is_empty() {
            return PurePathBuf(String::from(other.as_str()));
        }
        if other.is_empty() {
            return self.to_owned();
        }
        let mut out = String::with_capacity(self.0.len() + 1 + other.0.len());
        out.push_str(&self.0);
        if !out.as_bytes().last().is_some_and(|&b| is_separator(b)) {
            out.push('/');
        }
        out.push_str(other.as_str());
        PurePathBuf(out)
    }

    /// Return a lexically normalized [`PurePathBuf`] using `/` separators.
    ///
    /// Collapses redundant separators and `.` segments, and resolves `..`
    /// segments against preceding segments (clamped at `/` for absolute paths).
    #[must_use]
    pub fn normalize(&self) -> PurePathBuf {
        let is_abs = self.is_absolute();
        let mut stack: Vec<&str> = Vec::new();
        for comp in self.components() {
            match comp {
                "/" => {}
                ".." => {
                    if let Some(&top) = stack.last() {
                        if top == ".." {
                            stack.push("..");
                        } else {
                            stack.pop();
                        }
                    } else if !is_abs {
                        stack.push("..");
                    }
                }
                seg => stack.push(seg),
            }
        }
        let mut out = String::new();
        if is_abs {
            out.push('/');
        }
        for (idx, seg) in stack.iter().enumerate() {
            if idx > 0 {
                out.push('/');
            }
            out.push_str(seg);
        }
        PurePathBuf(out)
    }

    /// Return a [`PurePathBuf`] with the final file name replaced by `file_name`.
    #[must_use]
    pub fn with_file_name(&self, file_name: &str) -> PurePathBuf {
        if self.file_name().is_some() {
            if let Some(parent) = self.parent() {
                return parent.join(PurePath::from_str(file_name));
            }
        }
        self.join(PurePath::from_str(file_name))
    }

    /// Return a [`PurePathBuf`] with the extension replaced by `extension`.
    ///
    /// Passing an empty `extension` removes any existing extension.
    #[must_use]
    pub fn with_extension(&self, extension: &str) -> PurePathBuf {
        let Some(stem) = self.file_stem() else {
            return self.to_owned();
        };
        let ext = extension.strip_prefix('.').unwrap_or(extension);
        if ext.is_empty() {
            return self.with_file_name(stem);
        }
        let mut name = String::with_capacity(stem.len() + 1 + ext.len());
        name.push_str(stem);
        name.push('.');
        name.push_str(ext);
        self.with_file_name(&name)
    }
}

fn advance_matching_segment<'a>(mut rest: &'a str, expected: &str) -> Option<&'a str> {
    loop {
        rest = trim_separators_leading(rest);
        if rest.is_empty() {
            return None;
        }
        let bytes = rest.as_bytes();
        let end = bytes
            .iter()
            .position(|&b| is_separator(b))
            .unwrap_or(bytes.len());
        let seg = &rest[..end];
        rest = &rest[end..];
        if seg == "." {
            continue;
        }
        return (seg == expected).then_some(rest);
    }
}

impl PartialEq for PurePath {
    fn eq(&self, other: &Self) -> bool {
        self.components().eq(other.components())
    }
}

impl Eq for PurePath {}

impl Hash for PurePath {
    fn hash<H: Hasher>(&self, state: &mut H) {
        for comp in self.components() {
            comp.hash(state);
        }
    }
}

impl PartialOrd for PurePath {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for PurePath {
    fn cmp(&self, other: &Self) -> Ordering {
        self.components().cmp(other.components())
    }
}

impl AsRef<PurePath> for PurePath {
    fn as_ref(&self) -> &PurePath {
        self
    }
}

impl AsRef<PurePath> for str {
    fn as_ref(&self) -> &PurePath {
        PurePath::from_str(self)
    }
}

impl AsRef<PurePath> for String {
    fn as_ref(&self) -> &PurePath {
        PurePath::from_str(self)
    }
}

impl AsRef<str> for PurePath {
    fn as_ref(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for PurePath {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl ToOwned for PurePath {
    type Owned = PurePathBuf;

    fn to_owned(&self) -> Self::Owned {
        PurePathBuf(String::from(&self.0))
    }
}

/// Owned lexical path buffer, analogous to `std::path::PathBuf`.
#[derive(Clone, Debug, Default)]
pub struct PurePathBuf(String);

impl PurePathBuf {
    /// Create an empty [`PurePathBuf`].
    #[must_use]
    pub const fn new() -> Self {
        Self(String::new())
    }

    /// Push `path` onto `self` in place.
    ///
    /// If `path` is absolute, it replaces `self`.
    pub fn push<P: AsRef<PurePath> + ?Sized>(&mut self, path: &P) {
        let joined = self.as_pure_path().join(path);
        *self = joined;
    }

    /// Return a borrowed [`PurePath`] view.
    #[must_use]
    pub fn as_pure_path(&self) -> &PurePath {
        PurePath::from_str(&self.0)
    }

    /// Consume `self` and return the inner [`String`].
    #[must_use]
    pub fn into_string(self) -> String {
        self.0
    }
}

impl Deref for PurePathBuf {
    type Target = PurePath;

    fn deref(&self) -> &Self::Target {
        PurePath::from_str(&self.0)
    }
}

impl Borrow<PurePath> for PurePathBuf {
    fn borrow(&self) -> &PurePath {
        self
    }
}

impl AsRef<PurePath> for PurePathBuf {
    fn as_ref(&self) -> &PurePath {
        self
    }
}

impl AsRef<str> for PurePathBuf {
    fn as_ref(&self) -> &str {
        &self.0
    }
}

impl PartialEq for PurePathBuf {
    fn eq(&self, other: &Self) -> bool {
        self.as_pure_path() == other.as_pure_path()
    }
}

impl Eq for PurePathBuf {}

impl Hash for PurePathBuf {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.as_pure_path().hash(state);
    }
}

impl PartialOrd for PurePathBuf {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for PurePathBuf {
    fn cmp(&self, other: &Self) -> Ordering {
        self.as_pure_path().cmp(other.as_pure_path())
    }
}

impl fmt::Display for PurePathBuf {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl From<&str> for PurePathBuf {
    fn from(value: &str) -> Self {
        Self(String::from(value))
    }
}

impl From<String> for PurePathBuf {
    fn from(value: String) -> Self {
        Self(value)
    }
}

impl From<&PurePath> for PurePathBuf {
    fn from(value: &PurePath) -> Self {
        value.to_owned()
    }
}

impl From<PurePathBuf> for String {
    fn from(value: PurePathBuf) -> Self {
        value.0
    }
}
