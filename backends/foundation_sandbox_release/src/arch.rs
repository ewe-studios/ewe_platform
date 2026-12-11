//! Guest processor architectures supported by sandbox releases.

use serde::{Deserialize, Serialize};

/// The guest architecture.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GuestArch {
    /// `x86_64`.
    X86_64,
    /// `aarch64`.
    Aarch64,
}

impl GuestArch {
    /// The architecture of this host.
    ///
    /// A target that is neither `x86_64` nor `aarch64` (for example wasm32)
    /// reports [`GuestArch::X86_64`], the first guest target.
    #[must_use]
    pub fn host() -> Self {
        #[cfg(target_arch = "aarch64")]
        {
            Self::Aarch64
        }
        #[cfg(not(target_arch = "aarch64"))]
        {
            Self::X86_64
        }
    }

    /// The architecture name, as a host program file uses it.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::X86_64 => "x86_64",
            Self::Aarch64 => "aarch64",
        }
    }
}
