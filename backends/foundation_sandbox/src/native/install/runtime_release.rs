//! Select a compatible signed operator release and stage its private data.

use std::path::{Path, PathBuf};

use base64::{engine::general_purpose::STANDARD, Engine as _};
use foundation_context::Ctx;
use foundation_nativeapis::native::vfs::NativeFs;
use foundation_netio::DynNetClient;
use ml_dsa::{pkcs8::DecodePublicKey as _, MlDsa65, Signature, Verifier as _, VerifyingKey};
use serde::Deserialize;
use sha2::{Digest as _, Sha256};

use crate::native::artifacts::{fetch, tarball, ArtifactKind, ArtifactSpec, ArtifactStore};
use crate::shared::limits::ArtifactLimits;

type Error = Box<dyn std::error::Error + Send + Sync>;
type Result<T> = std::result::Result<T, Error>;

const RELEASE_INDEX: &str = "https://api.github.com/repos/ewe-studios/ewe_platform/releases";
const RELEASE_DOWNLOADS: &str = "https://github.com/ewe-studios/ewe_platform/releases/download";
const MANIFEST: &str = "operator-release.json";
const SIGNATURE: &str = "operator-release.json.sig";
const KEY: &str = include_str!("release-key.pub");

fn invalid(message: impl Into<String>) -> Error {
    std::io::Error::other(message.into()).into()
}

#[derive(Deserialize)]
struct Release {
    tag_name: String,
    draft: bool,
    prerelease: bool,
    assets: Vec<ReleaseAsset>,
}

#[derive(Deserialize)]
struct ReleaseAsset {
    name: String,
}

#[derive(Deserialize)]
struct SignedManifest {
    schema_version: u32,
    signature_algorithm: String,
    key_id: String,
    tag: String,
    assets: Vec<SignedAsset>,
}

#[derive(Deserialize)]
struct SignedAsset {
    name: String,
    size: u64,
    sha256: String,
}

#[derive(Clone, Copy, Debug, Deserialize, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum RuntimeMode {
    Static,
    Shared,
}

impl RuntimeMode {
    pub(crate) fn supported(self) -> bool {
        match self {
            Self::Static => cfg!(sandbox_static_libkrun),
            Self::Shared => !cfg!(all(target_os = "linux", target_feature = "crt-static")),
        }
    }
}

#[derive(Clone, Debug, Deserialize, serde::Serialize)]
pub(crate) struct RuntimeReceipt {
    pub(crate) tag: String,
    pub(crate) archive_sha256: String,
    pub(crate) mode: RuntimeMode,
}

pub(crate) struct ReleasedRuntime {
    pub(crate) directory: PathBuf,
    pub(crate) receipt: RuntimeReceipt,
}

pub(crate) enum Selection {
    /// The selected archive is already present in the repair store.
    Retained(RuntimeReceipt),
    Downloaded(ReleasedRuntime),
    /// The release index contains no compatible archive.
    Unavailable,
    /// Release metadata could not be reached. A verified local copy may still work.
    Offline(Error),
}

enum AssetError {
    Transport(Error),
    Invalid(Error),
}

#[derive(Clone)]
pub(crate) struct ReleaseEndpoints {
    pub(crate) index: String,
    pub(crate) downloads: String,
    pub(crate) key: String,
    #[cfg(all(feature = "testing", feature = "images"))]
    pub(crate) guest_downloads: Option<String>,
}

impl Default for ReleaseEndpoints {
    fn default() -> Self {
        Self {
            index: RELEASE_INDEX.to_owned(),
            downloads: RELEASE_DOWNLOADS.to_owned(),
            key: KEY.to_owned(),
            #[cfg(all(feature = "testing", feature = "images"))]
            guest_downloads: None,
        }
    }
}

