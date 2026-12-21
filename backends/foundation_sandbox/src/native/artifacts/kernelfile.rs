//! Recipes and the verified local kernel cache.

use std::io::Read as _;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use foundation_nativeapis::native::vfs::NativeFs;
use foundation_nativeapis::shared::vfs::OpenMode;
use serde::{Deserialize, Serialize};

use crate::native::publication::{
    file_error, hash_output, publication_lease, write_output, FilePublication,
};
use crate::shared::error::{SandboxError, SandboxResult};
#[cfg(unix)]
use crate::shared::host::ProcessSpec;
use crate::shared::host::SandboxHost;
pub use crate::shared::release_catalog::KernelDriver;
use crate::shared::release_name::ReleaseKernelName;
use crate::shared::spec::GuestArch;

use super::{fetch, invalid, ArtifactStore};

const PROFILE_REVISION: &str = "7db02adc28eaeb5f54a0d4a8c312e7e9954070b6";
const PROFILE_SHA: &str = "391d8d498f89e56b391be5ea4a7501ebc44e6d094331ecaabdefed1da6b28a96";
const VERSION: &str = "6.1.155";
const SOURCE_URL: &str = "https://cdn.kernel.org/pub/linux/kernel/v6.x/linux-6.1.155.tar.xz";
const SOURCE_SHA: &str = "c29387aeee085fbcbd91236224b9df805063bac43615e75cea2c6b29604a5c73";

const KRUNFW_REVISION: &str = "v5.1.0";
const KRUN_VERSION: &str = "6.12.62";
const KRUN_SOURCE_URL: &str = "https://cdn.kernel.org/pub/linux/kernel/v6.x/linux-6.12.62.tar.xz";
const KRUN_SOURCE_SHA: &str = "13e2c685ac8fab5dd992dd105732554dae514aef350c2a8c7418e7b74eb62c13";

/// The runtime and architecture of a kernel build.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub enum KernelProfile {
    /// Firecracker on AMD64.
    #[default]
    FirecrackerX86_64,
    /// Firecracker on Arm64.
    FirecrackerAarch64,
    /// Libkrun on AMD64.
    LibkrunX86_64,
    /// Libkrun on Arm64.
    LibkrunAarch64,
}

impl KernelProfile {
    fn for_target(driver: KernelDriver, arch: GuestArch) -> Self {
        match (driver, arch) {
            (KernelDriver::Firecracker, GuestArch::X86_64) => Self::FirecrackerX86_64,
            (KernelDriver::Firecracker, GuestArch::Aarch64) => Self::FirecrackerAarch64,
            (KernelDriver::Libkrun, GuestArch::X86_64) => Self::LibkrunX86_64,
            (KernelDriver::Libkrun, GuestArch::Aarch64) => Self::LibkrunAarch64,
        }
    }

    fn arch(self) -> GuestArch {
        match self {
            Self::FirecrackerX86_64 | Self::LibkrunX86_64 => GuestArch::X86_64,
            Self::FirecrackerAarch64 | Self::LibkrunAarch64 => GuestArch::Aarch64,
        }
    }

    fn artifact(self) -> &'static str {
        match self.arch() {
            GuestArch::X86_64 => "vmlinux",
            GuestArch::Aarch64 => "Image",
        }
    }

    fn driver_kind(self) -> KernelDriver {
        match self {
            Self::FirecrackerX86_64 | Self::FirecrackerAarch64 => KernelDriver::Firecracker,
            Self::LibkrunX86_64 | Self::LibkrunAarch64 => KernelDriver::Libkrun,
        }
    }

    fn driver(self) -> &'static str {
        match self.driver_kind() {
            KernelDriver::Firecracker => "firecracker",
            KernelDriver::Libkrun => "libkrun",
        }
    }

    fn config_source(self) -> (String, &'static str, &'static str) {
        let arch = self.arch().as_str();
        if self.driver() == "firecracker" {
            let digest = match self.arch() {
                GuestArch::X86_64 => PROFILE_SHA,
                GuestArch::Aarch64 => {
                    "c8fb8c37144278287a6adcb517cfd3359f6db008618137100aa7a76716bd0662"
                }
            };
            let url = format!(
                "https://raw.githubusercontent.com/firecracker-microvm/firecracker/{PROFILE_REVISION}/resources/guest_configs/microvm-kernel-ci-{arch}-6.1.config"
            );
            (url, PROFILE_REVISION, digest)
        } else {
            let digest = match self.arch() {
                GuestArch::X86_64 => {
                    "037f1c28707a133fa1820f1ec030e3ed73a9699ea2baad99c247224aac9c3c11"
                }
                GuestArch::Aarch64 => {
                    "b609039f44fc0bea39f317eeb996de9ef830cf3716a9f3ebeef3a1526bbed5ff"
                }
            };
            let url = format!(
                "https://raw.githubusercontent.com/containers/libkrunfw/{KRUNFW_REVISION}/config-libkrunfw_{arch}"
            );
            (url, KRUNFW_REVISION, digest)
        }
    }
}

