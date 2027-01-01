//! Verify the catalog selection and resolve declared startup secrets on the host.

use std::{collections::BTreeSet, sync::Arc};

use foundation_context::Ctx;
use foundation_sandbox_release::preset::{resolve_preset, PresetArtifacts, PresetReference};
use foundation_sandbox_release::KernelDriver;

use crate::shared::error::{SandboxError, SandboxResult};
use crate::shared::guest_deploy::{WorkloadKind, WorkloadRequirements};
use crate::shared::ids::SlaveName;
use crate::shared::preset_startup::PresetStartup;
use crate::shared::sandboxfile::BaseRef;
use crate::shared::{BoxFuture, Secret};

type Resolve = dyn Fn(SlaveName, PresetStartup, String) -> BoxFuture<'static, SandboxResult<Secret>>
    + Send
    + Sync;

/// A project-owned policy for the startup references of an approved workload.
pub struct WorkloadStartupSecrets(Arc<Resolve>);

impl WorkloadStartupSecrets {
    /// Use the execution project's protected startup policy and secret files.
    #[must_use]
    pub fn project_files(
        files: foundation_nativeapis::native::vfs::NativeFs,
        state: std::path::PathBuf,
        max_bytes: usize,
    ) -> Self {
        Self::new(move |name, startup, reference| {
            let files = files.clone();
            let state = state.clone();
            Box::pin(async move {
                let root = files
                    .open_owned_directory_async(state.join("workload-presets"), false, 0o077)
                    .await
                    .map_err(|_| deny_policy("open the project startup policy directory"))?
                    .ok_or_else(|| deny_policy("find the project startup policy directory"))?;
                read_project_secret(&root, &name, &startup, &reference, max_bytes).await
            })
        })
    }

    /// Install a policy that checks the workload name and resolves an approved secret.
    #[must_use]
    pub fn new(
        resolve: impl Fn(SlaveName, PresetStartup, String) -> BoxFuture<'static, SandboxResult<Secret>>
            + Send
            + Sync
            + 'static,
    ) -> Self {
        Self(Arc::new(resolve))
    }
}

pub(super) async fn check(ctx: &Ctx, request: &WorkloadRequirements) -> SandboxResult<()> {
    let Some(preset) = &request.preset else {
        return Ok(());
    };
    if !matches!(request.kind, WorkloadKind::Program { arch } if arch == preset.entry.arch)
        || preset.entry.artifacts.platform().is_cloudflare()
    {
        return Err(invalid_preset(
            "the preset target does not match a native program",
        ));
    }
    let catalog = installed_catalog(ctx).await?;
    let expected = resolve_preset(
        catalog.presets_for(preset.entry.artifacts.platform()),
        PresetReference::Base(&preset.entry.base),
        preset.entry.artifacts.platform(),
        preset.entry.arch,
    )
    .map_err(|_| invalid_preset("the selected release is unavailable on this host"))?;
    if expected != &preset.entry {
        return Err(invalid_preset(
            "the selected artifacts differ from the host catalog",
        ));
    }
    if let Some(program) = &expected.program {
        if preset.startup.port != program.port
            || preset.startup.model.is_some()
            || !preset.startup.extra_model_secrets.is_empty()
            || preset.startup.ingress_secret.is_some()
        {
            return Err(invalid_preset(
                "the program requests startup settings outside its recipe",
            ));
        }
        return Ok(());
    }
    environment(ctx, request.name.clone(), Some(&preset.startup)).await?;
    Ok(())
}

#[cfg(all(unix, feature = "installer-runtime", feature = "images"))]
async fn installed_catalog(ctx: &Ctx) -> SandboxResult<foundation_sandbox_release::Catalog> {
    let embedded = crate::native::artifacts::release::embedded_catalog();
    crate::native::artifacts::ArtifactStore::for_host(ctx.clone())
        .await?
        .release_catalog(
            option_env!("FOUNDATION_SANDBOX_RELEASE_TAG"),
            embedded.as_deref(),
        )
        .await
}

#[cfg(not(all(unix, feature = "installer-runtime", feature = "images")))]
// The stub keeps the async shape of the installed-catalog definition above.
fn installed_catalog(
    _ctx: &Ctx,
) -> std::future::Ready<SandboxResult<foundation_sandbox_release::Catalog>> {
    std::future::ready(Err(SandboxError::UnsupportedCapability {
        capability: "installed workload preset catalog".into(),
    }
    .into()))
}

