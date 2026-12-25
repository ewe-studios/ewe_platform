//! Zero-allocation Cascading Style Sheets (CSS) font-family stack parser and platform resolver.
//!
//! Text, input, and canvas surfaces share this module so measured and drawn widths match
//! across desktop, WebAssembly (WASM), and mobile targets.

use alloc::borrow::Cow;
use alloc::string::String;

/// One entry in a CSS `font-family` stack.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum FamilyName<'a> {
    /// System user interface font (`system-ui`, `ui-sans-serif`, `-apple-system`,
    /// `BlinkMacSystemFont`).
    SystemUi,
    /// Generic sans-serif font (`sans-serif`).
    SansSerif,
    /// Generic serif font (`serif`, `ui-serif`).
    Serif,
    /// Generic monospace font (`monospace`, `ui-monospace`).
    Monospace,
    /// Generic rounded font (`ui-rounded`).
    Rounded,
    /// Generic color emoji font (`emoji`).
    Emoji,
    /// Generic cursive font (`cursive`).
    Cursive,
    /// Generic fantasy font (`fantasy`).
    Fantasy,
    /// Installed or runtime-registered font family name.
    Named(&'a str),
}

/// Target platform for generic CSS font-family resolution.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FontPlatform {
    /// Apple macOS desktop.
    MacOs,
    /// Microsoft Windows desktop.
    Windows,
    /// Linux desktop.
    Linux,
    /// WebAssembly browser host.
    Web,
    /// Apple iOS mobile.
    Ios,
    /// Google Android mobile.
    Android,
}

impl FontPlatform {
    /// Return the compile-time platform for the active target.
    #[must_use]
    pub const fn current() -> Self {
        #[cfg(target_family = "wasm")]
        {
            Self::Web
        }
        #[cfg(all(not(target_family = "wasm"), target_os = "macos"))]
        {
            Self::MacOs
        }
        #[cfg(all(not(target_family = "wasm"), target_os = "windows"))]
        {
            Self::Windows
        }
        #[cfg(all(not(target_family = "wasm"), target_os = "ios"))]
        {
            Self::Ios
        }
        #[cfg(all(not(target_family = "wasm"), target_os = "android"))]
        {
            Self::Android
        }
        #[cfg(not(any(
            target_family = "wasm",
            target_os = "macos",
            target_os = "windows",
            target_os = "ios",
            target_os = "android",
        )))]
        {
            Self::Linux
        }
    }
}

const MACOS_SYSTEM_UI: &[&str] = &[".SystemUIFont", "SF Pro Text", "Helvetica Neue"];
const WINDOWS_SYSTEM_UI: &[&str] = &["Segoe UI", "Arial"];
const LINUX_SYSTEM_UI: &[&str] = &[
    "Adwaita Sans",
    "Cantarell",
    "Ubuntu",
    "Noto Sans",
    "DejaVu Sans",
    "Liberation Sans",
];
const ANDROID_SYSTEM_UI: &[&str] = &["Roboto", "Noto Sans", "sans-serif"];
const WEB_SYSTEM_UI: &[&str] = &["system-ui", "sans-serif"];

const MACOS_SANS_SERIF: &[&str] = &["Helvetica Neue", "Helvetica", "Arial"];
const WINDOWS_SANS_SERIF: &[&str] = &["Segoe UI", "Arial"];
const LINUX_SANS_SERIF: &[&str] = &["Noto Sans", "DejaVu Sans", "Liberation Sans"];
const ANDROID_SANS_SERIF: &[&str] = &["Roboto", "Noto Sans", "sans-serif"];
const WEB_SANS_SERIF: &[&str] = &["sans-serif"];

