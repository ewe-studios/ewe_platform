//! Prepare the application splash and colors for a desktop executable.

use crate::LaunchBackground;
use std::{
    env, fs, io,
    io::Write as _,
    path::{Path, PathBuf},
};

/// Select the image and theme inputs for a desktop launch bundle.
pub struct DesktopLaunch {
    image: PathBuf,
    theme: PathBuf,
}

impl DesktopLaunch {
    /// Select the standard inputs from the application's public directory.
    #[must_use]
    pub fn from_public(public: impl AsRef<Path>) -> Self {
        let public = public.as_ref();
        Self::from_inputs(public.join("splash.png"), public.join("launch-theme.toml"))
    }

    /// Select explicit image and launch theme paths.
    #[must_use]
    pub fn from_inputs(image: impl Into<PathBuf>, theme: impl Into<PathBuf>) -> Self {
        Self {
            image: image.into(),
            theme: theme.into(),
        }
    }

    /// Read the override directory or use the application's default public directory.
    /// Call this from the build script to track the override.
    #[must_use]
    pub fn from_cargo(default_public: impl AsRef<Path>) -> Self {
        println!("cargo:rerun-if-env-changed=EWE_DESKTOP_LAUNCH_PUBLIC");
        let public = env::var_os("EWE_DESKTOP_LAUNCH_PUBLIC")
            .map(PathBuf::from)
            .unwrap_or_else(|| default_public.as_ref().to_owned());
        Self::from_public(public)
    }

    /// Track both inputs and generate the bundle in Cargo's output directory.
    ///
    /// # Errors
    ///
    /// Returns invalid input or a failure to publish the bundle.
    pub fn build(&self) -> io::Result<()> {
        for path in [&self.image, &self.theme] {
            println!("cargo:rerun-if-changed={}", path.display());
        }
        let out = env::var_os("OUT_DIR").ok_or_else(|| io::Error::other("Missing OUT_DIR"))?;
        self.stage(&PathBuf::from(out).join("ewe-desktop-launch"))
    }

    /// Validate the inputs and publish one file with the RGB values and PNG.
    ///
    /// # Errors
    ///
    /// Returns the source path for an invalid image or theme.
    pub fn stage(&self, destination: &Path) -> io::Result<()> {
        let png = fs::read(&self.image).map_err(|error| input_error(&self.image, error))?;
        image::load_from_memory_with_format(&png, image::ImageFormat::Png)
            .map_err(|error| input_error(&self.image, error))?;
        let theme =
            fs::read_to_string(&self.theme).map_err(|error| input_error(&self.theme, error))?;
        let colors =
            LaunchBackground::parse(&theme).map_err(|error| input_error(&self.theme, error))?;
        let parse = |color: &str| {
            u32::from_str_radix(&color[1..], 16).map_err(|error| input_error(&self.theme, error))
        };
        let light = parse(colors.light())?;
        let dark = parse(colors.dark())?;
        fs::create_dir_all(destination)?;
        let mut bundle = tempfile::NamedTempFile::new_in(destination)?;
        bundle.write_all(&light.to_le_bytes())?;
        bundle.write_all(&dark.to_le_bytes())?;
        bundle.write_all(&png)?;
        bundle
            .persist(destination.join("assets.bin"))
            .map_err(|error| error.error)?;
        Ok(())
    }
}

fn input_error(path: &Path, error: impl std::fmt::Display) -> io::Error {
    io::Error::new(
        io::ErrorKind::InvalidData,
        format!("{}: {error}", path.display()),
    )
}