/// One Linux kernel recipe.
#[derive(Debug)]
pub struct Kernelfile {
    /// The runtime and architecture.
    pub driver: KernelDriver,
    /// The fixed architecture of a qualified profile.
    pub fixed_arch: Option<GuestArch>,
    /// The archive address used for the download.
    pub source_url: String,
    /// A digest supplied by the recipe or the checked source.
    pub source_sha256: Option<String>,
    /// The required release, if the address is the built-in pin.
    pub source_version: Option<String>,
    /// Configuration fragments in application order.
    pub fragments: Vec<(usize, PathBuf)>,
}

fn recipe_error(line: usize, message: &str) -> foundation_errstacks::ErrorTrace<SandboxError> {
    invalid("Kernelfile", &format!("line {line}: {message}"))
}

fn valid_digest(value: &str) -> bool {
    value.len() == 64 && value.bytes().all(|byte| byte.is_ascii_hexdigit())
}

impl Kernelfile {
    /// Parses one source, one profile, and ordered fragments.
    ///
    /// # Errors
    /// Identifies the line with invalid syntax or a duplicate instruction.
    pub fn parse(text: &str) -> SandboxResult<Self> {
        let mut source = None;
        let mut profile = None;
        let mut fragments = Vec::new();
        for (index, text) in text.lines().enumerate() {
            let line = index + 1;
            let text = text.trim();
            if text.is_empty() || text.starts_with('#') {
                continue;
            }
            let (instruction, value) = text.split_once(char::is_whitespace).unwrap_or((text, ""));
            let value = value.trim();
            match instruction {
                "FROM" if source.is_none() => source = Some(parse_source(line, value)?),
                "FROM" => return Err(recipe_error(line, "duplicate FROM")),
                "PROFILE" if profile.is_none() => {
                    let (driver, arch) = value.split_once('/').unwrap_or((value, ""));
                    let driver = match driver {
                        "firecracker" => KernelDriver::Firecracker,
                        "libkrun" => KernelDriver::Libkrun,
                        _ => {
                            return Err(recipe_error(line, "PROFILE needs firecracker or libkrun"));
                        }
                    };
                    let arch = match arch {
                        "" if !value.ends_with('/') => None,
                        "x86_64" => Some(GuestArch::X86_64),
                        "aarch64" => Some(GuestArch::Aarch64),
                        _ => {
                            return Err(recipe_error(
                                line,
                                "PROFILE architecture must be x86_64 or aarch64",
                            ));
                        }
                    };
                    profile = Some((driver, arch));
                }
                "PROFILE" => return Err(recipe_error(line, "duplicate PROFILE")),
                "CONFIG" if !value.is_empty() && !Path::new(value).is_absolute() => {
                    fragments.push((line, PathBuf::from(value)));
                }
                "CONFIG" => return Err(recipe_error(line, "CONFIG needs a relative file path")),
                _ => return Err(recipe_error(line, "unknown instruction")),
            }
        }
        let (source_url, source_sha256, source_version) =
            source.ok_or_else(|| invalid("Kernelfile", "FROM is missing"))?;
        let (driver, fixed_arch) =
            profile.ok_or_else(|| invalid("Kernelfile", "PROFILE is missing"))?;
        Ok(Self {
            driver,
            fixed_arch,
            source_url,
            source_sha256,
            source_version,
            fragments,
        })
    }
}

fn parse_source(
    line: usize,
    value: &str,
) -> SandboxResult<(String, Option<String>, Option<String>)> {
    let pinned = [
        (VERSION, SOURCE_URL, SOURCE_SHA),
        (KRUN_VERSION, KRUN_SOURCE_URL, KRUN_SOURCE_SHA),
    ];
    if let Some(version) = value.strip_prefix("linux:") {
        if let Some((_, url, sha)) = pinned.into_iter().find(|(pin, _, _)| *pin == version) {
            return Ok((url.into(), Some(sha.into()), Some(version.into())));
        }
    }
    let Some((url, option)) = value
        .strip_prefix('"')
        .and_then(|text| text.split_once('"'))
    else {
        return Err(recipe_error(
            line,
            "use linux:6.1.155, linux:6.12.62, or a quoted HTTPS archive address",
        ));
    };
    let Some(path) = url.strip_prefix("https://") else {
        return Err(recipe_error(line, "the source address must use HTTPS"));
    };
    let valid_address = path
        .split_once('/')
        .is_some_and(|(host, path)| !host.is_empty() && !host.contains('@') && !path.is_empty());
    if !valid_address || url.contains(['$', '#', '\\']) || url.chars().any(char::is_whitespace) {
        return Err(recipe_error(
            line,
            "use a complete HTTPS address without expansion",
        ));
    }
    let mut words = option.split_whitespace();
    let supplied = match (words.next(), words.next(), words.next()) {
        (None, None, None) => None,
        (Some("WITH_SHA"), Some(value), None) if valid_digest(value) => {
            Some(value.to_ascii_lowercase())
        }
        _ => {
            return Err(recipe_error(
                line,
                "WITH_SHA needs exactly 64 hexadecimal digits",
            ));
        }
    };
    if let Some((version, _, sha)) = pinned.into_iter().find(|(_, address, _)| *address == url) {
        if supplied.as_deref().is_some_and(|digest| digest != sha) {
            return Err(recipe_error(
                line,
                "WITH_SHA conflicts with the checked source digest",
            ));
        }
        return Ok((url.into(), Some(sha.into()), Some(version.into())));
    }
    Ok((url.into(), supplied, None))
}

