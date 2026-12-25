//! Theme color viewer data, filtering rules, and checkerboard rendering.

use alloc::{
    borrow::{Cow, ToOwned},
    collections::BTreeSet,
    format,
    string::String,
    vec,
    vec::Vec,
};

use foundation_ui_traits::{
    drawing::{Drawing, DrawingCommand, DrawingFit, DrawingMark},
    Html, HtmlText,
};

/// Ordered theme category names shown in the sidebar and sample panes.
pub const THEME_CATEGORIES: &[&str] = &[
    "Global",
    "Primary",
    "Secondary",
    "Accent",
    "Base",
    "Chart",
    "Danger",
    "Info",
    "Input",
    "List",
    "Muted",
    "Sidebar",
    "Skeleton",
    "Slider",
    "Success",
    "Switch",
    "Tab",
    "Tab Bar",
    "Table",
    "Warning",
];

/// An eight-bit red, green, blue, and alpha color value.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct RgbaColor {
    /// Red byte.
    pub r: u8,
    /// Green byte.
    pub g: u8,
    /// Blue byte.
    pub b: u8,
    /// Alpha byte.
    pub a: u8,
}

impl RgbaColor {
    /// Create an opaque color from red, green, and blue bytes.
    #[must_use]
    pub const fn rgb(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b, a: 255 }
    }

    /// Create a color from red, green, blue, and alpha bytes.
    #[must_use]
    pub const fn rgba(r: u8, g: u8, b: u8, a: u8) -> Self {
        Self { r, g, b, a }
    }

    /// Return the rounded eight-bit channels used for value comparison.
    #[must_use]
    pub const fn rounded_bytes(self) -> [u8; 4] {
        [self.r, self.g, self.b, self.a]
    }

    /// Format the color in lowercase hexadecimal without a leading number sign.
    #[must_use]
    pub fn hex_digits(self) -> String {
        if self.a == 255 {
            format!("{:02x}{:02x}{:02x}", self.r, self.g, self.b)
        } else {
            format!("{:02x}{:02x}{:02x}{:02x}", self.r, self.g, self.b, self.a)
        }
    }

    /// Format the color as a CSS hexadecimal string with a leading number sign.
    #[must_use]
    pub fn hex(self) -> String {
        format!("#{}", self.hex_digits())
    }

    /// Convert to packed `0xRRGGBBAA` bytes for drawing marks.
    #[must_use]
    pub const fn to_u32(self) -> u32 {
        ((self.r as u32) << 24)
            | ((self.g as u32) << 16)
            | ((self.b as u32) << 8)
            | (self.a as u32)
    }
}

/// Convert normalized floating-point channels into truncated display hexadecimal.
#[must_use]
pub fn format_truncated_hex(r: f32, g: f32, b: f32, a: f32) -> String {
    let byte = |channel: f32| -> u8 {
        let scaled = channel.clamp(0.0, 1.0) * 255.0;
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "Channel is clamped to [0.0, 1.0] before scaling by 255.0"
        )]
        let value = scaled as u8;
        value
    };
    RgbaColor::rgba(byte(r), byte(g), byte(b), byte(a)).hex()
}

/// Convert normalized floating-point channels into rounded eight-bit comparison bytes.
#[must_use]
pub fn rounded_channel_bytes(r: f32, g: f32, b: f32, a: f32) -> [u8; 4] {
    let byte = |channel: f32| -> u8 {
        let scaled = channel.clamp(0.0, 1.0) * 255.0 + 0.5;
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "Channel is clamped to [0.0, 1.0] before rounding to a byte"
        )]
        let value = scaled as u8;
        value
    };
    [byte(r), byte(g), byte(b), byte(a)]
}

/// One color entry inside a theme category.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ThemeColorEntry {
    /// Category name.
    pub category: &'static str,
    /// Display entry name.
    pub name: &'static str,
    /// Stable slug used in node identifiers.
    pub slug: &'static str,
    /// Resolved color value.
    pub color: RgbaColor,
    /// True when the color comes from a fallback role instead of an explicit definition.
    pub inherited: bool,
}

/// A named theme definition with ordered color entries.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ThemeColorSpec {
    /// Stable identifier.
    pub id: &'static str,
    /// Display theme name.
    pub name: &'static str,
    /// True when the theme uses dark mode polarity.
    pub is_dark: bool,
    /// Ordered entries across all categories.
    pub entries: &'static [ThemeColorEntry],
}

/// One filtered category group ready for sidebar or sample pane rendering.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FilteredThemeGroup {
    /// Category name.
    pub name: &'static str,
    /// Stable category slug.
    pub slug: &'static str,
    /// Matching entries in order.
    pub entries: Vec<ThemeColorEntry>,
}