const MACOS_SERIF: &[&str] = &["Times New Roman", "Times", "Georgia"];
const WINDOWS_SERIF: &[&str] = &["Times New Roman", "Georgia"];
const LINUX_SERIF: &[&str] = &[
    "Noto Serif",
    "DejaVu Serif",
    "Liberation Serif",
    "Nimbus Roman",
];
const ANDROID_SERIF: &[&str] = &["Noto Serif", "Droid Serif", "serif"];
const WEB_SERIF: &[&str] = &["ui-serif", "serif"];

// Static monospace faces come first so fixed-width runs do not pick variable or
// Chinese, Japanese, and Korean (CJK) fallback faces with mismatched Latin widths.
const MACOS_MONOSPACE: &[&str] = &["Menlo", "SF Mono", "Monaco", "Courier New"];
const WINDOWS_MONOSPACE: &[&str] = &["Cascadia Mono", "Consolas", "Courier New"];
const LINUX_MONOSPACE: &[&str] = &[
    "DejaVu Sans Mono",
    "Noto Sans Mono",
    "Liberation Mono",
    "Ubuntu Mono",
    "Adwaita Mono",
    "Cantarell Mono",
];
const ANDROID_MONOSPACE: &[&str] = &["Roboto Mono", "Droid Sans Mono", "monospace"];
const WEB_MONOSPACE: &[&str] = &["ui-monospace", "monospace"];

const MACOS_ROUNDED: &[&str] = &["SF Pro Rounded", ".SystemUIFont"];
const WINDOWS_ROUNDED: &[&str] = &["Segoe UI"];
const LINUX_ROUNDED: &[&str] = &["Noto Sans", "DejaVu Sans"];
const ANDROID_ROUNDED: &[&str] = &["Roboto"];
const WEB_ROUNDED: &[&str] = &["ui-rounded", "system-ui", "sans-serif"];

const MACOS_EMOJI: &[&str] = &["Apple Color Emoji"];
const WINDOWS_EMOJI: &[&str] = &["Segoe UI Emoji"];
const LINUX_EMOJI: &[&str] = &["Noto Color Emoji", "EmojiOne Color", "Twemoji Mozilla"];
const WEB_EMOJI: &[&str] = &["emoji"];

const MACOS_CURSIVE: &[&str] = &["Snell Roundhand", "Comic Sans MS"];
const WINDOWS_CURSIVE: &[&str] = &["Comic Sans MS"];
const LINUX_CURSIVE: &[&str] = &["Comic Neue", "URW Chancery L"];
const ANDROID_CURSIVE: &[&str] = &["cursive"];
const WEB_CURSIVE: &[&str] = &["cursive"];

const MACOS_FANTASY: &[&str] = &["Papyrus", "Impact"];
const WINDOWS_FANTASY: &[&str] = &["Impact", "Papyrus"];
const LINUX_FANTASY: &[&str] = &["Impact", "DejaVu Serif"];
const ANDROID_FANTASY: &[&str] = &["fantasy"];
const WEB_FANTASY: &[&str] = &["fantasy"];