/// The targets to build.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum KernelTargets {
    /// Use the architecture of the profile, or the native architecture.
    #[default]
    Recipe,
    /// Build one architecture.
    One(GuestArch),
    /// Build both architectures.
    All,
}

impl KernelTargets {
    fn profiles(self, recipe: &Kernelfile) -> SandboxResult<Vec<KernelProfile>> {
        let native = recipe.fixed_arch.unwrap_or_else(GuestArch::host);
        let arches = match self {
            Self::Recipe => vec![native],
            Self::One(arch) => vec![arch],
            Self::All => vec![GuestArch::X86_64, GuestArch::Aarch64],
        };
        arches
            .into_iter()
            .map(|arch| {
                if recipe.fixed_arch.is_some_and(|fixed| fixed != arch) {
                    return Err(invalid(
                        "kernel profile",
                        &format!("the profile does not support {}", export_arch(arch)),
                    ));
                }
                Ok(KernelProfile::for_target(recipe.driver, arch))
            })
            .collect()
    }
}

fn export_arch(arch: GuestArch) -> &'static str {
    match arch {
        GuestArch::X86_64 => "amd64",
        GuestArch::Aarch64 => "arm64",
    }
}

/// Exact inputs of a successful build.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
struct InputLock {
    source_url: String,
    source_version: String,
    source_sha256: String,
    profile_revision: String,
    profile_sha256: String,
    fragments: Vec<(PathBuf, String)>,
}

#[derive(Serialize, Deserialize)]
struct LockedTarget {
    profile: KernelProfile,
    inputs: InputLock,
}

#[derive(Serialize, Deserialize)]
#[serde(untagged)]
enum RecipeLock {
    Targets { targets: Vec<LockedTarget> },
    Legacy(InputLock),
}

/// Stored provenance and output digests of one kernel.
#[derive(Debug, Serialize, Deserialize)]
pub struct KernelRecord {
    inputs: InputLock,
    /// The runtime and architecture used to build the kernel.
    #[serde(default)]
    pub profile: KernelProfile,
    /// The guest architecture.
    pub arch: GuestArch,
    /// The configuration file digest.
    pub config_sha256: String,
    /// The kernel file digest.
    pub kernel_sha256: String,
    /// The Linux release string.
    pub release: String,
    /// The compiler version.
    pub compiler: String,
}

/// Settings from the build command.
pub struct KernelBuildOptions {
    /// The input file.
    pub file: PathBuf,
    /// The cache tag.
    pub tag: String,
    /// The search path for build tools.
    pub path: String,
    /// The number of parallel build jobs.
    pub jobs: usize,
}

/// Options for building and exporting ordinary boot files.
pub struct PortableKernelBuildOptions {
    /// The input recipe.
    pub file: PathBuf,
    /// The desired guest targets.
    pub targets: KernelTargets,
    /// The directory under which target folders are written.
    pub output_dir: PathBuf,
    /// An optional cache name for each selected target.
    pub tag: Option<String>,
    /// The search path for the build tools.
    pub path: String,
    /// The number of parallel jobs per target.
    pub jobs: usize,
}

struct BuildRequest<'a> {
    file: &'a Path,
    targets: KernelTargets,
    output_dir: Option<&'a Path>,
    tag: Option<&'a str>,
    #[cfg(unix)]
    path: &'a str,
    jobs: usize,
}

