use std::{
    collections::BTreeSet,
    fs, io,
    path::{Component, Path, PathBuf},
};

use serde::Deserialize;
use sha2::{Digest, Sha256};

use crate::{CatalogError, SourceLocation};

#[derive(Deserialize)]
struct Manifest {
    package: PackageSection,
    lib: Option<Target>,
    #[serde(default)]
    bin: Vec<Target>,
    #[serde(default)]
    example: Vec<Target>,
    #[serde(default)]
    test: Vec<Target>,
    #[serde(default)]
    bench: Vec<Target>,
}

#[derive(Deserialize)]
struct Target {
    path: Option<PathBuf>,
}

#[derive(Deserialize)]
struct PackageSection {
    name: String,
    #[serde(default)]
    metadata: Metadata,
}

#[derive(Default, Deserialize)]
struct Metadata {
    #[serde(rename = "foundation-i18n", default)]
    foundation_i18n: Settings,
}

#[derive(Default, Deserialize)]
#[serde(rename_all = "kebab-case", deny_unknown_fields)]
struct Settings {
    namespace: Option<String>,
    #[serde(default)]
    source_roots: Vec<PathBuf>,
}

pub(crate) struct Package {
    pub(crate) root: PathBuf,
    pub(crate) name: String,
    pub(crate) namespace: String,
    pub(crate) roots: BTreeSet<PathBuf>,
}

impl Package {
    pub(crate) fn load(path: &Path) -> Result<Self, CatalogError> {
        let root = path
            .canonicalize()
            .map_err(|error| CatalogError::at_file(path.display(), error))?;
        let manifest = root.join("Cargo.toml");
        let contents = fs::read_to_string(&manifest)
            .map_err(|error| CatalogError::at_file(manifest.display(), error))?;
        let Manifest {
            package,
            lib,
            bin,
            example,
            test,
            bench,
        } = toml::from_str(&contents).map_err(|error: toml::de::Error| {
            let offset = error.span().map_or(0, |span| span.start);
            CatalogError::new(
                SourceLocation::at_offset("Cargo.toml", &contents, offset),
                error.message(),
            )
        })?;

        let settings = package.metadata.foundation_i18n;
        let namespace = if let Some(namespace) = settings.namespace {
            if namespace.is_empty()
                || !namespace
                    .bytes()
                    .all(|byte| byte.is_ascii_alphanumeric() || b"._:-".contains(&byte))
            {
                return Err(CatalogError::at_file(
                    "Cargo.toml",
                    "translation namespace must contain only letters, numbers, '.', '_', ':' or '-'",
                ));
            }
            namespace
        } else {
            // Keep the developer path out of the catalog and the compiled program.
            let fingerprint = Sha256::digest(root.as_os_str().as_encoded_bytes());
            format!("{}:{}", package.name, hex::encode(fingerprint))
        };

        let mut roots = BTreeSet::from([PathBuf::from("src")]);
        for path in lib
            .into_iter()
            .chain(bin)
            .chain(example)
            .chain(test)
            .chain(bench)
            .filter_map(|target| target.path)
        {
            validate_path(&path)?;
            roots.insert(
                path.parent()
                    .filter(|parent| !parent.as_os_str().is_empty())
                    .map_or(path.clone(), Path::to_owned),
            );
        }
        for path in settings.source_roots {
            validate_path(&path)?;
            roots.insert(path);
        }
        Ok(Self {
            root,
            name: package.name,
            namespace,
            roots,
        })
    }

    pub(crate) fn files(&self) -> Result<BTreeSet<PathBuf>, CatalogError> {
        let mut files = BTreeSet::new();
        for path in &self.roots {
            if self.own_path(path)? {
                self.collect(path, &mut files)?;
            }
        }
        Ok(files)
    }

    fn own_path(&self, path: &Path) -> Result<bool, CatalogError> {
        let mut walked = self.root.clone();
        for component in path.components() {
            let name = component.as_os_str();
            if name == "target" || name == ".git" {
                return Ok(false);
            }
            walked.push(name);
            let Some(metadata) = self.metadata(&walked)? else {
                return Ok(false);
            };
            if metadata.is_symlink() || (metadata.is_dir() && walked.join("Cargo.toml").exists()) {
                return Ok(false);
            }
        }
        Ok(true)
    }

    fn metadata(&self, path: &Path) -> Result<Option<fs::FileType>, CatalogError> {
        match fs::symlink_metadata(path) {
            Ok(metadata) => Ok(Some(metadata.file_type())),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
            Err(error) => Err(CatalogError::at_file(
                path.strip_prefix(&self.root).unwrap_or(path).display(),
                error,
            )),
        }
    }

    fn collect(&self, path: &Path, files: &mut BTreeSet<PathBuf>) -> Result<(), CatalogError> {
        let absolute = self.root.join(path);
        let Some(metadata) = self.metadata(&absolute)? else {
            return Ok(());
        };
        if metadata.is_dir() {
            let entries = fs::read_dir(&absolute)
                .map_err(|error| CatalogError::at_file(path.display(), error))?;
            for entry in entries {
                let entry = entry.map_err(|error| CatalogError::at_file(path.display(), error))?;
                let name = entry.file_name();
                if name == "target" || name == ".git" {
                    continue;
                }
                let kind = entry
                    .file_type()
                    .map_err(|error| CatalogError::at_file(entry.path().display(), error))?;
                if kind.is_symlink() || (kind.is_dir() && entry.path().join("Cargo.toml").exists())
                {
                    continue;
                }
                self.collect(&path.join(name), files)?;
            }
        } else if metadata.is_file() && path.extension().is_some_and(|extension| extension == "rs")
        {
            files.insert(path.to_owned());
        }
        Ok(())
    }
}

fn validate_path(path: &Path) -> Result<(), CatalogError> {
    if path.as_os_str().is_empty()
        || !path
            .components()
            .all(|component| matches!(component, Component::Normal(_)))
        || path.to_str().is_none_or(|path| path.contains(['\r', '\n']))
    {
        return Err(CatalogError::at_file(
            "Cargo.toml",
            format_args!(
                "translation input must be a package-relative path: {}",
                path.display()
            ),
        ));
    }
    Ok(())
}