#[cfg(feature = "testing")]
impl ReleaseEndpoints {
    /// Read a loopback fixture configuration at the executable boundary.
    pub(crate) fn testing_from_env() -> std::io::Result<Option<Self>> {
        let Ok(root) = std::env::var("EWE_TEST_RUNTIME_RELEASE") else {
            return Ok(None);
        };
        let port = root
            .strip_prefix("http://127.0.0.1:")
            .and_then(|port| port.parse::<u16>().ok())
            .filter(|port| *port > 0)
            .ok_or_else(|| std::io::Error::other("a runtime release fixture must use loopback"))?;
        let key = std::env::var("EWE_TEST_RUNTIME_RELEASE_KEY")
            .map_err(|_| std::io::Error::other("the runtime release fixture needs a public key"))?;
        let root = format!("http://127.0.0.1:{port}");
        Ok(Some(Self {
            index: format!("{root}/releases"),
            downloads: format!("{root}/download"),
            key,
            #[cfg(feature = "images")]
            guest_downloads: std::env::var_os("EWE_TEST_RUNTIME_GUEST_ASSETS")
                .map(|_| format!("{root}/download")),
        }))
    }
}

pub(crate) struct RuntimeRelease<'a> {
    ctx: &'a Ctx,
    files: &'a NativeFs,
    client: DynNetClient,
    limits: &'a ArtifactLimits,
    stage: &'a Path,
    endpoints: ReleaseEndpoints,
}

impl<'a> RuntimeRelease<'a> {
    pub(crate) fn new(
        ctx: &'a Ctx,
        files: &'a NativeFs,
        limits: &'a ArtifactLimits,
        stage: &'a Path,
    ) -> Result<Self> {
        #[cfg(feature = "testing")]
        let endpoints = ctx
            .get::<ReleaseEndpoints>()
            .map_or_else(ReleaseEndpoints::default, |endpoint| (*endpoint).clone());
        #[cfg(not(feature = "testing"))]
        let endpoints = ReleaseEndpoints::default();
        let client = ctx
            .get::<DynNetClient>()
            .ok_or_else(|| invalid("the signed release transport is unavailable"))?;
        Ok(Self {
            ctx,
            files,
            client: (*client).clone(),
            limits,
            stage,
            endpoints,
        })
    }

    pub(crate) async fn latest(
        &self,
        cache: &Path,
        retained: Option<&RuntimeReceipt>,
    ) -> Result<Selection> {
        let releases = match self.releases().await {
            Ok(releases) => releases,
            Err(AssetError::Transport(error)) => return Ok(Selection::Offline(error)),
            Err(AssetError::Invalid(error)) => return Err(error),
        };
        let target = platform_target();
        for (tag, _) in releases {
            let name = format!("agent_sandbox-{tag}-{target}.tar.gz");
            if retained
                .and_then(|receipt| version(&receipt.tag))
                .is_some_and(|installed| version(&tag).is_some_and(|selected| installed > selected))
            {
                break;
            }
            let asset = match self.signed_asset(&tag, &name).await {
                Ok(Some(asset)) => asset,
                Ok(None) => continue,
                Err(AssetError::Transport(error)) => return Ok(Selection::Offline(error)),
                Err(AssetError::Invalid(error)) => return Err(error),
            };
            let digest = asset.sha256.to_ascii_lowercase();
            if let Some(saved) =
                retained.filter(|saved| saved.tag == tag && saved.archive_sha256 == digest)
            {
                return Ok(Selection::Retained(saved.clone()));
            }
            let url = self.asset_url(&tag, &name);
            let maximum = asset.size.min(self.limits.max_download_bytes);
            let archive = ArtifactStore::new(self.ctx.clone(), cache.to_path_buf())
                .with_limits(self.limits.clone().with_max_download_bytes(maximum))
                .with_release_client(self.client.clone())
                .ensure(&ArtifactSpec {
                    name,
                    url,
                    sha256: digest.clone(),
                    kind: ArtifactKind::File,
                })
                .await?;
            if self.files.inspect_path_async(archive.clone()).await?.len() != asset.size {
                return Err(invalid(
                    "the downloaded operator archive size differs from its signed manifest",
                ));
            }
            let extracted = self.stage.join(&tag);
            tarball::unpack(self.files, &archive, &extracted, self.limits).await?;
            let directory = extracted.join(format!("agent_sandbox-{tag}-{target}"));
            if let Some(mode) = self.compatible_runtime(&directory).await? {
                return Ok(Selection::Downloaded(ReleasedRuntime {
                    directory,
                    receipt: RuntimeReceipt {
                        tag,
                        archive_sha256: digest,
                        mode,
                    },
                }));
            }
        }
        Ok(Selection::Unavailable)
    }