fn validate_recipe_lock<'a>(
    recipe: &'a Kernelfile,
    locks: &'a [LockedTarget],
    fragments: &[(PathBuf, String)],
) -> SandboxResult<(Option<&'a str>, Option<&'a str>)> {
    let mut expected = recipe.source_sha256.as_deref();
    let mut expected_version = recipe.source_version.as_deref();
    for lock in locks {
        let inputs = &lock.inputs;
        let (_, revision, sha) = lock.profile.config_source();
        if lock.profile.driver_kind() != recipe.driver
            || inputs.source_url != recipe.source_url
            || inputs.fragments != fragments
            || inputs.profile_revision != revision
            || inputs.profile_sha256 != sha
        {
            return Err(invalid(
                "kernel lock",
                "the recipe or fragment checksums changed",
            ));
        }
        if let Some(hash) = expected {
            verify_digest(&inputs.source_sha256, hash)?;
        }
        if expected_version.is_some_and(|version| version != inputs.source_version) {
            return Err(invalid("kernel lock", "the locked source version changed"));
        }
        expected = Some(&inputs.source_sha256);
        expected_version = Some(&inputs.source_version);
    }
    Ok((expected, expected_version))
}

async fn stage_kernel_fragments(
    files: &NativeFs,
    stage: &Path,
    base: &Path,
    recipe: &Kernelfile,
    limit: usize,
) -> SandboxResult<(Vec<(PathBuf, String)>, Vec<String>)> {
    let mut fragments = Vec::new();
    let mut args = Vec::new();
    for (index, (line, fragment)) in recipe.fragments.iter().enumerate() {
        let text = checked_text(files, &base.join(fragment), limit)
            .await
            .map_err(|error| recipe_error(*line, &format!("{}: {error}", fragment.display())))?;
        let staged = format!("fragment-{index}");
        write_output(files, &stage.join(&staged), text.as_bytes().to_vec()).await?;
        fragments.push((fragment.clone(), fetch::sha256_hex(text.as_bytes())));
        args.push(staged);
        args.push(format!("line {line} ({})", fragment.display()));
    }
    Ok((fragments, args))
}

async fn checked_text(files: &NativeFs, path: &Path, limit: usize) -> SandboxResult<String> {
    let file = files
        .open_path_async(path.to_path_buf(), OpenMode::Read)
        .await
        .map_err(|error| file_error("open the kernel input", path, error))?;
    let bounded = (limit as u64).saturating_add(1);
    let bytes = file
        .read_with_async(move |reader| {
            let mut bytes = Vec::new();
            reader.take(bounded).read_to_end(&mut bytes)?;
            Ok(bytes)
        })
        .await
        .map_err(|error| file_error("read the kernel input", path, error))?;
    if bytes.len() > limit {
        return Err(invalid(
            "kernel",
            &format!("{} exceeds {limit} bytes", path.display()),
        ));
    }
    String::from_utf8(bytes)
        .map_err(|error| invalid("kernel", &format!("{}: {error}", path.display())))
}

async fn read_output_text(
    files: &NativeFs,
    output: &Path,
    name: &str,
    limit: usize,
) -> SandboxResult<String> {
    checked_text(files, &output.join(name), limit)
        .await
        .map(|text| text.trim().to_owned())
}

async fn digest(files: &NativeFs, path: &Path) -> SandboxResult<String> {
    hash_output(files, path).await.map(|(digest, _)| digest)
}

fn verify_digest(expected: &str, actual: &str) -> SandboxResult<()> {
    if expected != actual {
        return Err(SandboxError::ArtifactHashMismatch {
            expected: expected.into(),
            actual: actual.into(),
        }
        .into());
    }
    Ok(())
}

fn json<T: Serialize>(value: &T) -> SandboxResult<Vec<u8>> {
    serde_json::to_vec_pretty(value).map_err(|error| invalid("kernel", &error.to_string()))
}

fn parse_json<T: serde::de::DeserializeOwned>(text: &str) -> SandboxResult<T> {
    serde_json::from_str(text).map_err(|error| invalid("kernel", &error.to_string()))
}

fn valid_tag(tag: &str) -> bool {
    !tag.is_empty()
        && tag.as_bytes()[0].is_ascii_alphanumeric()
        && tag
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || b"._-".contains(&byte))
}

fn target_tag(cache: &Path, name: &str, profile: KernelProfile) -> PathBuf {
    if profile == KernelProfile::FirecrackerX86_64 {
        return cache.join("tags").join(name);
    }
    cache
        .join("target-tags")
        .join(profile.driver())
        .join(export_arch(profile.arch()))
        .join(name)
}

fn release_target_tag(
    cache: &Path,
    name: ReleaseKernelName<'_>,
    profile: KernelProfile,
) -> PathBuf {
    target_tag(&cache.join("release"), name.version(), profile)
}

fn check_release_version(record: &KernelRecord, name: ReleaseKernelName<'_>) -> SandboxResult<()> {
    if record.inputs.source_version == name.version() {
        return Ok(());
    }
    Err(invalid(
        "release kernel",
        &format!(
            "the build record must use upstream Linux {}",
            name.version()
        ),
    ))
}

