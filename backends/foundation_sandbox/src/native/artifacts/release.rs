//! Install the guest disk and kernels published with the operator.

use std::io::Read as _;
use std::path::{Path, PathBuf};

use foundation_nativeapis::native::vfs::NativeFs;

use sha2::{Digest as _, Sha256};

use super::{fetch, invalid, tarball, ArtifactKind, ArtifactSpec, ArtifactStore};
use crate::native::images::ImageStore;
use crate::native::publication::FilePublication;
use crate::shared::error::{SandboxError, SandboxResult};
use crate::shared::host::{EntryKind, SandboxHost};
use crate::shared::images::ImageManifest;
use crate::shared::release_catalog::{
    valid_digest, validate_tag, Catalog, KernelDriver, CATALOG_FILE, CATALOG_SUMS,
};
use crate::shared::spec::GuestArch;

const DOWNLOAD_ROOT: &str = "https://github.com/ewe-studios/ewe_platform/releases/download";

/// The matching operator release or a staged copy of its assets.
#[derive(Clone, Debug)]
pub enum ReleaseSource {
    /// The tag of the release on GitHub.
    Published(String),
    /// The local catalog file. Keep its checksum and archives beside it.
    Staged(PathBuf),
}

impl ArtifactStore {
    /// Install the released guest and the kernel variants used by these drivers.
    ///
    /// Check every archive before replacing any active image or kernel tags.
    /// Keep a verified archive in the cache for a later installation.
    ///
    /// # Errors
    /// Returns an error for unavailable, incompatible or corrupt release files.
    pub async fn install_release(
        &self,
        source: &ReleaseSource,
        expected_tag: Option<&str>,
        drivers: &[KernelDriver],
    ) -> SandboxResult<()> {
        let host = SandboxHost::from_ctx(&self.ctx)?;
        let stage = self.temp_beside(&self.root.join("release"))?;
        let files = self.native_files()?;
        files.create_directory_tree_async(self.root.clone(), 0o700).await
            .map_err(|error| super::artifact_file_error("prepare the release cache", &self.root, error))?;
        let staging = files.create_staging_directory_async(stage.clone(), 0o700).await
            .map_err(|error| super::artifact_file_error("stage a sandbox release", &stage, error))?;
        let files = files.with_staging_lifetime(&staging);
        self.activate_release(source, expected_tag, drivers, &host, &stage, &files)
            .await
    }

    async fn activate_release(
        &self,
        source: &ReleaseSource,
        expected_tag: Option<&str>,
        drivers: &[KernelDriver],
        host: &SandboxHost,
        stage: &Path,
        files: &NativeFs,
    ) -> SandboxResult<()> {
        let catalog = self
            .load_release_catalog(source, expected_tag, stage)
            .await?;
        let arch = GuestArch::host();
        let guest = catalog
            .guests
            .iter()
            .find(|entry| entry.arch == arch)
            .ok_or_else(|| {
                invalid(
                    "release guest",
                    "the release does not cover this architecture",
                )
            })?;
        let guest_dir = self
            .unpack_release_asset(source, &guest.file, &guest.sha256, stage, files)
            .await?;
        let disk = self.release_member(&guest_dir, "guest.ext4")?;
        let manifest = self.release_member(&guest_dir, "guest.json")?;
        let bytes = self.read_release_metadata(&manifest)?;
        let manifest: ImageManifest = serde_json::from_slice(&bytes)
            .map_err(|error| invalid("release guest record", &error.to_string()))?;
        let sums = self.release_member(&guest_dir, "guest.sha256")?;
        let digest = checksum(&self.read_release_metadata(&sums)?, "guest.ext4")?;
        self.verify_release_file(&disk, &digest, self.limits.max_unpacked_bytes)?;
        let mut kernels = Vec::new();
        for &driver in drivers {
            let entry = catalog
                .kernels
                .iter()
                .find(|entry| entry.arch == arch && entry.driver == driver)
                .ok_or_else(|| {
                    invalid(
                        "release kernel",
                        "the release does not contain the driver and architecture",
                    )
                })?;
            let directory = self
                .unpack_release_asset(source, &entry.file, &entry.sha256, stage, files)
                .await?;
            let kernel = match arch {
                GuestArch::X86_64 => "vmlinux",
                GuestArch::Aarch64 => "Image",
            };
            for name in [kernel, "build.json", "resolved.config"] {
                self.release_member(&directory, name)?;
            }
            kernels.push(
                self.prepare_release_kernel(
                    &directory,
                    entry
                        .logical_name(catalog.version)
                        .map_err(|error| invalid("release kernel", &error.to_string()))?,
                    driver,
                    arch,
                )?,
            );
        }
        let images = ImageStore::new(self.ctx.clone(), host.clone());
        let image = images
            .prepare_release_image(
                &disk,
                manifest,
                guest
                    .logical_name(catalog.version)
                    .map_err(|error| invalid("release guest", &error.to_string()))?,
            )
            .await?;
        let guard = self.root.join("release.publish.guard");
        self.fs.write(&guard, b"")?;
        let _lock = self.fs.lock_exclusive(&guard)?;
        let mut publication = FilePublication::new(self.fs.as_ref(), |path| self.temp_beside(path));
        for (path, key) in std::iter::once(image).chain(kernels) {
            let directory = path
                .parent()
                .ok_or_else(|| invalid("release tag", "missing tag directory"))?;
            self.fs.create_dir_all(directory, 0o700)?;
            publication.prepare(path, |file| self.fs.write(file, key.as_bytes()))?;
        }
        publication.commit()
    }