    async fn releases(&self) -> std::result::Result<Vec<(String, [u64; 3])>, AssetError> {
        let target = platform_target();
        let maximum = self.limits.max_runtime_index_bytes;
        let mut result = Vec::new();
        let mut total = 0;
        // GitHub accepts at most 100 releases in one page.
        let page_size = 100;
        for page in 1_u64.. {
            let url = format!("{}?per_page={page_size}&page={page}", self.endpoints.index);
            let data = self.metadata(&url, "release-index", maximum).await?;
            let releases: Vec<Release> =
                serde_json::from_slice(&data).map_err(|error| AssetError::Invalid(error.into()))?;
            total += releases.len();
            if total > self.limits.max_entries {
                return Err(AssetError::Invalid(invalid(
                    "the operator release index exceeds the entry limit",
                )));
            }
            let more = releases.len() == page_size;
            for release in releases {
                if release.draft || release.prerelease {
                    continue;
                }
                let Some(number) = version(&release.tag_name) else {
                    continue;
                };
                let archive = format!("agent_sandbox-{}-{target}.tar.gz", release.tag_name);
                if [MANIFEST, SIGNATURE, archive.as_str()]
                    .iter()
                    .all(|name| release.assets.iter().any(|asset| asset.name == *name))
                {
                    result.push((release.tag_name, number));
                }
            }
            if !more {
                break;
            }
        }
        result.sort_unstable_by_key(|item| std::cmp::Reverse(item.1));
        Ok(result)
    }

    async fn signed_asset(
        &self,
        tag: &str,
        name: &str,
    ) -> std::result::Result<Option<SignedAsset>, AssetError> {
        let maximum = self.limits.max_runtime_manifest_bytes;
        let manifest = self
            .metadata(&self.asset_url(tag, MANIFEST), MANIFEST, maximum)
            .await?;
        let signature = self
            .metadata(&self.asset_url(tag, SIGNATURE), SIGNATURE, maximum)
            .await?;
        verify_manifest(&self.endpoints.key, &manifest, &signature, tag, name)
            .map_err(AssetError::Invalid)
    }

    async fn metadata(
        &self,
        url: &str,
        name: &str,
        maximum: usize,
    ) -> std::result::Result<Vec<u8>, AssetError> {
        let timer = self
            .ctx
            .require_env()
            .map_err(|error| AssetError::Invalid(error.into()))?
            .timer()
            .ok_or_else(|| AssetError::Invalid(invalid("the release timer is unavailable")))?;
        let path = self.stage.join(name);
        let writer = self
            .files
            .replace_path_async(path.clone(), 0o600)
            .await
            .map_err(|error| AssetError::Invalid(error.into()))?;
        let limits = self.limits.clone().with_max_download_bytes(maximum as u64);
        let mut download = fetch::open(&self.client, self.ctx, timer, url, writer, "", &limits)
            .await
            .map_err(|error| AssetError::Transport(error.into()))?;
        while download
            .step()
            .await
            .map_err(|error| AssetError::Transport(error.into()))?
            == fetch::Step::Chunk
        {}
        download
            .finish()
            .map_err(|error| AssetError::Transport(error.into()))?;
        self.files
            .read_file_prefix_async(path, maximum as u64)
            .await
            .map_err(|error| AssetError::Invalid(error.into()))
    }

    fn asset_url(&self, tag: &str, asset: &str) -> String {
        format!("{}/{tag}/{asset}", self.endpoints.downloads)
    }