impl ArtifactStore {
    /// Finds a cached tag for this driver and architecture, and verifies its digest.
    ///
    /// # Errors
    /// Reports malformed names or changed cache entries.
    pub async fn named_kernel(
        &self,
        name: &str,
        driver: KernelDriver,
        arch: GuestArch,
    ) -> SandboxResult<Option<(PathBuf, KernelRecord)>> {
        #[cfg(feature = "control")]
        let verified = self.verified_cache_files().await?;
        #[cfg(not(feature = "control"))]
        let verified: Option<NativeFs> = None;
        let files = match &verified {
            Some(cache) => Arc::new(cache.clone()),
            None => self.native_files()?,
        };
        let profile = KernelProfile::for_target(driver, arch);
        let release = ReleaseKernelName::parse(name);
        let cache = if verified.is_some() {
            PathBuf::from("kernel-build")
        } else {
            self.root.join("kernel-build")
        };
        let tag = if let Some(release) = release {
            release_target_tag(&cache, release, profile)
        } else if valid_tag(name) {
            target_tag(&cache, name, profile)
        } else {
            return Err(invalid(
                "kernel tag",
                "use a plain local tag or a versioned release kernel name",
            ));
        };
        if !super::artifact_path_exists(&files, &tag).await? {
            return Ok(None);
        }
        let key = checked_text(&files, &tag, 64).await?;
        if !valid_digest(&key) {
            return Err(invalid(
                "kernel tag",
                "the cached entry identifier is invalid",
            ));
        }
        let entry = cache.join("entries").join(&key);
        let record_text = checked_text(
            &files,
            &entry.join("build.json"),
            self.limits.max_error_message,
        )
        .await?;
        verify_digest(&key, &fetch::sha256_hex(record_text.as_bytes()))?;
        let record: KernelRecord = parse_json(&record_text)?;
        if record.arch != profile.arch() || record.profile != profile {
            return Err(invalid("kernel profile", &format!("expected {profile:?}")));
        }
        if let Some(release) = release {
            check_release_version(&record, release)?;
        }
        let kernel = entry.join(profile.artifact());
        verify_digest(&record.kernel_sha256, &digest(&files, &kernel).await?)?;
        let kernel = match verified {
            Some(cache) => cache.root().join(kernel),
            None => kernel,
        };
        Ok(Some((kernel, record)))
    }

    #[cfg(all(unix, feature = "installer-runtime", feature = "images"))]
    pub(super) async fn prepare_release_kernel(
        &self,
        files: &NativeFs,
        directory: &Path,
        name: ReleaseKernelName<'_>,
        driver: KernelDriver,
        arch: GuestArch,
    ) -> SandboxResult<(PathBuf, String)> {
        let profile = KernelProfile::for_target(driver, arch);
        let path = directory.join("build.json");
        let text = checked_text(files, &path, self.limits.max_error_message).await?;
        let record: KernelRecord = parse_json(&text)?;
        if record.profile != profile || record.arch != arch {
            return Err(invalid(
                "release kernel",
                "the build record has a different target",
            ));
        }
        check_release_version(&record, name)?;
        verify_digest(
            &record.kernel_sha256,
            &digest(files, &directory.join(profile.artifact())).await?,
        )?;
        verify_digest(
            &record.config_sha256,
            &digest(files, &directory.join("resolved.config")).await?,
        )?;
        let cache = self.root.join("kernel-build");
        let entry = Self::cache_kernel(files, &cache, directory, &record).await?;
        let key = entry
            .file_name()
            .and_then(std::ffi::OsStr::to_str)
            .ok_or_else(|| invalid("release kernel", "the cached kernel has no content key"))?;
        Ok((release_target_tag(&cache, name, profile), key.to_string()))
    }

    /// Builds one kernel and publishes its cache tag.
    ///
    /// # Errors
    /// Reports invalid inputs, mismatched digests or settings, and failed tools.
    pub async fn build_kernel(
        &self,
        options: &KernelBuildOptions,
        host: &SandboxHost,
    ) -> SandboxResult<(PathBuf, KernelRecord)> {
        let mut built = self
            .build_targets(
                BuildRequest {
                    file: &options.file,
                    targets: KernelTargets::Recipe,
                    output_dir: None,
                    tag: Some(&options.tag),
                    #[cfg(unix)]
                    path: &options.path,
                    jobs: options.jobs,
                },
                host,
            )
            .await?;
        built
            .pop()
            .ok_or_else(|| invalid("kernel build", "the recipe did not select a target"))
    }

