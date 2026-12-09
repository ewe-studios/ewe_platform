//! Read application colors from the native launch theme file.

use serde::Deserialize;
use std::io;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Theme {
    background: LaunchBackground,
}

/// Opaque background colors from an application launch theme.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LaunchBackground {
    pub(crate) light: String,
    pub(crate) dark: String,
}

impl LaunchBackground {
    /// Read and validate the colors in `launch-theme.toml`.
    ///
    /// # Errors
    ///
    /// Returns an error for invalid settings or colors other than `#RRGGBB`.
    pub fn parse(source: &str) -> io::Result<Self> {
        let theme: Theme = toml::from_str(source).map_err(io::Error::other)?;
        for color in [&theme.background.light, &theme.background.dark] {
            if color.len() != 7
                || !color.starts_with('#')
                || !color.as_bytes()[1..].iter().all(u8::is_ascii_hexdigit)
            {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    format!("Expected #RRGGBB, found {color}"),
                ));
            }
        }
        Ok(theme.background)
    }

    /// The application background for a light appearance.
    #[must_use]
    pub fn light(&self) -> &str {
        &self.light
    }

    /// The application background for a dark appearance.
    #[must_use]
    pub fn dark(&self) -> &str {
        &self.dark
    }
}