    async fn compatible_runtime(&self, root: &Path) -> Result<Option<RuntimeMode>> {
        use foundation_nativeapis::shared::vfs::VfsError;

        let maximum = self.limits.max_runtime_manifest_bytes;
        let Some(descriptor) = crate::native::operator::package::read_runtime_descriptor(
            self.files,
            root,
            maximum,
            self.limits.max_entries,
        )
        .await?
        else {
            return Ok(None);
        };
        if descriptor.firmware_abi != 5 {
            return Ok(None);
        }
        let libkrun = root.join(crate::native::operator::package::LIBRARY);
        let has_library = match self.files.inspect_path_async(libkrun).await {
            Ok(entry) => entry.is_file(),
            Err(error)
                if matches!(error.current_context(), VfsError::NotFound { .. })
                    || matches!(error.current_context(), VfsError::Io { source } if source.kind() == std::io::ErrorKind::NotFound) =>
            {
                false
            }
            Err(error) => return Err(error.into()),
        };
        let mode = match descriptor.mode.as_str() {
            "static" if !has_library && descriptor.dependencies.is_empty() => RuntimeMode::Static,
            "shared" if has_library => {
                for dependency in &descriptor.dependencies {
                    let path = root.join(dependency);
                    match self.files.inspect_path_async(path.clone()).await {
                        Ok(entry) if entry.is_file() => {}
                        Ok(_) => return Err(invalid("invalid private libkrun dependency file")),
                        Err(error)
                            if matches!(error.current_context(), VfsError::NotFound { .. })
                                || matches!(error.current_context(), VfsError::Io { source } if source.kind() == std::io::ErrorKind::NotFound) =>
                        {
                            return Err(invalid(format!(
                                "the private libkrun package is missing {}",
                                path.display()
                            )))
                        }
                        Err(error) => return Err(error.into()),
                    }
                }
                RuntimeMode::Shared
            }
            "static" | "shared" => {
                return Err(invalid(
                    "the libkrun library inventory does not match its runtime mode",
                ))
            }
            _ => return Ok(None),
        };
        Ok(mode.supported().then_some(mode))
    }
}

fn verify_manifest(
    pem: &str,
    data: &[u8],
    signature: &[u8],
    tag: &str,
    name: &str,
) -> Result<Option<SignedAsset>> {
    let der = STANDARD.decode(
        pem.lines()
            .filter(|line| !line.starts_with("-----"))
            .collect::<String>(),
    )?;
    let key = VerifyingKey::<MlDsa65>::from_public_key_der(&der)?;
    let signature = Signature::<MlDsa65>::try_from(signature)
        .map_err(|_| invalid("invalid operator release signature encoding"))?;
    key.verify(data, &signature)
        .map_err(|_| invalid("operator release signature did not verify"))?;
    let manifest: SignedManifest = serde_json::from_slice(data)?;
    if manifest.schema_version != 1
        || manifest.signature_algorithm != "ML-DSA-65"
        || manifest.key_id != format!("{:x}", Sha256::digest(&der))
        || manifest.tag != tag
    {
        return Err(invalid(
            "the signed operator manifest does not match the release tag or key",
        ));
    }
    let mut assets = manifest
        .assets
        .into_iter()
        .filter(|asset| asset.name == name);
    let Some(asset) = assets.next() else {
        return Ok(None);
    };
    if assets.next().is_some()
        || asset.size == 0
        || asset.sha256.len() != 64
        || !asset.sha256.bytes().all(|byte| byte.is_ascii_hexdigit())
    {
        return Err(invalid(
            "invalid operator archive entry in the signed manifest",
        ));
    }
    Ok(Some(asset))
}

fn version(tag: &str) -> Option<[u64; 3]> {
    let mut segments = tag.strip_prefix("agent_sandbox-v")?.split('.');
    let mut version = [0; 3];
    for value in &mut version {
        let segment = segments.next()?;
        if segment.is_empty() || !segment.bytes().all(|byte| byte.is_ascii_digit()) {
            return None;
        }
        *value = segment.parse().ok()?;
    }
    segments.next().is_none().then_some(version)
}

fn platform_target() -> String {
    let suffix = if cfg!(target_os = "macos") {
        "apple-darwin"
    } else {
        "unknown-linux-gnu"
    };
    format!("{}-{suffix}", std::env::consts::ARCH)
}