    /// Builds the selected targets and exports verified boot files and provenance.
    ///
    /// # Errors
    /// Reports invalid inputs, unavailable toolchains, and unverified outputs.
    pub async fn build_portable_kernels(
        &self,
        options: &PortableKernelBuildOptions,
        host: &SandboxHost,
    ) -> SandboxResult<Vec<(PathBuf, KernelRecord)>> {
        self.build_targets(
            BuildRequest {
                file: &options.file,
                targets: options.targets,
                output_dir: Some(&options.output_dir),
                tag: options.tag.as_deref(),
                #[cfg(unix)]
                path: &options.path,
                jobs: options.jobs,
            },
            host,
        )
        .await
    }

    async fn build_targets(
        &self,
        options: BuildRequest<'_>,
        host: &SandboxHost,
    ) -> SandboxResult<Vec<(PathBuf, KernelRecord)>> {
        if options.tag.is_some_and(|tag| {
            !valid_tag(tag)
                || tag == "default"
                || [GuestArch::X86_64, GuestArch::Aarch64]
                    .into_iter()
                    .any(|arch| tag == super::manifest::firecracker_kernel(arch).name)
        }) {
            return Err(invalid("kernel tag", "choose a new tag for a local kernel"));
        }
        crate::native::operator::require_local_operation(
            crate::native::operator::LocalOperation::Kernel,
        )?;
        if options.jobs == 0 {
            return Err(invalid("kernel build", "use at least one job"));
        }
        #[cfg(feature = "control")]
        self.verified_cache_files().await?;
        let cache = self.root.join("kernel-build");
        let stage = self.temp_beside(&cache.join("build"))?;
        let files = self.native_files()?;
        files
            .create_directory_tree_async(cache.clone(), 0o700)
            .await
            .map_err(|error| file_error("make the kernel cache", &cache, error))?;
        let staging = files
            .create_staging_directory_async(stage.clone(), 0o700)
            .await
            .map_err(|error| file_error("stage a kernel build", &stage, error))?;
        let files = files.with_staging_lifetime(&staging);
        self.build_in_stage(&options, host, &cache, &stage, &files)
            .await
    }

    async fn build_in_stage(
        &self,
        options: &BuildRequest<'_>,
        host: &SandboxHost,
        cache: &Path,
        stage: &Path,
        files: &NativeFs,
    ) -> SandboxResult<Vec<(PathBuf, KernelRecord)>> {
        let limit = self.limits.max_error_message;
        let base = options.file.parent().unwrap_or(Path::new("."));
        let recipe = Kernelfile::parse(&checked_text(files, options.file, limit).await?)?;
        let profiles = options.targets.profiles(&recipe)?;
        let mut lock_path = options.file.as_os_str().to_os_string();
        lock_path.push(".lock");
        let lock_path = PathBuf::from(lock_path);
        let guard_path = lock_path.with_extension("lock.guard");
        let recipe_guard = publication_lease(files, &guard_path).await?;
        let (mut locks, legacy) = self.read_recipe_lock(files, &lock_path).await?;
        let (fragments, args) = stage_kernel_fragments(files, stage, base, &recipe, limit).await?;
        let (expected, expected_version) = validate_recipe_lock(&recipe, &locks, &fragments)?;
        let archive = stage.join("source.tar");
        let source_sha256 = self
            .download_kernel_input(files, &recipe.source_url, &archive, expected)
            .await?;
        let mut entries = Vec::new();
        for profile in profiles {
            let work = stage.join(export_arch(profile.arch()));
            files
                .create_directory_tree_async(work.clone(), 0o700)
                .await
                .map_err(|error| file_error("make a kernel build directory", &work, error))?;
            files
                .clone_path_async(archive.clone(), work.join("source.tar"))
                .await
                .map_err(|error| file_error("stage the kernel sources", &archive, error))?;
            for name in args.iter().step_by(2) {
                let fragment = stage.join(name);
                files
                    .clone_path_async(fragment.clone(), work.join(name))
                    .await
                    .map_err(|error| file_error("stage the kernel fragment", &fragment, error))?;
            }
            let (url, revision, sha) = profile.config_source();
            self.download_kernel_input(files, &url, &work.join("profile.config"), Some(sha))
                .await?;
            self.run_kernel_build(
                options,
                host,
                &work,
                expected_version.unwrap_or_default(),
                profile,
                &args,
            )
            .await?;
            let output = work.join("output");
            let inputs = InputLock {
                source_url: recipe.source_url.clone(),
                source_version: read_output_text(files, &output, "source-version", limit).await?,
                source_sha256: source_sha256.clone(),
                profile_revision: revision.into(),
                profile_sha256: sha.into(),
                fragments: fragments.clone(),
            };
            let record = KernelRecord {
                inputs,
                profile,
                arch: profile.arch(),
                release: read_output_text(files, &output, "kernel-release", limit).await?,
                compiler: read_output_text(files, &output, "compiler", limit).await?,
                config_sha256: digest(files, &output.join("resolved.config")).await?,
                kernel_sha256: digest(files, &output.join(profile.artifact())).await?,
            };
            let entry = Self::cache_kernel(files, cache, &output, &record).await?;
            entries.push((entry, record));
            files
                .remove_directory_tree_async(work.clone())
                .await
                .map_err(|error| file_error("remove a kernel build directory", &work, error))?;
        }
        let original_lock_count = locks.len();
        for (_, record) in &entries {
            if !locks.iter().any(|lock| lock.profile == record.profile) {
                locks.push(LockedTarget {
                    profile: record.profile,
                    inputs: record.inputs.clone(),
                });
            }
        }
        let lock_changed = locks.len() != original_lock_count;
        let lock = if (legacy || !super::artifact_path_exists(files, &lock_path).await?)
            && locks.len() == 1
            && locks[0].profile == KernelProfile::FirecrackerX86_64
        {
            RecipeLock::Legacy(locks.remove(0).inputs)
        } else {
            RecipeLock::Targets { targets: locks }
        };

        let lock = lock_changed.then_some((lock_path.as_path(), &lock));
        self.publish_build(options, cache, lock, entries, recipe_guard)
            .await
    }

