//! Install the guest disk and kernels published with the operator.

use std::io::Read as _;
use std::path::{Path, PathBuf};

use foundation_nativeapis::native::vfs::NativeFs;
use foundation_nativeapis::shared::vfs::OpenMode;

use sha2::{Digest as _, Sha256};

use super::{fetch, invalid, tarball, ArtifactKind, ArtifactSpec, ArtifactStore};
use crate::native::images::ImageStore;
use crate::native::publication::{file_error, publication_lease, write_output, FilePublication};
use crate::shared::error::{SandboxError, SandboxResult};
use crate::shared::images::ImageManifest;
use crate::shared::release_catalog::{
    valid_digest, validate_tag, Catalog, KernelDriver, CATALOG_FILE, CATALOG_SUMS, CATALOG_VERSION,
    RELEASE_GUESTS, VERIFIED_CATALOG_DIRECTORY,
};
use crate::shared::spec::GuestArch;
use foundation_sandbox_release::preset::PresetArtifacts;

const VERIFIED_CATALOG: &str = VERIFIED_CATALOG_DIRECTORY;

/// The matching operator release or a staged copy of its assets.
#[derive(Clone, Debug)]
pub enum ReleaseSource {
    /// The tag of the release on GitHub.
    Published(String),
    /// The local catalog file. Keep its checksum and archives beside it.
    Staged(PathBuf),
    /// Catalog bytes from the operator build or a verified local installation.
    EmbeddedCatalog {
        /// Release tag shared with the published archives.
        tag: String,
        /// Exact catalog bytes from the release asset.
        bytes: Vec<u8>,
    },
}