const fn e(
    category: &'static str,
    name: &'static str,
    slug: &'static str,
    color: RgbaColor,
) -> ThemeColorEntry {
    ThemeColorEntry {
        category,
        name,
        slug,
        color,
        inherited: false,
    }
}

const fn inh(
    category: &'static str,
    name: &'static str,
    slug: &'static str,
    color: RgbaColor,
) -> ThemeColorEntry {
    ThemeColorEntry {
        category,
        name,
        slug,
        color,
        inherited: true,
    }
}

const LIGHT_ENTRIES: &[ThemeColorEntry] = &[
    // Global (6)
    e("Global", "Background", "global-background", RgbaColor::rgb(0xff, 0xff, 0xff)),
    e("Global", "Border", "global-border", RgbaColor::rgb(0xe5, 0xe5, 0xe5)),
    e("Global", "Foreground", "global-foreground", RgbaColor::rgb(0x0a, 0x0a, 0x0a)),
    e("Global", "Link", "global-link", RgbaColor::rgb(0x0a, 0x0a, 0x0a)),
    e("Global", "Overlay", "global-overlay", RgbaColor::rgba(0x00, 0x00, 0x00, 0x0d)),
    e("Global", "Ring", "global-ring", RgbaColor::rgb(0xa3, 0xa3, 0xa3)),
    // Primary (4)
    e("Primary", "Active Background", "primary-active-background", RgbaColor::rgb(0x0a, 0x0a, 0x0a)),
    e("Primary", "Background", "primary-background", RgbaColor::rgb(0x17, 0x17, 0x17)),
    e("Primary", "Foreground", "primary-foreground", RgbaColor::rgb(0xfa, 0xfa, 0xfa)),
    e("Primary", "Hover Background", "primary-hover-background", RgbaColor::rgb(0x26, 0x26, 0x26)),
    // Secondary (4)
    e("Secondary", "Active Background", "secondary-active-background", RgbaColor::rgb(0xd4, 0xd4, 0xd4)),
    e("Secondary", "Background", "secondary-background", RgbaColor::rgb(0xe5, 0xe5, 0xe5)),
    e("Secondary", "Foreground", "secondary-foreground", RgbaColor::rgb(0x17, 0x17, 0x17)),
    e("Secondary", "Hover Background", "secondary-hover-background", RgbaColor::rgb(0xe5, 0xe5, 0xe5)),
    // Accent (2)
    e("Accent", "Background", "accent-background", RgbaColor::rgb(0xf5, 0xf5, 0xf5)),
    e("Accent", "Foreground", "accent-foreground", RgbaColor::rgb(0x17, 0x17, 0x17)),
    // Base (12)
    e("Base", "Blue", "base-blue", RgbaColor::rgb(0x25, 0x63, 0xeb)),
    e("Base", "Blue Light", "base-blue-light", RgbaColor::rgb(0x60, 0xa5, 0xfa)),
    e("Base", "Cyan", "base-cyan", RgbaColor::rgb(0x07, 0x91, 0xb2)),
    e("Base", "Cyan Light", "base-cyan-light", RgbaColor::rgb(0x22, 0xd3, 0xee)),
    e("Base", "Green", "base-green", RgbaColor::rgb(0x15, 0xa3, 0x4a)),
    e("Base", "Green Light", "base-green-light", RgbaColor::rgb(0x4a, 0xde, 0x7f)),
    e("Base", "Magenta", "base-magenta", RgbaColor::rgb(0x92, 0x32, 0xea)),
    e("Base", "Magenta Light", "base-magenta-light", RgbaColor::rgb(0xc0, 0x84, 0xfc)),
    e("Base", "Red", "base-red", RgbaColor::rgb(0xdc, 0x26, 0x26)),
    e("Base", "Red Light", "base-red-light", RgbaColor::rgb(0xf8, 0x70, 0x70)),
    e("Base", "Yellow", "base-yellow", RgbaColor::rgb(0xca, 0x8a, 0x03)),
    e("Base", "Yellow Light", "base-yellow-light", RgbaColor::rgb(0xfa, 0xcc, 0x14)),
    // Chart (8)
    e("Chart", "Bearish", "chart-bearish", RgbaColor::rgb(0xdc, 0x26, 0x26)),
    e("Chart", "Bullish", "chart-bullish", RgbaColor::rgb(0x15, 0xa3, 0x4a)),
    e("Chart", "Color 1", "chart-color-1", RgbaColor::rgb(0x93, 0xc5, 0xfd)),
    e("Chart", "Color 2", "chart-color-2", RgbaColor::rgb(0x3a, 0x82, 0xf6)),
    e("Chart", "Color 3", "chart-color-3", RgbaColor::rgb(0x25, 0x63, 0xeb)),
    e("Chart", "Color 4", "chart-color-4", RgbaColor::rgb(0x1c, 0x4d, 0xd8)),
    e("Chart", "Color 5", "chart-color-5", RgbaColor::rgb(0x1d, 0x3f, 0xaf)),
    e("Chart", "Grid", "chart-grid", RgbaColor::rgba(0xe5, 0xe5, 0xe5, 0x99)),
    // Danger (2)
    e("Danger", "Background", "danger-background", RgbaColor::rgb(0xef, 0x43, 0x43)),
    e("Danger", "Foreground", "danger-foreground", RgbaColor::rgb(0xfa, 0xfa, 0xfa)),
    // Info (2)
    e("Info", "Background", "info-background", RgbaColor::rgb(0x05, 0xb6, 0xd4)),
    e("Info", "Foreground", "info-foreground", RgbaColor::rgb(0xfa, 0xfa, 0xfa)),
    // Input (3)
    e("Input", "Border", "input-border", RgbaColor::rgb(0xe5, 0xe5, 0xe5)),
    e("Input", "Caret", "input-caret", RgbaColor::rgb(0x0a, 0x0a, 0x0a)),
    e("Input", "Selection", "input-selection", RgbaColor::rgba(0x54, 0xa0, 0xfc, 0x4d)),
    // List (7)
    e("List", "Active Background", "list-active-background", RgbaColor::rgba(0xbf, 0xdb, 0xfe, 0x33)),
    e("List", "Active Border", "list-active-border", RgbaColor::rgb(0x60, 0xa5, 0xfa)),
    e("List", "Background", "list-background", RgbaColor::rgb(0xff, 0xff, 0xff)),
    e("List", "Even Background", "list-even-background", RgbaColor::rgb(0xfa, 0xfa, 0xfa)),
    e("List", "Head Background", "list-head-background", RgbaColor::rgb(0xfa, 0xfa, 0xfa)),
    e("List", "Highlight Foreground", "list-highlight-foreground", RgbaColor::rgb(0x25, 0x63, 0xeb)),
    e("List", "Hover Background", "list-hover-background", RgbaColor::rgb(0xf5, 0xf5, 0xf5)),
    // Muted (2)
    e("Muted", "Background", "muted-background", RgbaColor::rgb(0xf5, 0xf5, 0xf5)),
    e("Muted", "Foreground", "muted-foreground", RgbaColor::rgb(0x73, 0x73, 0x73)),
    // Sidebar (7)
    e("Sidebar", "Accent Background", "sidebar-accent-background", RgbaColor::rgb(0xe5, 0xe5, 0xe5)),
    e("Sidebar", "Accent Foreground", "sidebar-accent-foreground", RgbaColor::rgb(0x17, 0x17, 0x17)),
    e("Sidebar", "Background", "sidebar-background", RgbaColor::rgb(0xfa, 0xfa, 0xfa)),
    e("Sidebar", "Border", "sidebar-border", RgbaColor::rgb(0xe5, 0xe5, 0xe5)),
    e("Sidebar", "Foreground", "sidebar-foreground", RgbaColor::rgb(0x17, 0x17, 0x17)),
    e("Sidebar", "Primary Background", "sidebar-primary-background", RgbaColor::rgb(0x17, 0x17, 0x17)),
    e("Sidebar", "Primary Foreground", "sidebar-primary-foreground", RgbaColor::rgb(0xfa, 0xfa, 0xfa)),
    // Skeleton (1)
    e("Skeleton", "Background", "skeleton-background", RgbaColor::rgb(0xf5, 0xf5, 0xf5)),
    // Slider (2)
    e("Slider", "Bar", "slider-bar", RgbaColor::rgb(0x17, 0x17, 0x17)),
    e("Slider", "Thumb", "slider-thumb", RgbaColor::rgb(0xff, 0xff, 0xff)),
    // Success (2)
    e("Success", "Background", "success-background", RgbaColor::rgb(0x21, 0xc5, 0x5e)),
    e("Success", "Foreground", "success-foreground", RgbaColor::rgb(0xfa, 0xfa, 0xfa)),
    // Switch (1 explicit + 1 inherited)
    e("Switch", "Background", "switch-background", RgbaColor::rgb(0xd4, 0xd4, 0xd4)),
    inh("Switch", "Thumb", "switch-thumb", RgbaColor::rgb(0xff, 0xff, 0xff)),
    // Tab (4)
    e("Tab", "Active Background", "tab-active-background", RgbaColor::rgb(0xff, 0xff, 0xff)),
    e("Tab", "Active Foreground", "tab-active-foreground", RgbaColor::rgb(0x17, 0x17, 0x17)),
    e("Tab", "Background", "tab-background", RgbaColor::rgba(0x00, 0x00, 0x00, 0x00)),
    e("Tab", "Foreground", "tab-foreground", RgbaColor::rgb(0x40, 0x40, 0x40)),
    // Tab Bar (2)
    e("Tab Bar", "Background", "tab-bar-background", RgbaColor::rgb(0xf5, 0xf5, 0xf5)),
    e("Tab Bar", "Segmented Background", "tab-bar-segmented-background", RgbaColor::rgb(0xf5, 0xf5, 0xf5)),
    // Table (8)
    e("Table", "Active Background", "table-active-background", RgbaColor::rgba(0xbf, 0xdb, 0xfe, 0x33)),
    e("Table", "Active Border", "table-active-border", RgbaColor::rgb(0x60, 0xa5, 0xfa)),
    e("Table", "Background", "table-background", RgbaColor::rgb(0xff, 0xff, 0xff)),
    e("Table", "Even Background", "table-even-background", RgbaColor::rgb(0xfa, 0xfa, 0xfa)),
    e("Table", "Head Background", "table-head-background", RgbaColor::rgb(0xfa, 0xfa, 0xfa)),
    e("Table", "Head Foreground", "table-head-foreground", RgbaColor::rgb(0x73, 0x73, 0x73)),
    e("Table", "Hover Background", "table-hover-background", RgbaColor::rgb(0xf5, 0xf5, 0xf5)),
    e("Table", "Row Border", "table-row-border", RgbaColor::rgba(0xe5, 0xe5, 0xe5, 0xb3)),
    // Warning (2)
    e("Warning", "Background", "warning-background", RgbaColor::rgb(0xea, 0xb2, 0x07)),
    e("Warning", "Foreground", "warning-foreground", RgbaColor::rgb(0xfa, 0xfa, 0xfa)),
];