/// Return the ordered platform candidate names for a generic CSS font family.
///
/// Returns an empty slice for [`FamilyName::Named`].
#[must_use]
pub const fn generic_family_candidates(
    family: FamilyName<'_>,
    platform: FontPlatform,
) -> &'static [&'static str] {
    match (family, platform) {
        (FamilyName::SystemUi, FontPlatform::MacOs | FontPlatform::Ios) => MACOS_SYSTEM_UI,
        (FamilyName::SystemUi, FontPlatform::Windows) => WINDOWS_SYSTEM_UI,
        (FamilyName::SystemUi, FontPlatform::Linux) => LINUX_SYSTEM_UI,
        (FamilyName::SystemUi, FontPlatform::Android) => ANDROID_SYSTEM_UI,
        (FamilyName::SystemUi, FontPlatform::Web) => WEB_SYSTEM_UI,

        (FamilyName::SansSerif, FontPlatform::MacOs | FontPlatform::Ios) => MACOS_SANS_SERIF,
        (FamilyName::SansSerif, FontPlatform::Windows) => WINDOWS_SANS_SERIF,
        (FamilyName::SansSerif, FontPlatform::Linux) => LINUX_SANS_SERIF,
        (FamilyName::SansSerif, FontPlatform::Android) => ANDROID_SANS_SERIF,
        (FamilyName::SansSerif, FontPlatform::Web) => WEB_SANS_SERIF,

        (FamilyName::Serif, FontPlatform::MacOs | FontPlatform::Ios) => MACOS_SERIF,
        (FamilyName::Serif, FontPlatform::Windows) => WINDOWS_SERIF,
        (FamilyName::Serif, FontPlatform::Linux) => LINUX_SERIF,
        (FamilyName::Serif, FontPlatform::Android) => ANDROID_SERIF,
        (FamilyName::Serif, FontPlatform::Web) => WEB_SERIF,

        (FamilyName::Monospace, FontPlatform::MacOs | FontPlatform::Ios) => MACOS_MONOSPACE,
        (FamilyName::Monospace, FontPlatform::Windows) => WINDOWS_MONOSPACE,
        (FamilyName::Monospace, FontPlatform::Linux) => LINUX_MONOSPACE,
        (FamilyName::Monospace, FontPlatform::Android) => ANDROID_MONOSPACE,
        (FamilyName::Monospace, FontPlatform::Web) => WEB_MONOSPACE,

        (FamilyName::Rounded, FontPlatform::MacOs | FontPlatform::Ios) => MACOS_ROUNDED,
        (FamilyName::Rounded, FontPlatform::Windows) => WINDOWS_ROUNDED,
        (FamilyName::Rounded, FontPlatform::Linux) => LINUX_ROUNDED,
        (FamilyName::Rounded, FontPlatform::Android) => ANDROID_ROUNDED,
        (FamilyName::Rounded, FontPlatform::Web) => WEB_ROUNDED,

        (FamilyName::Emoji, FontPlatform::MacOs | FontPlatform::Ios) => MACOS_EMOJI,
        (FamilyName::Emoji, FontPlatform::Windows) => WINDOWS_EMOJI,
        (FamilyName::Emoji, FontPlatform::Linux | FontPlatform::Android) => LINUX_EMOJI,
        (FamilyName::Emoji, FontPlatform::Web) => WEB_EMOJI,

        (FamilyName::Cursive, FontPlatform::MacOs | FontPlatform::Ios) => MACOS_CURSIVE,
        (FamilyName::Cursive, FontPlatform::Windows) => WINDOWS_CURSIVE,
        (FamilyName::Cursive, FontPlatform::Linux) => LINUX_CURSIVE,
        (FamilyName::Cursive, FontPlatform::Android) => ANDROID_CURSIVE,
        (FamilyName::Cursive, FontPlatform::Web) => WEB_CURSIVE,

        (FamilyName::Fantasy, FontPlatform::MacOs | FontPlatform::Ios) => MACOS_FANTASY,
        (FamilyName::Fantasy, FontPlatform::Windows) => WINDOWS_FANTASY,
        (FamilyName::Fantasy, FontPlatform::Linux) => LINUX_FANTASY,
        (FamilyName::Fantasy, FontPlatform::Android) => ANDROID_FANTASY,
        (FamilyName::Fantasy, FontPlatform::Web) => WEB_FANTASY,

        (FamilyName::Named(_), _) => &[],
    }
}