/// Return the release catalog built into this operator, when the package supplies one.
#[must_use]
pub fn embedded_catalog() -> Option<Vec<u8>> {
    #[cfg(sandbox_embedded_catalog)]
    {
        Some(include_bytes!(env!("FOUNDATION_SANDBOX_EMBED_CATALOG")).to_vec())
    }
    #[cfg(not(sandbox_embedded_catalog))]
    {
        None
    }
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
        #[cfg(feature = "control")]
        self.verified_cache_files().await?;
        let images = ImageStore::open(self.ctx.clone()).await?;
        let (stage, files) = self.stage_release().await?;
        self.activate_release(source, expected_tag, drivers, &images, &stage, &files)
            .await
    }

    /// Cache the verified release catalog without installing guest disk or kernel archives.
    /// # Errors
    /// Returns an error when the release catalog is unavailable, invalid, or cannot be stored.
    pub async fn cache_release_catalog(
        &self,
        source: &ReleaseSource,
        expected_tag: Option<&str>,
    ) -> SandboxResult<()> {
        let (stage, files) = self.stage_release().await?;
        let (_, bytes) = self
            .load_release_catalog(source, expected_tag, &stage, &files)
            .await?;
        let guard = publication_lease(&files, &self.root.join("release.publish.guard")).await?;
        let mut publication =
            FilePublication::new(std::sync::Arc::new(files.clone()), vec![guard], |path| {
                self.temp_beside(path)
            });
        self.prepare_catalog(&mut publication, &files, bytes)
            .await?;
        publication.commit().await
    }

    async fn stage_release(&self) -> SandboxResult<(PathBuf, NativeFs)> {
        #[cfg(feature = "control")]
        self.verified_cache_files().await?;
        let stage = self.temp_beside(&self.root.join("release"))?;
        let files = self.native_files()?;
        files
            .create_directory_tree_async(self.root.clone(), 0o700)
            .await
            .map_err(|error| {
                super::artifact_file_error("prepare the release cache", &self.root, error)
            })?;
        let staging = files
            .create_staging_directory_async(stage.clone(), 0o700)
            .await
            .map_err(|error| {
                super::artifact_file_error("stage a sandbox release", &stage, error)
            })?;
        Ok((stage, files.with_staging_lifetime(&staging)))
    }

    async fn activate_release(
        &self,
        source: &ReleaseSource,
        expected_tag: Option<&str>,
        drivers: &[KernelDriver],
        images: &ImageStore,
        stage: &Path,
        files: &NativeFs,
    ) -> SandboxResult<()> {
        let (catalog, catalog_bytes) = self
            .load_release_catalog(source, expected_tag, stage, files)
            .await?;
        let arch = GuestArch::host();
        let mut tags = Vec::new();
        for guest in catalog.guests.iter().filter(|entry| entry.arch == arch) {
            let name = guest
                .logical_name(catalog.version)
                .map_err(|error| invalid("release guest", &error.to_string()))?;
            let (disk, manifest) = self
                .verified_release_guest(source, guest, stage, files)
                .await?;
            tags.push(images.prepare_release_image(&disk, manifest, name).await?);
        }
        let expected_guests = if catalog.version < CATALOG_VERSION {
            1
        } else {
            RELEASE_GUESTS.len()
        };
        if tags.len() != expected_guests {
            return Err(invalid(
                "release guest",
                "the release does not contain every guest for this architecture",
            ));
        }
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
                Self::release_member(files, &directory, name).await?;
            }
            kernels.push(
                self.prepare_release_kernel(
                    files,
                    &directory,
                    entry
                        .logical_name(catalog.version)
                        .map_err(|error| invalid("release kernel", &error.to_string()))?,
                    driver,
                    arch,
                )
                .await?,
            );
        }
        // Stage the preset images for every installed guest driver. A
        // libkrun-only install must still stage its libkrun preset images.
        tags.extend(
            self.prepare_preset_images(source, stage, files, &catalog, images, drivers, arch)
                .await?,
        );
        let guard = publication_lease(files, &self.root.join("release.publish.guard")).await?;
        let mut publication =
            FilePublication::new(std::sync::Arc::new(files.clone()), vec![guard], |path| {
                self.temp_beside(path)
            });
        for (path, key) in tags.into_iter().chain(kernels) {
            let directory = path
                .parent()
                .ok_or_else(|| invalid("release tag", "missing tag directory"))?;
            files
                .create_directory_tree_async(directory.to_path_buf(), 0o700)
                .await
                .map_err(|error| {
                    file_error("create the release tag directory", directory, error)
                })?;
            publication
                .prepare(path, |files, output| async move {
                    write_output(&files, &output, key.into_bytes()).await
                })
                .await?;
        }
        self.prepare_catalog(&mut publication, files, catalog_bytes)
            .await?;
        publication.commit().await
    }

    /// Read the catalog recorded only after a successful release installation.
    /// # Errors
    /// Returns an error when there is no matching verified installed catalog.
    pub async fn installed_release_catalog(
        &self,
        expected_tag: Option<&str>,
    ) -> SandboxResult<Catalog> {
        let (catalog, _) = self.installed_release_catalog_data(expected_tag).await?;
        Ok(catalog)
    }

    /// Read the installed catalog and the exact verified bytes.
    pub(crate) async fn installed_release_catalog_data(
        &self,
        expected_tag: Option<&str>,
    ) -> SandboxResult<(Catalog, Vec<u8>)> {
        #[cfg(feature = "control")]
        self.verified_cache_files().await?;
        let files = self.native_files()?;
        let _guard = publication_lease(&files, &self.root.join("release.publish.guard")).await?;
        let directory = self.root.join(VERIFIED_CATALOG);
        let path = directory.join(CATALOG_FILE);
        let sums = self
            .read_release_metadata(&files, &directory.join(CATALOG_SUMS))
            .await?;
        let digest = checksum(&sums, CATALOG_FILE)?;
        self.verified_catalog(&files, &path, &digest, expected_tag)
            .await
    }

    /// Read the release catalog for preset resolution.
    ///
    /// The installed catalog wins. Before the first installation, a release
    /// operator uses the catalog bytes built into its package. A caller without
    /// an installed catalog passes those bytes in `embedded`.
    ///
    /// # Errors
    /// Returns an error when neither catalog exists or the selected catalog is invalid.
    pub async fn release_catalog(
        &self,
        expected_tag: Option<&str>,
        embedded: Option<&[u8]>,
    ) -> SandboxResult<Catalog> {
        #[cfg(feature = "control")]
        self.verified_cache_files().await?;
        let files = self.native_files()?;
        let installed = self.root.join(VERIFIED_CATALOG).join(CATALOG_FILE);
        if files
            .inspect_path_async(installed)
            .await
            .is_ok_and(|metadata| metadata.is_file())
        {
            return self.installed_release_catalog(expected_tag).await;
        }
        let bytes = embedded
            .ok_or_else(|| invalid("release catalog", "install the matching release package"))?;
        let digest = format!("{:x}", Sha256::digest(bytes));
        let expected: Option<&str> = expected_tag.or(option_env!("FOUNDATION_SANDBOX_RELEASE_TAG"));
        let (catalog, _) = Self::verified_catalog_bytes(bytes, &digest, expected)?;
        Ok(catalog)
    }

    async fn prepare_catalog<G>(
        &self,
        publication: &mut FilePublication<G>,
        files: &NativeFs,
        bytes: Vec<u8>,
    ) -> SandboxResult<()>
    where
        G: Fn(&Path) -> SandboxResult<PathBuf>,
    {
        let directory = self.root.join(VERIFIED_CATALOG);
        files
            .create_directory_tree_async(directory.clone(), 0o700)
            .await
            .map_err(|error| {
                file_error("create the verified catalog directory", &directory, error)
            })?;
        let digest = format!("{:x}", Sha256::digest(&bytes));
        let sidecar = format!("{digest}  {CATALOG_FILE}\n").into_bytes();
        for (name, data) in [(CATALOG_FILE, bytes), (CATALOG_SUMS, sidecar)] {
            publication
                .prepare(directory.join(name), |files, output| async move {
                    write_output(&files, &output, data).await
                })
                .await?;
        }
        Ok(())
    }

    #[expect(
        clippy::too_many_arguments,
        reason = "the release source, stage, catalog, drivers and architecture stay explicit"
    )]
    async fn prepare_preset_images(
        &self,
        source: &ReleaseSource,
        stage: &Path,
        files: &NativeFs,
        catalog: &Catalog,
        images: &ImageStore,
        drivers: &[KernelDriver],
        arch: GuestArch,
    ) -> SandboxResult<Vec<(PathBuf, String)>> {
        let mut tags = Vec::new();
        for entry in catalog
            .presets
            .values()
            .flatten()
            .filter(|entry| entry.arch == arch)
        {
            let (disk, kernel, driver) = match &entry.artifacts {
                PresetArtifacts::Firecracker {
                    disk,
                    kernel,
                    driver,
                } => (disk, kernel, *driver),
                PresetArtifacts::Libkrun { disk, kernel } => (disk, kernel, KernelDriver::Libkrun),
                _ => continue,
            };
            if !drivers.contains(&driver) {
                continue;
            }
            if !catalog.kernels.iter().any(|entry| {
                entry.arch == arch
                    && entry.driver == driver
                    && entry.file == kernel.location
                    && entry.sha256 == kernel.sha256
            }) {
                return Err(invalid(
                    "release preset",
                    "the preset kernel must match the installed release kernel",
                ));
            }
            let name =
                foundation_sandbox_release::release_name::ReleaseGuestName::parse(&entry.base)
                    .ok_or_else(|| invalid("release preset", "the preset image name is invalid"))?;
            let asset = crate::shared::release_catalog::GuestAsset {
                name: Some(entry.base.clone()),
                arch,
                file: disk.location.clone(),
                sha256: disk.sha256.clone(),
            };
            let (file, manifest) = self
                .verified_release_guest(source, &asset, stage, files)
                .await?;
            tags.push(images.prepare_release_image(&file, manifest, name).await?);
        }
        Ok(tags)
    }

    async fn verified_release_guest(
        &self,
        source: &ReleaseSource,
        guest: &crate::shared::release_catalog::GuestAsset,
        stage: &Path,
        files: &NativeFs,
    ) -> SandboxResult<(PathBuf, ImageManifest)> {
        let guest_dir = self
            .unpack_release_asset(source, &guest.file, &guest.sha256, stage, files)
            .await?;
        let disk = Self::release_member(files, &guest_dir, "guest.ext4").await?;
        let manifest = Self::release_member(files, &guest_dir, "guest.json").await?;
        let bytes = self.read_release_metadata(files, &manifest).await?;
        let manifest: ImageManifest = serde_json::from_slice(&bytes)
            .map_err(|error| invalid("release guest record", &error.to_string()))?;
        let sums = Self::release_member(files, &guest_dir, "guest.sha256").await?;
        let digest = checksum(
            &self.read_release_metadata(files, &sums).await?,
            "guest.ext4",
        )?;
        Self::verify_release_file(files, &disk, &digest, self.limits.max_unpacked_bytes).await?;
        Ok((disk, manifest))
    }

    async fn load_release_catalog(
        &self,
        source: &ReleaseSource,
        expected_tag: Option<&str>,
        stage: &Path,
        files: &NativeFs,
    ) -> SandboxResult<(Catalog, Vec<u8>)> {
        let (path, digest, tag) = match source {
            ReleaseSource::Published(tag) => {
                validate_tag(tag, expected_tag)
                    .map_err(|error| invalid("release tag", &error.to_string()))?;
                let path = stage.join(CATALOG_SUMS);
                self.download_release_checksum(files, tag, &path).await?;
                let digest = checksum(
                    &self.read_release_metadata(files, &path).await?,
                    CATALOG_FILE,
                )?;
                let catalog = self.release_download(tag, CATALOG_FILE, &digest).await?;
                (catalog, digest, Some(tag.as_str()))
            }
            ReleaseSource::Staged(path) => {
                if path.file_name().and_then(std::ffi::OsStr::to_str) != Some(CATALOG_FILE) {
                    return Err(invalid(
                        "release catalog",
                        "use sandbox-release-catalog.json",
                    ));
                }
                let digest = checksum(
                    &self
                        .read_release_metadata(files, &path.with_file_name(CATALOG_SUMS))
                        .await?,
                    CATALOG_FILE,
                )?;
                (path.clone(), digest, expected_tag)
            }
            ReleaseSource::EmbeddedCatalog { tag, bytes } => {
                validate_tag(tag, expected_tag)
                    .map_err(|error| invalid("release tag", &error.to_string()))?;
                let digest = format!("{:x}", Sha256::digest(bytes));
                return Self::verified_catalog_bytes(bytes, &digest, Some(tag.as_str()));
            }
        };
        self.verified_catalog(files, &path, &digest, tag).await
    }

    async fn verified_catalog(
        &self,
        files: &NativeFs,
        path: &Path,
        digest: &str,
        expected_tag: Option<&str>,
    ) -> SandboxResult<(Catalog, Vec<u8>)> {
        let bytes = self.read_release_metadata(files, path).await?;
        Self::verified_catalog_bytes(&bytes, digest, expected_tag)
    }

    fn verified_catalog_bytes(
        bytes: &[u8],
        digest: &str,
        expected_tag: Option<&str>,
    ) -> SandboxResult<(Catalog, Vec<u8>)> {
        if format!("{:x}", Sha256::digest(bytes)) != digest {
            return Err(invalid(
                "release catalog",
                "the checksum differs from the catalog",
            ));
        }
        let catalog: Catalog = serde_json::from_slice(bytes)
            .map_err(|error| invalid("release catalog", &error.to_string()))?;
        catalog
            .validate(expected_tag)
            .map_err(|error| invalid("release catalog", &error.to_string()))?;
        Ok((catalog, bytes.to_vec()))
    }

    async fn download_release_checksum(
        &self,
        files: &NativeFs,
        tag: &str,
        path: &Path,
    ) -> SandboxResult<()> {
        let limits = self
            .limits
            .clone()
            .with_max_download_bytes(self.limits.max_error_message as u64);
        let mut download = fetch::open(
            &self.client,
            &self.ctx,
            self.timer()?,
            &format!("{}/{tag}/{CATALOG_SUMS}", self.release_root),
            files
                .replace_path_async(path.to_path_buf(), 0o666)
                .await
                .map_err(|error| file_error("open the release checksum", path, error))?,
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
            url: format!("{}/{tag}/{file}", self.release_root),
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
            ReleaseSource::EmbeddedCatalog { tag, .. } => {
                self.release_download(tag, name, digest).await?
            }
        };
        Self::verify_release_file(files, &archive, digest, self.limits.max_download_bytes).await?;
        let directory = stage.join(name);
        tarball::unpack(files, &archive, &directory, &self.limits).await?;
        Ok(directory)
    }

    async fn release_member(files: &NativeFs, dir: &Path, name: &str) -> SandboxResult<PathBuf> {
        let path = dir.join(name);
        Self::release_bound(files, &path, u64::MAX).await?;
        Ok(path)
    }

    async fn read_release_metadata(&self, files: &NativeFs, path: &Path) -> SandboxResult<Vec<u8>> {
        let maximum = self.limits.max_error_message as u64;
        Self::release_bound(files, path, maximum).await?;
        let bytes = files
            .read_file_prefix_async(path.to_path_buf(), maximum.saturating_add(1))
            .await
            .map_err(|error| file_error("read release metadata", path, error))?;
        if bytes.len() as u64 > maximum {
            return Err(release_too_large(path, maximum).into());
        }
        Ok(bytes)
    }

    async fn release_bound(files: &NativeFs, path: &Path, maximum: u64) -> SandboxResult<()> {
        let metadata = files
            .inspect_path_async(path.to_path_buf())
            .await
            .map_err(|error| file_error("inspect a release file", path, error))?;
        if !metadata.is_file() {
            return Err(SandboxError::ArtifactUnsafePath {
                path: path.display().to_string(),
            }
            .into());
        }
        if metadata.len() > maximum {
            return Err(release_too_large(path, maximum).into());
        }
        Ok(())
    }

    async fn verify_release_file(
        files: &NativeFs,
        path: &Path,
        expected: &str,
        maximum: u64,
    ) -> SandboxResult<()> {
        Self::release_bound(files, path, maximum).await?;
        let file = files
            .open_path_async(path.to_path_buf(), OpenMode::Read)
            .await
            .map_err(|error| file_error("open a release file", path, error))?;
        let (actual, total) = file
            .read_with_async(move |reader| {
                let mut hash = Sha256::new();
                let mut input = reader.take(maximum.saturating_add(1));
                let total = std::io::copy(&mut input, &mut hash)?;
                Ok((fetch::hex(&hash.finalize()), total))
            })
            .await
            .map_err(|error| file_error("hash a release file", path, error))?;
        if total > maximum {
            return Err(release_too_large(path, maximum).into());
        }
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

fn release_too_large(path: &Path, limit: u64) -> SandboxError {
    SandboxError::ArtifactTooLarge {
        limit,
        message: format!("{} exceeds the release file limit", path.display()),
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
