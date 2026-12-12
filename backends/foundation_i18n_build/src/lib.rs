//! Extract and compile package translation catalogs.
//!
//! The build script reads package sources and the catalog. It writes only to the
//! Cargo output directory. An export uses the same scanner through [`scan_package`].

mod locales;
mod package;
mod scan;

use std::{
    env, fmt, fs,
    io::{self, Write},
    path::Path,
};

use serde::Serialize;

use package::Package;

const CATALOG_INPUT: &str = "i18n.locales.toml";
const FORMAT_VERSION: u32 = 1;

/// The source index in the Cargo output directory.
pub const INDEX_OUTPUT: &str = "i18n.index.toml";
/// The Rust resolver in the Cargo output directory.
pub const CATALOG_OUTPUT: &str = "i18n.catalog.rs";

/// A catalog problem with its source or input file location.
#[derive(Debug)]
pub struct CatalogError {
    location: SourceLocation,
    message: String,
}

impl CatalogError {
    fn new(location: SourceLocation, message: impl fmt::Display) -> Self {
        Self {
            location,
            message: message.to_string(),
        }
    }

    fn at_file(path: impl fmt::Display, message: impl fmt::Display) -> Self {
        Self::new(SourceLocation::new(path.to_string(), 1, 1), message)
    }
}

impl fmt::Display for CatalogError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "{}:{}:{}: {}",
            self.location.path, self.location.line, self.location.column, self.message
        )
    }
}

impl std::error::Error for CatalogError {}

/// One location in a package-relative Rust source file.
#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize)]
pub struct SourceLocation {
    /// A package-relative path with forward slashes.
    pub path: String,
    /// The one-based line number.
    pub line: usize,
    /// The one-based column number.
    pub column: usize,
}

impl SourceLocation {
    fn new(path: String, line: usize, column: usize) -> Self {
        Self { path, line, column }
    }

    fn at_offset(path: &str, contents: &str, offset: usize) -> Self {
        // The parser can report an error within a multi-byte character.
        let prior = &contents[..contents.floor_char_boundary(offset.min(contents.len()))];
        let line = prior.bytes().filter(|byte| *byte == b'\n').count() + 1;
        let column = prior
            .rsplit('\n')
            .next()
            .unwrap_or_default()
            .chars()
            .count()
            + 1;
        Self::new(path.to_owned(), line, column)
    }
}

/// The method the author uses to name the message.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum KeyKind {
    /// The full source pattern is the key.
    Source,
    /// The author supplies a separate key.
    Stable,
}

/// One complete authored message and all its call sites.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct IndexedMessage {
    pub key: String,
    pub kind: KeyKind,
    pub source: String,
    pub arguments: Vec<String>,
    pub locations: Vec<SourceLocation>,
}

/// A deterministic export for one package.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct PackageIndex {
    pub version: u32,
    pub package: String,
    pub namespace: String,
    pub messages: Vec<IndexedMessage>,
}

impl PackageIndex {
    /// Encodes the package index as Tom's Obvious, Minimal Language (TOML).
    ///
    /// # Errors
    ///
    /// Returns an error if the index cannot be encoded.
    pub fn to_toml(&self) -> Result<String, CatalogError> {
        toml::to_string_pretty(self).map_err(|error| CatalogError::at_file(INDEX_OUTPUT, error))
    }
}

/// Scans the package that owns the manifest directory.
///
/// # Errors
///
/// Returns the input location for invalid manifest data, Rust syntax or messages.
pub fn scan_package(manifest_dir: &Path) -> Result<PackageIndex, CatalogError> {
    let package = Package::load(manifest_dir)?;
    scan::scan(&package)
}

/// Scans a package, checks its translations and writes the two generated files.
///
/// # Errors
///
/// Returns the input location for invalid source or translations. Returns the output
/// location if a generated file cannot be written.
pub fn build_package(manifest_dir: &Path, out_dir: &Path) -> Result<PackageIndex, CatalogError> {
    let package = Package::load(manifest_dir)?;
    write_package(&package, out_dir)
}

/// Runs the generator for the Cargo package that calls it from its build script.
///
/// # Errors
///
/// Returns an error when Cargo paths are absent, an input is invalid or a write fails.
pub fn build() -> Result<(), CatalogError> {
    let manifest_dir = env::var_os("CARGO_MANIFEST_DIR")
        .ok_or_else(|| CatalogError::at_file("CARGO_MANIFEST_DIR", "missing Cargo package path"))?;
    let out_dir = env::var_os("OUT_DIR")
        .ok_or_else(|| CatalogError::at_file("OUT_DIR", "missing Cargo output path"))?;
    // Emit path watches before inspecting input files so a failed build can recover.
    println!("cargo:rerun-if-changed=Cargo.toml");
    println!("cargo:rerun-if-changed={CATALOG_INPUT}");
    let package = Package::load(Path::new(&manifest_dir))?;
    for root in &package.roots {
        if let Some(parent) = root
            .parent()
            .filter(|parent| !parent.as_os_str().is_empty())
        {
            println!("cargo:rerun-if-changed={}", parent.display());
        }
        println!("cargo:rerun-if-changed={}", root.display());
    }
    println!(
        "cargo:rustc-env=FOUNDATION_I18N_NAMESPACE={}",
        package.namespace
    );

    write_package(&package, Path::new(&out_dir)).map(|_| ())
}

fn write_package(package: &Package, out_dir: &Path) -> Result<PackageIndex, CatalogError> {
    let index = scan::scan(package)?;
    let catalog = locales::compile(&package.root, &index)?;
    let index_text = index.to_toml()?;
    fs::create_dir_all(out_dir).map_err(|error| CatalogError::at_file(out_dir.display(), error))?;
    write_output(&out_dir.join(INDEX_OUTPUT), &index_text)?;
    write_output(&out_dir.join(CATALOG_OUTPUT), &catalog)?;
    Ok(index)
}

fn write_output(path: &Path, contents: &str) -> Result<(), CatalogError> {
    let write = || -> io::Result<()> {
        match fs::read(path) {
            Ok(current) if current == contents.as_bytes() => return Ok(()),
            Ok(_) => {}
            Err(error) if error.kind() == io::ErrorKind::NotFound => {}
            Err(error) => return Err(error),
        }
        let directory = path
            .parent()
            .ok_or_else(|| io::Error::other("output file has no parent directory"))?;
        let mut updated = tempfile::NamedTempFile::new_in(directory)?;
        updated.write_all(contents.as_bytes())?;
        updated.persist(path).map_err(|error| error.error)?;
        Ok(())
    };
    write().map_err(|error| CatalogError::at_file(path.display(), error))
}