const DARK_ENTRIES: &[ThemeColorEntry] = &[
    // Global
    e("Global", "Background", "global-background", RgbaColor::rgb(0x0a, 0x0a, 0x0a)),
    e("Global", "Border", "global-border", RgbaColor::rgb(0x26, 0x26, 0x26)),
    e("Global", "Foreground", "global-foreground", RgbaColor::rgb(0xfa, 0xfa, 0xfa)),
    e("Global", "Link", "global-link", RgbaColor::rgb(0xfa, 0xfa, 0xfa)),
    e("Global", "Overlay", "global-overlay", RgbaColor::rgba(0xff, 0xff, 0xff, 0x0d)),
    e("Global", "Ring", "global-ring", RgbaColor::rgb(0x52, 0x52, 0x52)),
    // Primary
    e("Primary", "Active Background", "primary-active-background", RgbaColor::rgb(0xe5, 0xe5, 0xe5)),
    e("Primary", "Background", "primary-background", RgbaColor::rgb(0xfa, 0xfa, 0xfa)),
    e("Primary", "Foreground", "primary-foreground", RgbaColor::rgb(0x17, 0x17, 0x17)),
    e("Primary", "Hover Background", "primary-hover-background", RgbaColor::rgb(0xd4, 0xd4, 0xd4)),
    // Secondary
    e("Secondary", "Active Background", "secondary-active-background", RgbaColor::rgb(0x40, 0x40, 0x40)),
    e("Secondary", "Background", "secondary-background", RgbaColor::rgb(0x26, 0x26, 0x26)),
    e("Secondary", "Foreground", "secondary-foreground", RgbaColor::rgb(0xfa, 0xfa, 0xfa)),
    e("Secondary", "Hover Background", "secondary-hover-background", RgbaColor::rgb(0x26, 0x26, 0x26)),
    // Accent
    e("Accent", "Background", "accent-background", RgbaColor::rgb(0x26, 0x26, 0x26)),
    e("Accent", "Foreground", "accent-foreground", RgbaColor::rgb(0xfa, 0xfa, 0xfa)),
    // Base
    e("Base", "Blue", "base-blue", RgbaColor::rgb(0x3b, 0x82, 0xf6)),
    e("Base", "Blue Light", "base-blue-light", RgbaColor::rgb(0x93, 0xc5, 0xfd)),
    e("Base", "Cyan", "base-cyan", RgbaColor::rgb(0x06, 0xb6, 0xd4)),
    e("Base", "Cyan Light", "base-cyan-light", RgbaColor::rgb(0x67, 0xe8, 0xf9)),
    e("Base", "Green", "base-green", RgbaColor::rgb(0x22, 0xc5, 0x5e)),
    e("Base", "Green Light", "base-green-light", RgbaColor::rgb(0x86, 0xef, 0xac)),
    e("Base", "Magenta", "base-magenta", RgbaColor::rgb(0xa8, 0x55, 0xf7)),
    e("Base", "Magenta Light", "base-magenta-light", RgbaColor::rgb(0xd8, 0xb4, 0xfe)),
    e("Base", "Red", "base-red", RgbaColor::rgb(0xef, 0x44, 0x44)),
    e("Base", "Red Light", "base-red-light", RgbaColor::rgb(0xfc, 0xa5, 0xa5)),
    e("Base", "Yellow", "base-yellow", RgbaColor::rgb(0xea, 0xb3, 0x08)),
    e("Base", "Yellow Light", "base-yellow-light", RgbaColor::rgb(0xfd, 0xe0, 0x47)),
    // Chart
    e("Chart", "Bearish", "chart-bearish", RgbaColor::rgb(0xef, 0x44, 0x44)),
    e("Chart", "Bullish", "chart-bullish", RgbaColor::rgb(0x22, 0xc5, 0x5e)),
    e("Chart", "Color 1", "chart-color-1", RgbaColor::rgb(0x93, 0xc5, 0xfd)),
    e("Chart", "Color 2", "chart-color-2", RgbaColor::rgb(0x3b, 0x82, 0xf6)),
    e("Chart", "Color 3", "chart-color-3", RgbaColor::rgb(0x25, 0x63, 0xeb)),
    e("Chart", "Color 4", "chart-color-4", RgbaColor::rgb(0x1d, 0x4e, 0xd8)),
    e("Chart", "Color 5", "chart-color-5", RgbaColor::rgb(0x1e, 0x40, 0xaf)),
    e("Chart", "Grid", "chart-grid", RgbaColor::rgba(0x26, 0x26, 0x26, 0x99)),
    // Danger
    e("Danger", "Background", "danger-background", RgbaColor::rgb(0xdc, 0x26, 0x26)),
    e("Danger", "Foreground", "danger-foreground", RgbaColor::rgb(0xfa, 0xfa, 0xfa)),
    // Info
    e("Info", "Background", "info-background", RgbaColor::rgb(0x08, 0x91, 0xb2)),
    e("Info", "Foreground", "info-foreground", RgbaColor::rgb(0xfa, 0xfa, 0xfa)),
    // Input
    e("Input", "Border", "input-border", RgbaColor::rgb(0x26, 0x26, 0x26)),
    e("Input", "Caret", "input-caret", RgbaColor::rgb(0xfa, 0xfa, 0xfa)),
    e("Input", "Selection", "input-selection", RgbaColor::rgba(0x54, 0xa0, 0xfc, 0x4d)),
    // List
    e("List", "Active Background", "list-active-background", RgbaColor::rgba(0x3b, 0x82, 0xf6, 0x33)),
    e("List", "Active Border", "list-active-border", RgbaColor::rgb(0x60, 0xa5, 0xfa)),
    e("List", "Background", "list-background", RgbaColor::rgb(0x0a, 0x0a, 0x0a)),
    e("List", "Even Background", "list-even-background", RgbaColor::rgb(0x17, 0x17, 0x17)),
    e("List", "Head Background", "list-head-background", RgbaColor::rgb(0x17, 0x17, 0x17)),
    e("List", "Highlight Foreground", "list-highlight-foreground", RgbaColor::rgb(0x60, 0xa5, 0xfa)),
    e("List", "Hover Background", "list-hover-background", RgbaColor::rgb(0x26, 0x26, 0x26)),
    // Muted
    e("Muted", "Background", "muted-background", RgbaColor::rgb(0x26, 0x26, 0x26)),
    e("Muted", "Foreground", "muted-foreground", RgbaColor::rgb(0xa3, 0xa3, 0xa3)),
    // Sidebar
    e("Sidebar", "Accent Background", "sidebar-accent-background", RgbaColor::rgb(0x26, 0x26, 0x26)),
    e("Sidebar", "Accent Foreground", "sidebar-accent-foreground", RgbaColor::rgb(0xfa, 0xfa, 0xfa)),
    e("Sidebar", "Background", "sidebar-background", RgbaColor::rgb(0x17, 0x17, 0x17)),
    e("Sidebar", "Border", "sidebar-border", RgbaColor::rgb(0x26, 0x26, 0x26)),
    e("Sidebar", "Foreground", "sidebar-foreground", RgbaColor::rgb(0xfa, 0xfa, 0xfa)),
    e("Sidebar", "Primary Background", "sidebar-primary-background", RgbaColor::rgb(0xfa, 0xfa, 0xfa)),
    e("Sidebar", "Primary Foreground", "sidebar-primary-foreground", RgbaColor::rgb(0x17, 0x17, 0x17)),
    // Skeleton
    e("Skeleton", "Background", "skeleton-background", RgbaColor::rgb(0x26, 0x26, 0x26)),
    // Slider
    e("Slider", "Bar", "slider-bar", RgbaColor::rgb(0xfa, 0xfa, 0xfa)),
    e("Slider", "Thumb", "slider-thumb", RgbaColor::rgb(0x0a, 0x0a, 0x0a)),
    // Success
    e("Success", "Background", "success-background", RgbaColor::rgb(0x16, 0xa3, 0x4a)),
    e("Success", "Foreground", "success-foreground", RgbaColor::rgb(0xfa, 0xfa, 0xfa)),
    // Switch
    e("Switch", "Background", "switch-background", RgbaColor::rgb(0x40, 0x40, 0x40)),
    inh("Switch", "Thumb", "switch-thumb", RgbaColor::rgb(0xff, 0xff, 0xff)),
    // Tab
    e("Tab", "Active Background", "tab-active-background", RgbaColor::rgb(0x0a, 0x0a, 0x0a)),
    e("Tab", "Active Foreground", "tab-active-foreground", RgbaColor::rgb(0xfa, 0xfa, 0xfa)),
    e("Tab", "Background", "tab-background", RgbaColor::rgba(0x00, 0x00, 0x00, 0x00)),
    e("Tab", "Foreground", "tab-foreground", RgbaColor::rgb(0xd4, 0xd4, 0xd4)),
    // Tab Bar
    e("Tab Bar", "Background", "tab-bar-background", RgbaColor::rgb(0x17, 0x17, 0x17)),
    e("Tab Bar", "Segmented Background", "tab-bar-segmented-background", RgbaColor::rgb(0x17, 0x17, 0x17)),
    // Table
    e("Table", "Active Background", "table-active-background", RgbaColor::rgba(0x3b, 0x82, 0xf6, 0x33)),
    e("Table", "Active Border", "table-active-border", RgbaColor::rgb(0x60, 0xa5, 0xfa)),
    e("Table", "Background", "table-background", RgbaColor::rgb(0x0a, 0x0a, 0x0a)),
    e("Table", "Even Background", "table-even-background", RgbaColor::rgb(0x17, 0x17, 0x17)),
    e("Table", "Head Background", "table-head-background", RgbaColor::rgb(0x17, 0x17, 0x17)),
    e("Table", "Head Foreground", "table-head-foreground", RgbaColor::rgb(0xa3, 0xa3, 0xa3)),
    e("Table", "Hover Background", "table-hover-background", RgbaColor::rgb(0x26, 0x26, 0x26)),
    e("Table", "Row Border", "table-row-border", RgbaColor::rgba(0x26, 0x26, 0x26, 0xb3)),
    // Warning
    e("Warning", "Background", "warning-background", RgbaColor::rgb(0xca, 0x8a, 0x04)),
    e("Warning", "Foreground", "warning-foreground", RgbaColor::rgb(0xfa, 0xfa, 0xfa)),
];