/// Map a bare CSS keyword to a generic [`FamilyName`]. Quoted names stay [`FamilyName::Named`].
fn classify_family(name: &str, quoted: bool) -> FamilyName<'_> {
    const GENERIC: [(&str, FamilyName<'static>); 13] = [
        ("system-ui", FamilyName::SystemUi),
        ("ui-sans-serif", FamilyName::SystemUi),
        ("-apple-system", FamilyName::SystemUi),
        ("BlinkMacSystemFont", FamilyName::SystemUi),
        ("sans-serif", FamilyName::SansSerif),
        ("serif", FamilyName::Serif),
        ("ui-serif", FamilyName::Serif),
        ("monospace", FamilyName::Monospace),
        ("ui-monospace", FamilyName::Monospace),
        ("ui-rounded", FamilyName::Rounded),
        ("emoji", FamilyName::Emoji),
        ("cursive", FamilyName::Cursive),
        ("fantasy", FamilyName::Fantasy),
    ];
    if quoted {
        return FamilyName::Named(name);
    }
    GENERIC
        .iter()
        .find(|(keyword, _)| keyword.eq_ignore_ascii_case(name))
        .map_or(FamilyName::Named(name), |(_, family)| *family)
}

/// Return a zero-allocation iterator over the entries in a CSS `font-family` stack.
///
/// Quoted names preserve embedded commas and stay [`FamilyName::Named`] even when they match
/// a generic keyword. Use [`for_each_font_family`] when quoted backslash escapes must decode.
#[inline]
pub fn font_families(value: &str) -> impl Iterator<Item = FamilyName<'_>> {
    let mut rest = value;
    core::iter::from_fn(
        #[inline(always)]
        move || {
            loop {
                rest = trim_family_start(rest);
                if rest.is_empty() {
                    return None;
                }
                let (family, quoted) = if let Some(quote @ ('"' | '\'')) = rest.chars().next() {
                    let body = &rest[1..];
                    let end = body.find(quote).unwrap_or(body.len());
                    let after = body.get(end + 1..).unwrap_or("");
                    rest = after.find(',').map_or("", |index| &after[index + 1..]);
                    (trim_family_start(trim_family_end(&body[..end])), true)
                } else {
                    let end = rest.find(',').unwrap_or(rest.len());
                    let name = trim_family_end(&rest[..end]);
                    rest = rest.get(end + 1..).unwrap_or("");
                    (name, false)
                };
                if family.is_empty() {
                    continue;
                }
                return Some(classify_family(family, quoted));
            }
        },
    )
}

/// Visit each entry in a CSS `font-family` stack without heap allocation on the common path.
///
/// Only quoted names that contain backslash escapes allocate temporary decoded storage.
#[inline]
pub fn for_each_font_family(value: &str, mut resolve: impl FnMut(FamilyName<'_>)) {
    if value.is_empty() {
        return;
    }
    let mut rest = value;
    loop {
        rest = trim_family_start(rest);
        if rest.is_empty() {
            return;
        }
        let (family, quoted) = if let Some(quote @ ('"' | '\'')) = rest.chars().next() {
            let body = &rest[1..];
            let end = body.find(quote).unwrap_or(body.len());
            if body.as_bytes()[..end].contains(&b'\\') {
                rest = resolve_escaped_family(body, quote, &mut resolve);
                continue;
            }
            let after = body.get(end + 1..).unwrap_or("");
            rest = after.find(',').map_or("", |index| &after[index + 1..]);
            (trim_family_start(trim_family_end(&body[..end])), true)
        } else {
            let end = rest.find(',').unwrap_or(rest.len());
            let name = trim_family_end(&rest[..end]);
            rest = rest.get(end + 1..).unwrap_or("");
            (name, false)
        };
        if !family.is_empty() {
            resolve(classify_family(family, quoted));
        }
    }
}

/// Visit each resolved platform font candidate in priority order for `stack`.
pub fn for_each_platform_candidate(
    stack: &str,
    platform: FontPlatform,
    mut visit: impl FnMut(&str),
) {
    for_each_font_family(stack, |family| match family {
        FamilyName::Named(name) => visit(name),
        generic => {
            for candidate in generic_family_candidates(generic, platform) {
                visit(candidate);
            }
        }
    });
}

/// Return the first candidate in `stack` that satisfies `is_available`.
#[must_use]
pub fn resolve_primary_family(
    stack: &str,
    platform: FontPlatform,
    mut is_available: impl FnMut(&str) -> bool,
) -> Option<String> {
    let mut selected = None;
    for_each_platform_candidate(stack, platform, |candidate| {
        if selected.is_none() && is_available(candidate) {
            selected = Some(String::from(candidate));
        }
    });
    selected
}

/// Return the first platform family name for `stack` without checking installed fonts.
#[must_use]
pub fn first_platform_family(stack: &str, platform: FontPlatform) -> Option<Cow<'_, str>> {
    if !stack.contains('\\') {
        for family in font_families(stack) {
            match family {
                FamilyName::Named(name) => return Some(Cow::Borrowed(name)),
                generic => {
                    if let Some(first) = generic_family_candidates(generic, platform).first() {
                        return Some(Cow::Borrowed(*first));
                    }
                }
            }
        }
        return None;
    }

    let mut first = None;
    for_each_platform_candidate(stack, platform, |candidate| {
        if first.is_none() {
            first = Some(Cow::Owned(String::from(candidate)));
        }
    });
    first
}