pub(super) fn verify_base(
    request: &WorkloadRequirements,
    received: Option<&BaseRef>,
) -> SandboxResult<()> {
    let Some(preset) = &request.preset else {
        return Ok(());
    };
    let matched = match (&preset.entry.artifacts, received) {
        (PresetArtifacts::Docker { image }, Some(BaseRef::Oci(base))) => base == &image.location,
        (
            PresetArtifacts::Firecracker { .. } | PresetArtifacts::Libkrun { .. },
            Some(BaseRef::Image(crate::shared::spec::ImageRef::Tag(base))),
        ) => base == &preset.entry.base,
        _ => false,
    };
    if matched {
        Ok(())
    } else {
        Err(invalid_preset(
            "the packaged recipe base differs from the catalog selection",
        ))
    }
}

/// Resolve authorized startup secret environment pairs for a workload preset.
///
/// # Errors
/// Returns an invalid spec, unconfigured host, or unauthorized error when a secret cannot be resolved.
pub async fn environment(
    ctx: &Ctx,
    workload: SlaveName,
    startup: Option<&PresetStartup>,
) -> SandboxResult<Vec<(String, String)>> {
    let Some(startup) = startup else {
        return Ok(Vec::new());
    };
    let references = startup
        .model
        .iter()
        .map(|model| &model.reference)
        .chain(startup.extra_model_secrets.iter())
        .chain(startup.ingress_secret.iter());
    if references.clone().next().is_none() {
        return Ok(Vec::new());
    }
    let policy = ctx
        .get::<WorkloadStartupSecrets>()
        .ok_or(SandboxError::HostNotConfigured)?;
    let mut used = BTreeSet::new();
    let mut values = Vec::new();
    for name in references {
        if !valid_reference(name) || !used.insert(name) {
            return Err(invalid_preset(
                "use distinct uppercase startup secret names",
            ));
        }
        let value = (policy.0)(workload.clone(), startup.clone(), name.clone())
            .await
            .map_err(|_| SandboxError::Unauthorized)?;
        if value.is_empty() {
            return Err(SandboxError::Unauthorized.into());
        }
        values.push((name.clone(), value.expose().to_owned()));
    }
    Ok(values)
}

fn invalid_preset(reason: &str) -> foundation_errstacks::ErrorTrace<SandboxError> {
    SandboxError::InvalidSpec {
        field: "workload preset".into(),
        reason: reason.into(),
    }
    .into()
}

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct StartupGrant {
    name: SlaveName,
    model: Option<crate::shared::preset_startup::ModelSecretScope>,
    #[serde(default)]
    extra_model_secrets: Vec<String>,
    ingress_secret: Option<String>,
}

async fn read_project_secret(
    files: &foundation_nativeapis::native::vfs::NativeFs,
    name: &SlaveName,
    startup: &PresetStartup,
    reference: &str,
    max_bytes: usize,
) -> SandboxResult<Secret> {
    let data = read_owned(files, "/grants.json".into(), max_bytes)
        .await
        .map_err(|_| deny_policy("read the project startup grants"))?;
    let grants: Vec<StartupGrant> = serde_json::from_slice(&data)
        .map_err(|_| deny_policy("decode the project startup grants"))?;
    let mut matching = grants.iter().filter(|grant| &grant.name == name);
    let grant = matching
        .next()
        .ok_or_else(|| deny_policy("find an authorized workload name"))?;
    if matching.next().is_some()
        || grant.model != startup.model
        || grant.extra_model_secrets != startup.extra_model_secrets
        || grant.ingress_secret != startup.ingress_secret
        || !valid_reference(reference)
    {
        return Err(deny_policy("match the declared secret destination").into());
    }
    let secrets = files
        .open_owned_directory_async("/secrets", false, 0o077)
        .await
        .map_err(|_| deny_policy("open the authorized startup references"))?
        .ok_or_else(|| deny_policy("find the authorized startup references"))?;
    let bytes = read_owned(&secrets, format!("/{reference}"), max_bytes)
        .await
        .map_err(|_| deny_policy("read the authorized startup reference"))?;
    let value = String::from_utf8(bytes).map_err(|_| SandboxError::Unauthorized)?;
    let value = value.trim();
    if value.is_empty() || value.bytes().any(|byte| byte.is_ascii_control()) {
        return Err(SandboxError::Unauthorized.into());
    }
    Ok(Secret::new(value))
}

fn valid_reference(name: &str) -> bool {
    name.as_bytes().first().is_some_and(u8::is_ascii_uppercase)
        && name
            .bytes()
            .all(|byte| byte.is_ascii_uppercase() || byte.is_ascii_digit() || byte == b'_')
}