/// Built-in themes sorted alphabetically without regard to letter case.
pub const BUILTIN_THEMES: &[ThemeColorSpec] = &[
    ThemeColorSpec {
        id: "default-dark",
        name: "Default Dark",
        is_dark: true,
        entries: DARK_ENTRIES,
    },
    ThemeColorSpec {
        id: "default-light",
        name: "Default Light",
        is_dark: false,
        entries: LIGHT_ENTRIES,
    },
];

/// Controlled state for exploring, filtering, previewing, and applying theme colors.
#[derive(Clone, Debug)]
pub struct ThemeColorCatalog {
    themes: Cow<'static, [ThemeColorSpec]>,
    active_index: usize,
    preview_index: usize,
    query: String,
    inherited_colors: bool,
    expand_all: bool,
    expanded: BTreeSet<Cow<'static, str>>,
    value_filter: Option<[u8; 4]>,
}

impl Default for ThemeColorCatalog {
    fn default() -> Self {
        Self::new(BUILTIN_THEMES, 1)
    }
}

impl ThemeColorCatalog {
    /// Create a catalog over the supplied themes, with `active_index` initially applied and previewed.
    #[must_use]
    pub fn new(themes: &'static [ThemeColorSpec], active_index: usize) -> Self {
        let mut expanded = BTreeSet::new();
        expanded.insert(Cow::Borrowed("Global"));
        let bounded = if themes.is_empty() {
            0
        } else {
            active_index.min(themes.len() - 1)
        };
        Self {
            themes: Cow::Borrowed(themes),
            active_index: bounded,
            preview_index: bounded,
            query: String::new(),
            inherited_colors: false,
            expand_all: false,
            expanded,
            value_filter: None,
        }
    }

