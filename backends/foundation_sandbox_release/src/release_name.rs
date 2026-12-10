//! Logical names for verified guest images and kernels from a project release.

fn valid_version(version: &str) -> bool {
    version.split('.').all(|component| {
        !component.is_empty() && component.bytes().all(|byte| byte.is_ascii_digit())
    })
}

/// A distribution and upstream version in the project namespace.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ReleaseGuestName<'a> {
    distribution: &'a str,
    version: &'a str,
}

impl<'a> ReleaseGuestName<'a> {
    /// Read a name such as `ewe/alpine:3.22.8`.
    #[must_use]
    pub fn parse(name: &'a str) -> Option<Self> {
        let (distribution, version) = name.strip_prefix("ewe/")?.split_once(':')?;
        if distribution == "linux-kernel"
            || !distribution
                .as_bytes()
                .first()
                .is_some_and(u8::is_ascii_lowercase)
            || !distribution
                .bytes()
                .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
            || !valid_version(version)
        {
            return None;
        }
        Some(Self {
            distribution,
            version,
        })
    }

    /// The distribution component of the release name.
    #[must_use]
    pub fn distribution(self) -> &'a str {
        self.distribution
    }

    /// The upstream distribution version.
    #[must_use]
    pub fn version(self) -> &'a str {
        self.version
    }
}

/// An upstream Linux version in the project namespace.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ReleaseKernelName<'a> {
    version: &'a str,
}

impl<'a> ReleaseKernelName<'a> {
    /// Read a name such as `ewe/linux-kernel:6.1.155`.
    #[must_use]
    pub fn parse(name: &'a str) -> Option<Self> {
        let version = name.strip_prefix("ewe/linux-kernel:")?;
        valid_version(version).then_some(Self { version })
    }

    /// The upstream Linux version from the kernel build provenance.
    #[must_use]
    pub fn version(self) -> &'a str {
        self.version
    }
}