async fn read_owned(
    files: &foundation_nativeapis::native::vfs::NativeFs,
    path: String,
    max_bytes: usize,
) -> SandboxResult<Vec<u8>> {
    use foundation_nativeapis::shared::vfs::AsyncVfsFile as _;
    let file = files
        .open_owned_read_async(path)
        .await
        .map_err(|_| SandboxError::Unauthorized)?;
    let size = file
        .size_async()
        .await
        .map_err(|_| SandboxError::Unauthorized)?;
    if size > max_bytes as u64 {
        return Err(SandboxError::Unauthorized.into());
    }
    let data = file
        .read_at_async(max_bytes.saturating_add(1), 0)
        .await
        .map_err(|_| SandboxError::Unauthorized)?;
    if data.len() as u64 != size {
        return Err(SandboxError::Unauthorized.into());
    }
    Ok(data)
}

pub(super) async fn kernel_name(
    ctx: &Ctx,
    request: &WorkloadRequirements,
) -> SandboxResult<Option<String>> {
    let Some(preset) = &request.preset else {
        return Ok(None);
    };
    let (kernel, driver) = match &preset.entry.artifacts {
        PresetArtifacts::Firecracker { kernel, driver, .. } => (kernel, *driver),
        PresetArtifacts::Libkrun { kernel, .. } => (kernel, KernelDriver::Libkrun),
        _ => return Ok(None),
    };
    let catalog = installed_catalog(ctx).await?;
    let expected = catalog
        .kernels
        .iter()
        .find(|entry| {
            entry.arch == preset.entry.arch
                && entry.driver == driver
                && entry.file == kernel.location
                && entry.sha256 == kernel.sha256
        })
        .ok_or_else(|| {
            invalid_preset("the matching preset kernel is not in the installed release")
        })?;
    let name = expected
        .name
        .clone()
        .ok_or_else(|| invalid_preset("the matching preset kernel has no release name"))?;
    Ok(Some(name))
}

pub(super) async fn ingress_secret(
    ctx: &Ctx,
    name: &SlaveName,
    startup: &PresetStartup,
) -> SandboxResult<Option<Secret>> {
    let Some(reference) = &startup.ingress_secret else {
        return Ok(None);
    };
    if !valid_reference(reference) {
        return Err(SandboxError::Unauthorized.into());
    }
    let policy = ctx
        .get::<WorkloadStartupSecrets>()
        .ok_or(SandboxError::HostNotConfigured)?;
    let secret = (policy.0)(name.clone(), startup.clone(), reference.clone())
        .await
        .map_err(|_| SandboxError::Unauthorized)?;
    if secret.is_empty() || secret.expose().bytes().any(|byte| byte.is_ascii_control()) {
        return Err(SandboxError::Unauthorized.into());
    }
    Ok(Some(secret))
}

const PRESET_BASE: &str = "ewe.preset.base";
const PRESET_DIGEST: &str = "ewe.preset.digest";

pub(super) fn allow_existing(
    request: &WorkloadRequirements,
    info: &crate::shared::control::SandboxInfo,
) -> SandboxResult<()> {
    let recorded = info.labels.get(PRESET_BASE);
    match &request.preset {
        None if recorded.is_none() => Ok(()),
        Some(preset)
            if recorded == Some(&preset.entry.base)
                && info
                    .labels
                    .get(PRESET_DIGEST)
                    .is_some_and(|value| value == selected_digest(preset)) =>
        {
            Ok(())
        }
        _ => Err(SandboxError::NameConflict {
            name: request.name.to_string(),
        }
        .into()),
    }
}

pub(super) fn label(spec: &mut crate::shared::spec::SandboxSpec, request: &WorkloadRequirements) {
    if let Some(preset) = &request.preset {
        spec.labels
            .insert(PRESET_BASE.into(), preset.entry.base.clone());
        spec.labels
            .insert(PRESET_DIGEST.into(), selected_digest(preset).to_owned());
    }
}

fn selected_digest(preset: &crate::shared::guest_deploy::WorkloadPreset) -> &str {
    match &preset.entry.artifacts {
        PresetArtifacts::Docker { image } | PresetArtifacts::CloudflareContainer { image } => {
            &image.sha256
        }
        PresetArtifacts::Firecracker { disk, .. } | PresetArtifacts::Libkrun { disk, .. } => {
            &disk.sha256
        }
        PresetArtifacts::CloudflareWorker { modules, .. } => &modules.sha256,
    }
}

fn deny_policy(action: &str) -> SandboxError {
    tracing::debug!(action, "workload startup policy denied the request");
    SandboxError::Unauthorized
}