    /// Return all themes sorted alphabetically without regard to letter case.
    #[must_use]
    pub fn sorted_themes(&self) -> Vec<(usize, &ThemeColorSpec)> {
        let mut items: Vec<(usize, &ThemeColorSpec)> = self.themes.iter().enumerate().collect();
        items.sort_by(|left, right| {
            left.1
                .name
                .to_ascii_lowercase()
                .cmp(&right.1.name.to_ascii_lowercase())
        });
        items
    }

    /// Return the currently applied theme.
    #[must_use]
    pub fn active_theme(&self) -> &ThemeColorSpec {
        &self.themes[self.active_index]
    }

    /// Return the currently previewed theme.
    #[must_use]
    pub fn preview_theme(&self) -> &ThemeColorSpec {
        &self.themes[self.preview_index]
    }

    /// Return the active theme index.
    #[must_use]
    pub const fn active_index(&self) -> usize {
        self.active_index
    }

    /// Return the preview theme index.
    #[must_use]
    pub const fn preview_index(&self) -> usize {
        self.preview_index
    }

    /// Return the active search query.
    #[must_use]
    pub fn query(&self) -> &str {
        &self.query
    }

    /// Return whether inherited entries are visible without a value filter.
    #[must_use]
    pub const fn inherited_colors(&self) -> bool {
        self.inherited_colors
    }