    async fn load_release_catalog(
        &self,
        source: &ReleaseSource,
        expected_tag: Option<&str>,
        stage: &Path,
    ) -> SandboxResult<Catalog> {
        let (path, tag) = match source {
            ReleaseSource::Published(tag) => {
                validate_tag(tag, expected_tag)
                    .map_err(|error| invalid("release tag", &error.to_string()))?;
                let path = stage.join(CATALOG_SUMS);
                self.download_release_checksum(tag, &path).await?;
                let digest = checksum(&self.read_release_metadata(&path)?, CATALOG_FILE)?;
                let catalog = self.release_download(tag, CATALOG_FILE, &digest).await?;
                self.verify_release_file(&catalog, &digest, self.limits.max_error_message as u64)?;
                (catalog, Some(tag.as_str()))
            }
            ReleaseSource::Staged(path) => {
                if path.file_name().and_then(std::ffi::OsStr::to_str) != Some(CATALOG_FILE) {
                    return Err(invalid(
                        "release catalog",
                        "use sandbox-release-catalog.json",
                    ));
                }
                let digest = checksum(
                    &self.read_release_metadata(&path.with_file_name(CATALOG_SUMS))?,
                    CATALOG_FILE,
                )?;
                self.verify_release_file(path, &digest, self.limits.max_error_message as u64)?;
                (path.clone(), expected_tag)
            }
        };
        let catalog: Catalog = serde_json::from_slice(&self.read_release_metadata(&path)?)
            .map_err(|error| invalid("release catalog", &error.to_string()))?;
        catalog
            .validate(tag)
            .map_err(|error| invalid("release catalog", &error.to_string()))?;
        Ok(catalog)
    }

    async fn download_release_checksum(&self, tag: &str, path: &Path) -> SandboxResult<()> {
        let limits = self
            .limits
            .clone()
            .with_max_download_bytes(self.limits.max_error_message as u64);
        let mut download = fetch::open(
            &self.client,
            &self.ctx,
            self.timer()?,
            &format!("{DOWNLOAD_ROOT}/{tag}/{CATALOG_SUMS}"),
            self.open_download_file(path).await?,
            "",
            &limits,
        )
        .await?;
        while download.step().await? == fetch::Step::Chunk {}
        download.finish()
    }

    async fn release_download(
        &self,
        tag: &str,
        file: &str,
        digest: &str,
    ) -> SandboxResult<PathBuf> {
        self.ensure(&ArtifactSpec {
            name: file.to_owned(),
            url: format!("{DOWNLOAD_ROOT}/{tag}/{file}"),
            sha256: digest.to_owned(),
            kind: ArtifactKind::File,
        })
        .await
    }

    async fn unpack_release_asset(
        &self,
        source: &ReleaseSource,
        name: &str,
        digest: &str,
        stage: &Path,
        files: &NativeFs,
    ) -> SandboxResult<PathBuf> {
        let archive = match source {
            ReleaseSource::Staged(path) => path.with_file_name(name),
            ReleaseSource::Published(tag) => self.release_download(tag, name, digest).await?,
        };
        self.verify_release_file(&archive, digest, self.limits.max_download_bytes)?;
        let directory = stage.join(name);
        tarball::unpack(files, &archive, &directory, &self.limits).await?;
        Ok(directory)
    }

    fn release_member(&self, dir: &Path, name: &str) -> SandboxResult<PathBuf> {
        let path = dir.join(name);
        if self.fs.entry_meta(&path)?.kind != EntryKind::File {
            return Err(SandboxError::ArtifactUnsafePath {
                path: path.display().to_string(),
            }
            .into());
        }
        Ok(path)
    }

    fn read_release_metadata(&self, path: &Path) -> SandboxResult<Vec<u8>> {
        self.release_bound(path, self.limits.max_error_message as u64)?;
        self.fs.read(path, self.limits.max_error_message)
    }

    fn release_bound(&self, path: &Path, maximum: u64) -> SandboxResult<()> {
        if self.fs.entry_meta(path)?.kind != EntryKind::File {
            return Err(SandboxError::ArtifactUnsafePath {
                path: path.display().to_string(),
            }
            .into());
        }
        if self.fs.file_size(path)? > maximum {
            return Err(SandboxError::ArtifactTooLarge {
                limit: maximum,
                message: format!("{} exceeds the release file limit", path.display()),
            }
            .into());
        }
        Ok(())
    }

    fn verify_release_file(&self, path: &Path, expected: &str, maximum: u64) -> SandboxResult<()> {
        self.release_bound(path, maximum)?;
        let reader = self.fs.open_read(path)?;
        let mut hash = Sha256::new();
        let mut input = reader.take(maximum.saturating_add(1));
        let total = std::io::copy(&mut input, &mut hash).map_err(|error| SandboxError::Io {
            op: format!("hash {}", path.display()),
            message: error.to_string(),
        })?;
        if total > maximum {
            return Err(SandboxError::ArtifactTooLarge {
                limit: maximum,
                message: format!("{} exceeds the release file limit", path.display()),
            }
            .into());
        }
        let actual = fetch::hex(&hash.finalize());
        if actual != expected {
            return Err(SandboxError::ArtifactHashMismatch {
                expected: expected.to_owned(),
                actual,
            }
            .into());
        }
        Ok(())
    }
}

fn checksum(bytes: &[u8], name: &str) -> SandboxResult<String> {
    let contents = std::str::from_utf8(bytes)
        .map_err(|error| invalid("release checksum", &error.to_string()))?;
    let mut fields = contents.split_ascii_whitespace();
    let digest = fields.next().filter(|digest| valid_digest(digest));
    let file = fields.next().map(|file| file.trim_start_matches('*'));
    if let (Some(digest), Some(file), None) = (digest, file, fields.next()) {
        if file == name {
            return Ok(digest.to_owned());
        }
    }
    Err(invalid(
        "release checksum",
        "the checksum must name the expected file",
    ))
}