/// Return `true` when `name` is a CSS Fonts 4 generic keyword or Apple/Blink system keyword.
#[must_use]
pub fn is_css_generic_keyword(name: &str) -> bool {
    const KEYWORDS: [&str; 15] = [
        "serif",
        "sans-serif",
        "monospace",
        "cursive",
        "fantasy",
        "system-ui",
        "ui-serif",
        "ui-sans-serif",
        "ui-monospace",
        "ui-rounded",
        "math",
        "emoji",
        "fangsong",
        "-apple-system",
        "BlinkMacSystemFont",
    ];
    KEYWORDS
        .iter()
        .any(|keyword| keyword.eq_ignore_ascii_case(name))
}

#[inline]
fn trim_family_start(value: &str) -> &str {
    let value = value.trim_ascii_start();
    if value
        .as_bytes()
        .first()
        .is_some_and(|byte| !byte.is_ascii() || *byte == 0x0b)
    {
        value.trim_start()
    } else {
        value
    }
}

#[inline]
fn trim_family_end(value: &str) -> &str {
    let value = value.trim_ascii_end();
    if value
        .as_bytes()
        .last()
        .is_some_and(|byte| !byte.is_ascii() || *byte == 0x0b)
    {
        value.trim_end()
    } else {
        value
    }
}

#[cold]
fn resolve_escaped_family<'a>(
    body: &'a str,
    quote: char,
    resolve: &mut impl FnMut(FamilyName<'_>),
) -> &'a str {
    let (name, after) = unquote_family(body, quote);
    if !name.is_empty() {
        resolve(FamilyName::Named(&name));
    }
    after.find(',').map_or("", |index| &after[index + 1..])
}

fn unquote_family(body: &str, quote: char) -> (Cow<'_, str>, &str) {
    let mut escaped = false;
    let mut has_escapes = false;
    let mut end = body.len();
    let mut after = "";
    for (index, ch) in body.char_indices() {
        if escaped {
            escaped = false;
            continue;
        }
        if ch == '\\' {
            escaped = true;
            has_escapes = true;
        } else if ch == quote {
            end = index;
            after = &body[index + ch.len_utf8()..];
            break;
        }
    }
    let raw = &body[..end];
    if !has_escapes {
        return (Cow::Borrowed(raw.trim()), after);
    }
    let mut decoded = String::with_capacity(raw.len());
    let mut chars = raw.chars();
    while let Some(ch) = chars.next() {
        if ch == '\\' {
            match chars.next() {
                Some(next) => decoded.push(next),
                None => decoded.push('\\'),
            }
        } else {
            decoded.push(ch);
        }
    }
    let trimmed = decoded.trim();
    if trimmed.len() == decoded.len() {
        (Cow::Owned(decoded), after)
    } else {
        (Cow::Owned(String::from(trimmed)), after)
    }
}