    /// Return whether the Expand All option is active.
    #[must_use]
    pub const fn expand_all_enabled(&self) -> bool {
        self.expand_all
    }

    /// Return the active value filter bytes, if any.
    #[must_use]
    pub const fn value_filter(&self) -> Option<[u8; 4]> {
        self.value_filter
    }

    /// Preview a theme by identifier without changing the active theme.
    /// Confirming another preview clears any active value filter and keeps Search.
    pub fn preview_by_id(&mut self, id: &str) -> bool {
        let Some(index) = self.themes.iter().position(|theme| theme.id == id) else {
            return false;
        };
        self.preview_index = index;
        self.value_filter = None;
        true
    }

    /// Apply the preview theme to the active theme. Return false if already active.
    pub fn apply_preview(&mut self) -> bool {
        if self.active_index == self.preview_index {
            return false;
        }
        self.active_index = self.preview_index;
        true
    }

    /// Update the category and value search query.
    pub fn set_query(&mut self, query: impl Into<String>) {
        self.query = query.into();
    }

    /// Toggle whether inherited entries appear when no value filter is active.
    pub const fn toggle_inherited_colors(&mut self) {
        self.inherited_colors = !self.inherited_colors;
    }

    /// Set whether all categories are expanded.
    pub fn set_expand_all(&mut self, expand: bool) {
        self.expand_all = expand;
        self.expanded.clear();
        if expand {
            for &category in THEME_CATEGORIES {
                self.expanded.insert(Cow::Borrowed(category));
            }
        }
    }

