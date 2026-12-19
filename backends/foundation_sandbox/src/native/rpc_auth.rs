//! Authenticate native control and named guest calls.

use std::sync::Arc;

use foundation_connectrpc::shared::interceptor::{
    Interceptor, StreamCall, StreamingClientFunc, StreamingHandlerFunc, UnaryCall, UnaryFunc,
};
use foundation_errstacks::ErrorTrace;
use foundation_netio::shared::http::SimpleHeader;

use crate::shared::error::{SandboxError, SandboxResult};
use crate::shared::ids::{SlaveName, SLAVE_NAME_HEADER};
use crate::shared::rpc::slave::procedure;
use crate::shared::Secret;

/// Refuses every call that does not carry the served token.
#[derive(Clone)]
pub(super) struct BearerAuth {
    token: Secret,
    name: Option<SlaveName>,
    max_error_message: usize,
}

impl BearerAuth {
    pub(super) fn new(token: Secret, max_error_message: usize) -> Self {
        Self {
            token,
            name: None,
            max_error_message,
        }
    }

    #[cfg(all(target_os = "linux", feature = "slave"))]
    pub(super) fn with_slave_name(mut self, name: SlaveName) -> Self {
        self.name = Some(name);
        self
    }

    /// The `Authorization` header of a call.
    fn check(&self, ctx: &foundation_connectrpc::RpcCtx) -> SandboxResult<()> {
        let header = ctx
            .request
            .headers
            .get(&SimpleHeader::AUTHORIZATION)
            .and_then(|values| values.first())
            .map(String::as_str);
        if !Secret::from_bearer(header).is_some_and(|provided| provided.ct_eq(&self.token)) {
            return Err(SandboxError::Unauthorized.into());
        }
        if let Some(name) = &self.name {
            let expected = ctx
                .request
                .headers
                .get(&SimpleHeader::custom(SLAVE_NAME_HEADER));
            match expected.map(Vec::as_slice) {
                Some([value]) if value == name.as_str() => {}
                None if ctx.request.spec.procedure.trim_start_matches('/')
                    == procedure::INFO.trim_start_matches('/') => {}
                _ => return Err(SandboxError::Unauthorized.into()),
            }
        }
        Ok(())
    }

    #[cfg(feature = "control")]
    fn authenticated_context(
        &self,
        ctx: foundation_connectrpc::RpcCtx,
    ) -> foundation_connectrpc::RpcCtx {
        use sha2::{Digest as _, Sha256};
        let fingerprint = format!(
            "native-bearer:{:x}",
            Sha256::digest(self.token.expose().as_bytes())
        );
        let ctx = ctx.with_extension(crate::shared::control::BackgroundExecCaller::verified(
            fingerprint.clone(),
        ));
        #[cfg(feature = "workload-delivery")]
        let ctx = ctx.with_extension(super::workload_receive::WorkloadCaller::Bearer(fingerprint));
        ctx
    }

    #[cfg(not(feature = "control"))]
    fn authenticated_context(
        &self,
        ctx: foundation_connectrpc::RpcCtx,
    ) -> foundation_connectrpc::RpcCtx {
        ctx
    }

    /// The error that a refused call returns.
    fn error(&self) -> ErrorTrace<foundation_connectrpc::ConnectError> {
        ErrorTrace::new(SandboxError::Unauthorized.to_connect(self.max_error_message))
    }
}

impl Interceptor for BearerAuth {
    fn wrap_unary(&self, next: UnaryFunc) -> UnaryFunc {
        let this = self.clone();
        Arc::new(move |ctx: foundation_connectrpc::RpcCtx, call: UnaryCall| {
            let this = this.clone();
            let next = next.clone();
            Box::pin(async move {
                this.check(&ctx).map_err(|_| this.error())?;
                next(this.authenticated_context(ctx), call).await
            })
        })
    }

    fn wrap_streaming_client(&self, next: StreamingClientFunc) -> StreamingClientFunc {
        next
    }

    fn wrap_streaming_handler(&self, next: StreamingHandlerFunc) -> StreamingHandlerFunc {
        let this = self.clone();
        Arc::new(
            move |ctx: foundation_connectrpc::RpcCtx, call: StreamCall| {
                let this = this.clone();
                let next = next.clone();
                Box::pin(async move {
                    this.check(&ctx).map_err(|_| this.error())?;
                    next(this.authenticated_context(ctx), call).await
                })
            },
        )
    }
}

/// Read a named slave credential from a bounded operator-supplied file.
pub(super) async fn read_slave_token(
    files: &foundation_nativeapis::native::vfs::NativeFs,
    path: &std::path::Path,
    limit: usize,
) -> SandboxResult<Secret> {
    use foundation_nativeapis::shared::vfs::OpenMode;
    use std::io::Read as _;

    let error = |error| SandboxError::Io {
        op: "read the named slave credential".to_owned(),
        message: format!("{}: {error}", path.display()),
    };
    let file = files
        .open_path_async(path.to_path_buf(), OpenMode::Read)
        .await
        .map_err(error)?;
    let bytes = file
        .read_with_async(move |reader| {
            let mut bytes = Vec::new();
            reader.take(limit as u64).read_to_end(&mut bytes)?;
            Ok(bytes)
        })
        .await
        .map_err(error)?;
    let token = std::str::from_utf8(&bytes)
        .ok()
        .and_then(|text| text.lines().next())
        .map(str::trim);
    token
        .and_then(|value| Secret::from_bearer(Some(&format!("Bearer {value}"))))
        .ok_or_else(|| {
            SandboxError::InvalidSpec {
                field: "token-file".to_string(),
                reason: "the first line must contain a valid bearer credential".to_string(),
            }
            .into()
        })
}
