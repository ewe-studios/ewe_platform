//! Select a container class and retain its binding for scoped calls.

use foundation_sandbox::cloudflare::{INDEX_BINDING, SANDBOX_BINDING};
use foundation_sandbox::shared::cloudflare::routing::create_rootfs;
use foundation_sandbox::shared::error::{SandboxError, SandboxResult};
use foundation_sandbox::shared::ids::SandboxId;
use foundation_sandbox::shared::image_reference::OciReference;
use foundation_sandbox::shared::spec::RootFs;
use worker::{Env, Method, Request, RequestInit};

pub(crate) const ALTERNATE_BINDING: &str = "SANDBOX_ALTERNATE";
pub(crate) const PRIMARY_IMAGE: &str = "SANDBOX_PRIMARY_IMAGE";
pub(crate) const ALTERNATE_IMAGE: &str = "SANDBOX_ALTERNATE_IMAGE";

pub(crate) fn select(env: &Env, body: &[u8]) -> SandboxResult<&'static str> {
    let primary = env.var(PRIMARY_IMAGE).map_or_else(
        |_| foundation_sandbox::shared::CLOUDFLARE_SANDBOX_IMAGE.to_string(),
        |value| value.to_string(),
    );
    let root = create_rootfs(body)?;
    let alternate = match env.var(ALTERNATE_IMAGE) {
        Ok(value) => Some(value.to_string()),
        Err(_) => None,
    };
    if let Some(alternate) = &alternate {
        let first = OciReference::parse(&primary)?;
        let second = OciReference::parse(alternate)?;
        let first = first.reference.digest();
        let second = second.reference.digest();
        if first.is_none() || second.is_none() || first == second {
            return Err(SandboxError::InvalidSpec {
                field: "container_classes".into(),
                reason: "configure two different image digests".into(),
            }
            .into());
        }
    }
    match root {
        RootFs::ContainerImage(image) if image == primary => Ok(SANDBOX_BINDING),
        RootFs::ContainerImage(image) if alternate.as_ref() == Some(&image) => {
            env.durable_object(ALTERNATE_BINDING).map_err(|_| {
                SandboxError::UnsupportedCapability {
                    capability: "container_class".into(),
                }
            })?;
            Ok(ALTERNATE_BINDING)
        }
        _ => Err(SandboxError::UnsupportedRootFs.into()),
    }
}

async fn index(
    env: &Env,
    id: &SandboxId,
    method: Method,
    keyed_binding: Option<&str>,
) -> SandboxResult<u16> {
    let failure = |error: worker::Error| SandboxError::Io {
        op: "route sandbox class".into(),
        message: error.to_string(),
    };
    let stub = env
        .durable_object(INDEX_BINDING)
        .map_err(failure)?
        .get_by_name("index")
        .map_err(failure)?;
    let mut init = RequestInit::new();
    init.with_method(method);
    if let Some(binding) = keyed_binding {
        let headers = worker::Headers::new();
        headers.set("ewe-create-class", binding).map_err(failure)?;
        init.with_headers(headers);
    }
    let url = format!(
        "https://index.rpc{}{id}",
        foundation_sandbox::cloudflare::CLASS_ROUTE_PREFIX
    );
    let request = Request::new_with_init(&url, &init).map_err(failure)?;
    Ok(stub
        .fetch_with_request(request)
        .await
        .map_err(failure)?
        .status_code())
}

pub(crate) async fn reserve(env: &Env, id: &SandboxId) -> SandboxResult<()> {
    let status = index(env, id, Method::Put, None).await?;
    if status == 204 {
        return Ok(());
    }
    Err(SandboxError::SubstrateApi {
        status,
        message: "cannot reserve the sandbox class".into(),
    }
    .into())
}

pub(crate) async fn reserve_keyed(env: &Env, id: &SandboxId, binding: &str) -> SandboxResult<()> {
    let status = index(env, id, Method::Put, Some(binding)).await?;
    match status {
        204 => Ok(()),
        409 => Err(SandboxError::InvalidSpec {
            field: "create_request".into(),
            reason: "the sandbox identity already has a different class".into(),
        }
        .into()),
        _ => Err(SandboxError::SubstrateApi {
            status,
            message: "cannot reserve the sandbox class".into(),
        }
        .into()),
    }
}

pub(crate) async fn binding(env: &Env, id: &SandboxId) -> SandboxResult<&'static str> {
    if env.var(ALTERNATE_IMAGE).is_err() && env.durable_object(ALTERNATE_BINDING).is_err() {
        return Ok(SANDBOX_BINDING);
    }
    match index(env, id, Method::Get, None).await? {
        204 => Ok(ALTERNATE_BINDING),
        404 => Ok(SANDBOX_BINDING),
        status => Err(SandboxError::SubstrateApi {
            status,
            message: "cannot read the sandbox class".into(),
        }
        .into()),
    }
}