    /// Toggle one category's expansion state.
    pub fn toggle_category(&mut self, category: &str) {
        if self.expanded.contains(category) {
            self.expanded.remove(category);
            self.expand_all = false;
        } else if let Some(&known) = THEME_CATEGORIES.iter().find(|&&name| name == category) {
            self.expanded.insert(Cow::Borrowed(known));
        }
    }

    /// Return whether `category` is currently expanded.
    #[must_use]
    pub fn is_expanded(&self, category: &str) -> bool {
        self.expand_all || self.expanded.contains(category)
    }

    /// Restrict entries to colors with the same rounded eight-bit channels.
    pub const fn filter_by_value(&mut self, rgba: [u8; 4]) {
        self.value_filter = Some(rgba);
    }

    /// Clear any color value filter while preserving search and inherited settings.
    pub const fn show_all_values(&mut self) {
        self.value_filter = None;
    }

    /// Return filtered groups for the preview theme in canonical category order.
    #[must_use]
    pub fn filtered_groups(&self) -> Vec<FilteredThemeGroup> {
        let trimmed = self.query.trim();
        let lower = trimmed.to_ascii_lowercase();
        let hex_prefix = lower
            .strip_prefix('#')
            .unwrap_or(lower.as_str());
        let is_hex_query =
            !hex_prefix.is_empty() && hex_prefix.bytes().all(|byte| byte.is_ascii_hexdigit());
        let preview = self.preview_theme();

        let mut groups = Vec::new();
        for &category in THEME_CATEGORIES {
            let category_matches = !lower.is_empty()
                && category.to_ascii_lowercase().contains(&lower);
            let mut entries = Vec::new();
            for entry in preview
                .entries
                .iter()
                .filter(|item| item.category == category)
            {
                if let Some(target) = self.value_filter {
                    if entry.color.rounded_bytes() != target {
                        continue;
                    }
                } else if entry.inherited && !self.inherited_colors {
                    continue;
                }

                if lower.is_empty() || category_matches {
                    entries.push(*entry);
                    continue;
                }
                let name_matches = entry.name.to_ascii_lowercase().contains(&lower);
                let hex_matches = is_hex_query && entry.color.hex_digits().starts_with(hex_prefix);
                if name_matches || hex_matches {
                    entries.push(*entry);
                }
            }
            if !entries.is_empty() {
                groups.push(FilteredThemeGroup {
                    name: category,
                    slug: category_slug(category),
                    entries,
                });
            }
        }
        groups
    }
}

