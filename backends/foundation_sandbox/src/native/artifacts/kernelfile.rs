//! Recipes and the verified local kernel cache.

use std::io;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::shared::error::{SandboxError, SandboxResult};
use crate::shared::host::{HostFs, ProcessSpec, SandboxHost};
use crate::shared::spec::GuestArch;

use super::{fetch, invalid, ArtifactStore};

const PROFILE: &str = "firecracker/x86_64";
const PROFILE_REVISION: &str = "7db02adc28eaeb5f54a0d4a8c312e7e9954070b6";
const PROFILE_SHA: &str = "391d8d498f89e56b391be5ea4a7501ebc44e6d094331ecaabdefed1da6b28a96";
const VERSION: &str = "6.1.155";
const SOURCE_URL: &str = "https://cdn.kernel.org/pub/linux/kernel/v6.x/linux-6.1.155.tar.xz";
const SOURCE_SHA: &str = "c29387aeee085fbcbd91236224b9df805063bac43615e75cea2c6b29604a5c73";

/// One Linux kernel recipe.
#[derive(Debug)]
pub struct Kernelfile {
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
        let mut profile = false;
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
                "PROFILE" if !profile && value == PROFILE => profile = true,
                "PROFILE" => return Err(recipe_error(line, "use one PROFILE firecracker/x86_64")),
                "CONFIG" if !value.is_empty() && !Path::new(value).is_absolute() => {
                    fragments.push((line, PathBuf::from(value)));
                }
                "CONFIG" => return Err(recipe_error(line, "CONFIG needs a relative file path")),
                _ => return Err(recipe_error(line, "unknown instruction")),
            }
        }
        let (source_url, source_sha256, source_version) =
            source.ok_or_else(|| invalid("Kernelfile", "FROM is missing"))?;
        if !profile {
            return Err(invalid("Kernelfile", "PROFILE is missing"));
        }
        Ok(Self {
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
    if value == format!("linux:{VERSION}") {
        return Ok((
            SOURCE_URL.into(),
            Some(SOURCE_SHA.into()),
            Some(VERSION.into()),
        ));
    }
    let Some((url, option)) = value
        .strip_prefix('"')
        .and_then(|text| text.split_once('"'))
    else {
        return Err(recipe_error(
            line,
            "use linux:6.1.155 or a quoted HTTPS archive address",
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
            ))
        }
    };
    if url == SOURCE_URL {
        if supplied
            .as_deref()
            .is_some_and(|digest| digest != SOURCE_SHA)
        {
            return Err(recipe_error(
                line,
                "WITH_SHA conflicts with the checked source digest",
            ));
        }
        return Ok((url.into(), Some(SOURCE_SHA.into()), Some(VERSION.into())));
    }
    Ok((url.into(), supplied, None))
}

/// Exact inputs of a successful build.
#[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
struct InputLock {
    source_url: String,
    source_version: String,
    source_sha256: String,
    profile_revision: String,
    profile_sha256: String,
    fragments: Vec<(PathBuf, String)>,
}