    async fn read_recipe_lock(
        &self,
        files: &NativeFs,
        path: &Path,
    ) -> SandboxResult<(Vec<LockedTarget>, bool)> {
        if !super::artifact_path_exists(files, path).await? {
            return Ok((Vec::new(), false));
        }
        match parse_json(&checked_text(files, path, self.limits.max_error_message).await?)? {
            RecipeLock::Legacy(inputs) => Ok((
                vec![LockedTarget {
                    profile: KernelProfile::FirecrackerX86_64,
                    inputs,
                }],
                true,
            )),
            RecipeLock::Targets { targets } => {
                if targets.is_empty()
                    || targets.iter().enumerate().any(|(index, target)| {
                        targets[..index]
                            .iter()
                            .any(|prior| prior.profile == target.profile)
                    })
                {
                    return Err(invalid("kernel lock", "the lock target list is invalid"));
                }
                Ok((targets, false))
            }
        }
    }

    #[cfg(unix)]
    async fn run_kernel_build(
        &self,
        options: &BuildRequest<'_>,
        host: &SandboxHost,
        stage: &Path,
        expected_version: &str,
        profile: KernelProfile,
        args: &[String],
    ) -> SandboxResult<()> {
        let files = self.native_files()?;
        let mut script_args = vec![
            "-c".into(),
            include_str!("kernel-build.sh").into(),
            "kernel-build".into(),
            options.jobs.to_string(),
            expected_version.into(),
            self.limits.max_unpacked_bytes.to_string(),
            self.limits.max_entries.to_string(),
            profile.driver().into(),
            profile.arch().as_str().into(),
        ];
        script_args.extend_from_slice(args);
        let stderr = stage.join("stderr");
        let child = host
            .processes
            .spawn(ProcessSpec {
                program: "/bin/bash".into(),
                args: script_args,
                cwd: stage.into(),
                env: vec![
                    ("PATH".into(), options.path.into()),
                    ("LC_ALL".into(), "C".into()),
                ],
                stdout: stage.join("stdout"),
                stderr: stderr.clone(),
                kill_with_parent: true,
                extra_fds: Vec::new(),
            })
            .await?;
        let exit = child.wait().await?;
        if exit.code != Some(0) {
            let tail = files
                .read_file_tail_async(stderr.clone(), self.limits.max_error_message)
                .await
                .map_err(|error| file_error("read kernel build errors", &stderr, error))?;
            return Err(invalid(
                "kernel build",
                &format!(
                    "{}: {exit:?}: {}",
                    export_arch(profile.arch()),
                    String::from_utf8_lossy(&tail).trim()
                ),
            ));
        }
        Ok(())
    }

    #[cfg(not(unix))]
    async fn run_kernel_build(
        &self,
        _options: &BuildRequest<'_>,
        _host: &SandboxHost,
        _stage: &Path,
        _expected_version: &str,
        _profile: KernelProfile,
        _args: &[String],
    ) -> SandboxResult<()> {
        std::future::ready(crate::native::operator::require_local_operation(
            crate::native::operator::LocalOperation::Kernel,
        ))
        .await
    }

    async fn download_kernel_input(
        &self,
        files: &NativeFs,
        url: &str,
        path: &Path,
        expected: Option<&str>,
    ) -> SandboxResult<String> {
        let mut download = fetch::open(
            &self.client,
            &self.ctx,
            self.timer()?,
            url,
            files
                .replace_path_async(path.to_path_buf(), 0o666)
                .await
                .map_err(|error| file_error("open the kernel download", path, error))?,
            expected.unwrap_or_default(),
            &self.limits,
        )
        .await?;
        while download.step().await? == fetch::Step::Chunk {}
        download.finish_digest()
    }