/// Convert a category name into its lowercase hyphenated slug.
#[must_use]
pub fn category_slug(category: &str) -> &'static str {
    match category {
        "Global" => "global",
        "Primary" => "primary",
        "Secondary" => "secondary",
        "Accent" => "accent",
        "Base" => "base",
        "Chart" => "chart",
        "Danger" => "danger",
        "Info" => "info",
        "Input" => "input",
        "List" => "list",
        "Muted" => "muted",
        "Sidebar" => "sidebar",
        "Skeleton" => "skeleton",
        "Slider" => "slider",
        "Success" => "success",
        "Switch" => "switch",
        "Tab" => "tab",
        "Tab Bar" => "tab-bar",
        "Table" => "table",
        "Warning" => "warning",
        _ => "custom",
    }
}

/// Build a non-scrolling checkerboard `DrawingSurface` with square tiles.
/// Light and dark tile colors come from the `checkerboard-light` and `checkerboard-dark` classes.
#[must_use]
pub fn checkerboard_surface(
    id: impl Into<Cow<'static, str>>,
    is_dark: bool,
    columns: u16,
    rows: u16,
    square_px: u16,
    classes: impl Into<Cow<'static, str>>,
) -> Html {
    let cols = columns.max(1);
    let row_count = rows.max(1);
    let width_f = f32::from(cols);
    let height_f = f32::from(row_count);
    let mut marks = Vec::with_capacity((usize::from(cols) * usize::from(row_count)).div_ceil(2));
    for row in 0..row_count {
        for col in 0..cols {
            if (row + col) % 2 != 0 {
                continue;
            }
            let x0 = f32::from(col) / width_f;
            let y0 = f32::from(row) / height_f;
            let x1 = f32::from(col + 1) / width_f;
            let y1 = f32::from(row + 1) / height_f;
            marks.push(DrawingMark {
                name: format!("checker-{row}-{col}"),
                color: 0x0000_00FF_u32,
                stroke_width: 0.0,
                commands: vec![
                    DrawingCommand::Move([x0, y0]),
                    DrawingCommand::Line([x1, y0]),
                    DrawingCommand::Line([x1, y1]),
                    DrawingCommand::Line([x0, y1]),
                    DrawingCommand::Close,
                ],
            });
        }
    }
    let polarity_class = if is_dark {
        "checkerboard-dark"
    } else {
        "checkerboard-light"
    };
    let caller_classes = classes.into();
    let merged_classes: HtmlText = if caller_classes.is_empty() {
        polarity_class.into()
    } else {
        format!("{caller_classes} {polarity_class}").into()
    };
    let drawing = Drawing {
        fit: DrawingFit::Stretch,
        marks,
    };
    let width_px: HtmlText = format!("{}", u32::from(cols) * u32::from(square_px)).into();
    let height_px: HtmlText = format!("{}", u32::from(row_count) * u32::from(square_px)).into();
    Html::view_element(
        "DrawingSurface",
        vec![
            ("id".into(), id.into().into()),
            ("class".into(), merged_classes),
            ("width".into(), width_px),
            ("height".into(), height_px),
            ("drawing".into(), drawing.to_attribute().into()),
        ],
        false,
    )
}

/// Build a single-square `DrawingSurface` painted with an exact 8-bit RGBA color.
#[must_use]
pub fn color_swatch_surface(
    id: impl Into<Cow<'static, str>>,
    color: RgbaColor,
    size_px: u16,
    classes: impl Into<Cow<'static, str>>,
) -> Html {
    let drawing = Drawing {
        fit: DrawingFit::Stretch,
        marks: vec![DrawingMark {
            name: "swatch".to_owned(),
            color: color.to_u32(),
            stroke_width: 0.0,
            commands: vec![
                DrawingCommand::Move([0.0, 0.0]),
                DrawingCommand::Line([1.0, 0.0]),
                DrawingCommand::Line([1.0, 1.0]),
                DrawingCommand::Line([0.0, 1.0]),
                DrawingCommand::Close,
            ],
        }],
    };
    let side: HtmlText = format!("{size_px}").into();
    Html::view_element(
        "DrawingSurface",
        vec![
            ("id".into(), id.into().into()),
            ("class".into(), classes.into().into()),
            ("width".into(), side.clone()),
            ("height".into(), side),
            ("drawing".into(), drawing.to_attribute().into()),
        ],
        false,
    )
}