/// Stored provenance and output digests of one kernel.
#[derive(Debug, Serialize, Deserialize)]
pub struct KernelRecord {
    inputs: InputLock,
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

fn checked_text(fs: &dyn HostFs, path: &Path, limit: usize) -> SandboxResult<String> {
    if fs.file_size(path)? > limit as u64 {
        return Err(invalid(
            "kernel",
            &format!("{} exceeds {limit} bytes", path.display()),
        ));
    }
    String::from_utf8(fs.read(path, limit)?)
        .map_err(|error| invalid("kernel", &format!("{}: {error}", path.display())))
}

fn digest(fs: &dyn HostFs, path: &Path) -> SandboxResult<String> {
    let mut file = fs.open_read(path)?;
    let mut hash = Sha256::new();
    io::copy(&mut file, &mut hash).map_err(|error| SandboxError::Io {
        op: format!("hash {}", path.display()),
        message: error.to_string(),
    })?;
    Ok(fetch::hex(&hash.finalize()))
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

impl ArtifactStore {
    pub(super) fn read_local_kernel(
        &self,
        name: &str,
        arch: GuestArch,
    ) -> SandboxResult<Option<(PathBuf, KernelRecord)>> {
        if !valid_tag(name) {
            return Err(invalid(
                "kernel tag",
                "use letters, digits, dots, hyphens, or underscores",
            ));
        }
        let cache = self.root.join("kernel-build");
        let tag = cache.join("tags").join(name);
        if !self.fs.exists(&tag) {
            return Ok(None);
        }
        let key = checked_text(self.fs.as_ref(), &tag, 64)?;
        if !valid_digest(&key) {
            return Err(invalid(
                "kernel tag",
                "the cached entry identifier is invalid",
            ));
        }
        let entry = cache.join("entries").join(&key);
        let record_text = checked_text(
            self.fs.as_ref(),
            &entry.join("build.json"),
            self.limits.max_error_message,
        )?;
        verify_digest(&key, &fetch::sha256_hex(record_text.as_bytes()))?;
        let record: KernelRecord = parse_json(&record_text)?;
        if record.arch != arch {
            return Err(invalid("kernel architecture", arch.as_str()));
        }
        let kernel = entry.join("vmlinux");
        verify_digest(&record.kernel_sha256, &digest(self.fs.as_ref(), &kernel)?)?;
        Ok(Some((kernel, record)))
    }

    /// Builds and publishes one local Firecracker kernel.
    ///
    /// # Errors
    /// Reports invalid inputs, mismatched digests or settings, and failed tools.
    pub async fn build_kernel(
        &self,
        options: &KernelBuildOptions,
        host: &SandboxHost,
    ) -> SandboxResult<(PathBuf, KernelRecord)> {
        if !valid_tag(&options.tag)
            || options.tag == "default"
            || options.tag == super::manifest::firecracker_kernel(GuestArch::X86_64).name
        {
            return Err(invalid("kernel tag", "choose a new tag for a local kernel"));
        }
        if GuestArch::host() != GuestArch::X86_64 || options.jobs == 0 {
            return Err(invalid(
                "kernel build",
                "use an x86-64 Linux host and at least one job",
            ));
        }
        let fs = self.fs.as_ref();
        let cache = self.root.join("kernel-build");
        let stage = self.temp_beside(&cache.join("build"))?;
        fs.create_dir_all(&stage, 0o700)?;
        let result = self.build_in_stage(options, host, &cache, &stage).await;
        if let Err(error) = fs.remove_dir_all(&stage) {
            tracing::warn!(%error, path = %stage.display(), "cannot remove kernel build directory");
        }
        result
    }

    async fn build_in_stage(
        &self,
        options: &KernelBuildOptions,
        host: &SandboxHost,
        cache: &Path,
        stage: &Path,
    ) -> SandboxResult<(PathBuf, KernelRecord)> {
        let fs = self.fs.as_ref();
        let limit = self.limits.max_error_message;
        let file = &options.file;
        let base = file
            .parent()
            .filter(|path| !path.as_os_str().is_empty())
            .unwrap_or(Path::new("."));
        let recipe = Kernelfile::parse(&checked_text(fs, file, limit)?)?;
        let mut lock_path = file.as_os_str().to_os_string();
        lock_path.push(".lock");
        let lock_path = PathBuf::from(lock_path);
        let guard_path = lock_path.with_extension("lock.guard");
        fs.write(&guard_path, b"")?;
        let _guard = fs.lock_exclusive(&guard_path)?;
        let previous: Option<InputLock> = if fs.exists(&lock_path) {
            Some(parse_json(&checked_text(fs, &lock_path, limit)?)?)
        } else {
            None
        };
        let mut fragments = Vec::new();
        let mut args = Vec::new();
        for (index, (line, fragment)) in recipe.fragments.iter().enumerate() {
            let text = checked_text(fs, &base.join(fragment), limit).map_err(|error| {
                recipe_error(*line, &format!("{}: {error}", fragment.display()))
            })?;
            let staged = format!("fragment-{index}");
            fs.write(&stage.join(&staged), text.as_bytes())?;
            fragments.push((fragment.clone(), fetch::sha256_hex(text.as_bytes())));
            args.push(staged);
            args.push(format!("line {line} ({})", fragment.display()));
        }
        let expected = if let Some(previous) = &previous {
            if previous.source_url != recipe.source_url
                || previous.profile_revision != PROFILE_REVISION
                || previous.profile_sha256 != PROFILE_SHA
                || previous.fragments != fragments
            {
                return Err(invalid(
                    "kernel lock",
                    "the recipe or fragment checksums changed",
                ));
            }
            if let Some(supplied) = &recipe.source_sha256 {
                verify_digest(&previous.source_sha256, supplied)?;
            }
            Some(previous.source_sha256.as_str())
        } else {
            recipe.source_sha256.as_deref()
        };
        let source_sha256 = self
            .download_kernel_input(&recipe.source_url, &stage.join("source.tar"), expected)
            .await?;
        let profile_url = format!("https://raw.githubusercontent.com/firecracker-microvm/firecracker/{PROFILE_REVISION}/resources/guest_configs/microvm-kernel-ci-x86_64-6.1.config");
        self.download_kernel_input(
            &profile_url,
            &stage.join("profile.config"),
            Some(PROFILE_SHA),
        )
        .await?;
        let expected_version = previous
            .as_ref()
            .map(|lock| lock.source_version.as_str())
            .or(recipe.source_version.as_deref())
            .unwrap_or_default();
        self.run_kernel_build(options, host, stage, expected_version, args)
            .await?;
        let output = stage.join("output");
        let release = checked_text(fs, &output.join("kernel-release"), limit)?
            .trim()
            .to_owned();
        let compiler = checked_text(fs, &output.join("compiler"), limit)?
            .trim()
            .to_owned();
        let inputs = InputLock {
            source_url: recipe.source_url,
            source_version: release.clone(),
            source_sha256,
            profile_revision: PROFILE_REVISION.into(),
            profile_sha256: PROFILE_SHA.into(),
            fragments,
        };
        let record = KernelRecord {
            inputs,
            arch: GuestArch::X86_64,
            release,
            compiler,
            config_sha256: digest(fs, &output.join("resolved.config"))?,
            kernel_sha256: digest(fs, &output.join("vmlinux"))?,
        };
        self.publish_kernel(cache, stage, &lock_path, &options.tag, record)
    }

    async fn run_kernel_build(
        &self,
        options: &KernelBuildOptions,
        host: &SandboxHost,
        stage: &Path,
        expected_version: &str,
        args: Vec<String>,
    ) -> SandboxResult<()> {
        let fs = self.fs.as_ref();
        let mut script_args = vec![
            "-c".into(),
            include_str!("kernel-build.sh").into(),
            "kernel-build".into(),
            options.jobs.to_string(),
            expected_version.into(),
            self.limits.max_unpacked_bytes.to_string(),
            self.limits.max_entries.to_string(),
        ];
        script_args.extend(args);
        let stderr = stage.join("stderr");
        let child = host.processes.spawn(ProcessSpec {
            program: "/bin/bash".into(),
            args: script_args,
            cwd: stage.into(),
            env: vec![
                ("PATH".into(), options.path.clone()),
                ("LC_ALL".into(), "C".into()),
            ],
            stdout: stage.join("stdout"),
            stderr: stderr.clone(),
            kill_with_parent: true,
            extra_fds: Vec::new(),
        })?;
        let exit = child.wait().await?;
        if exit.code != Some(0) {
            let tail = fs.tail(&stderr, self.limits.max_error_message)?;
            return Err(invalid(
                "kernel build",
                &format!("{exit:?}: {}", String::from_utf8_lossy(&tail).trim(),),
            ));
        }
        Ok(())
    }

    async fn download_kernel_input(
        &self,
        url: &str,
        path: &Path,
        expected: Option<&str>,
    ) -> SandboxResult<String> {
        let mut download = fetch::open(
            &self.client,
            &self.ctx,
            self.timer()?,
            url,
            self.fs.create_file(path)?,
            expected.unwrap_or_default(),
            &self.limits,
        )
        .await?;
        while download.step().await? == fetch::Step::Chunk {}
        download.finish_digest()
    }

    fn publish_kernel(
        &self,
        cache: &Path,
        stage: &Path,
        lock_path: &Path,
        tag: &str,
        record: KernelRecord,
    ) -> SandboxResult<(PathBuf, KernelRecord)> {
        let fs = self.fs.as_ref();
        let output = stage.join("output");
        let bytes = json(&record)?;
        let key = fetch::sha256_hex(&bytes);
        let entry = cache.join("entries").join(&key);
        fs.write(&output.join("build.json"), &bytes)?;
        fs.create_dir_all(&cache.join("entries"), 0o700)?;
        if !fs.exists(&entry) {
            if let Err(error) = fs.rename(&output, &entry) {
                if !fs.exists(&entry) {
                    return Err(error);
                }
            }
        }
        let kernel = entry.join("vmlinux");
        verify_digest(&record.kernel_sha256, &digest(fs, &kernel)?)?;
        verify_digest(
            &record.config_sha256,
            &digest(fs, &entry.join("resolved.config"))?,
        )?;
        verify_digest(&key, &digest(fs, &entry.join("build.json"))?)?;
        if !fs.exists(lock_path) {
            let temp = self.temp_beside(lock_path)?;
            fs.write(&temp, &json(&record.inputs)?)?;
            if let Err(error) = fs.rename(&temp, lock_path) {
                let _ = fs.remove_file(&temp);
                return Err(error);
            }
        }
        fs.create_dir_all(&cache.join("tags"), 0o700)?;
        fs.write(&stage.join("tag"), key.as_bytes())?;
        fs.rename(&stage.join("tag"), &cache.join("tags").join(tag))?;
        Ok((kernel, record))
    }
}