    async fn cache_kernel(
        files: &NativeFs,
        cache: &Path,
        output: &Path,
        record: &KernelRecord,
    ) -> SandboxResult<PathBuf> {
        let bytes = json(record)?;
        let key = fetch::sha256_hex(&bytes);
        let entries = cache.join("entries");
        let entry = entries.join(&key);
        write_output(files, &output.join("build.json"), bytes).await?;
        files
            .create_directory_tree_async(entries.clone(), 0o700)
            .await
            .map_err(|error| file_error("create kernel entries", &entries, error))?;
        if !super::artifact_path_exists(files, &entry).await? {
            if let Err(error) = files
                .rename_entry_async(output.to_path_buf(), entry.clone())
                .await
            {
                if !super::artifact_path_exists(files, &entry).await? {
                    return Err(file_error("publish a kernel cache entry", &entry, error).into());
                }
            }
        }
        verify_digest(
            &record.kernel_sha256,
            &digest(files, &entry.join(record.profile.artifact())).await?,
        )?;
        verify_digest(
            &record.config_sha256,
            &digest(files, &entry.join("resolved.config")).await?,
        )?;
        verify_digest(&key, &digest(files, &entry.join("build.json")).await?)?;
        Ok(entry)
    }

    async fn publish_build(
        &self,
        options: &BuildRequest<'_>,
        cache: &Path,
        lock: Option<(&Path, &RecipeLock)>,
        entries: Vec<(PathBuf, KernelRecord)>,
        recipe_guard: foundation_nativeapis::native::vfs::native_fs::NativeFileLock,
    ) -> SandboxResult<Vec<(PathBuf, KernelRecord)>> {
        let files = self.native_files()?;
        let mut leases = vec![
            recipe_guard,
            publication_lease(&files, &cache.join("publish.guard")).await?,
        ];
        if let Some(output) = options.output_dir {
            files
                .create_directory_tree_async(output.to_path_buf(), 0o755)
                .await
                .map_err(|error| file_error("create the kernel output directory", output, error))?;
            leases.push(publication_lease(&files, &output.join(".kernel-build.guard")).await?);
        }
        let mut publication =
            FilePublication::new(files.clone(), leases, |path| self.temp_beside(path));
        let mut result = Vec::new();
        for (entry, record) in entries {
            let artifact = record.profile.artifact();
            let mut path = entry.join(artifact);
            if let Some(root) = options.output_dir {
                let destination = root.join(export_arch(record.arch));
                files
                    .create_directory_tree_async(destination.clone(), 0o755)
                    .await
                    .map_err(|error| {
                        file_error("create the kernel output directory", &destination, error)
                    })?;
                for name in [artifact, "resolved.config", "build.json"] {
                    let source = entry.join(name);
                    publication
                        .prepare(destination.join(name), |files, temporary| async move {
                            files
                                .clone_path_async(source, temporary.clone())
                                .await
                                .map_err(|error| {
                                    file_error("stage the kernel output", &temporary, error).into()
                                })
                        })
                        .await?;
                }
                let checksums = format!(
                    "{}  {artifact}\n{}  resolved.config\n{}  build.json\n",
                    record.kernel_sha256,
                    record.config_sha256,
                    digest(&files, &entry.join("build.json")).await?
                );
                publication
                    .prepare(
                        destination.join("SHA256SUMS"),
                        |files, temporary| async move {
                            write_output(&files, &temporary, checksums.into_bytes()).await
                        },
                    )
                    .await?;
                path = destination.join(artifact);
            }
            if let Some(tag) = options.tag {
                let destination = target_tag(cache, tag, record.profile);
                if let Some(parent) = destination.parent() {
                    files
                        .create_directory_tree_async(parent.to_path_buf(), 0o700)
                        .await
                        .map_err(|error| {
                            file_error("create a kernel tag directory", parent, error)
                        })?;
                }
                let key = entry
                    .file_name()
                    .and_then(std::ffi::OsStr::to_str)
                    .ok_or_else(|| invalid("kernel cache", "the entry identifier is missing"))?;
                publication
                    .prepare(destination, |files, temporary| async move {
                        write_output(&files, &temporary, key.as_bytes().to_vec()).await
                    })
                    .await?;
            }
            result.push((path, record));
        }
        if let Some((path, recipe_lock)) = lock {
            let record = json(recipe_lock)?;
            publication
                .prepare(path.to_path_buf(), |files, temporary| async move {
                    write_output(&files, &temporary, record).await
                })
                .await?;
        }
        publication.commit().await?;
        Ok(result)
    }
}
