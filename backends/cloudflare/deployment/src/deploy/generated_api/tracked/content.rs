//! Confirm the active deployment and exact stored script modules after interruption.

use std::collections::BTreeMap;

use foundation_netio::shared::http::SimpleHeader;
use multer::{Constraints, Multipart, SizeLimit};
use sha2::{Digest, Sha256};

use crate::deploy::{
    host::StagedWorker, wrangler::WranglerOutputLimits, DeployError, DeploymentId,
};
use crate::generated::workers::{worker_script_get_content_request, WorkerScriptGetContentArgs};

use super::{conflict, GeneratedCloudflareApi};

/// The expected type and bytes of one uploaded module.
pub struct WorkerContentDigest<'a> {
    pub name: &'a str,
    pub media: &'a str,
    pub length: u64,
    pub sha256: &'a str,
}

impl GeneratedCloudflareApi {
    /// Enable the route of a previously reconciled deployment.
    ///
    /// # Errors
    /// Reports a different active deployment or an unconfirmed route.
    pub async fn allow_reconciled_address(
        &self,
        worker: &str,
        deployment: DeploymentId,
        address: &str,
    ) -> Result<(), DeployError> {
        if self.workers_dev_url(worker).await? != address {
            return Err(conflict("the account subdomain changed before route setup"));
        }
        let observed = self
            .confirm_tracked_address(
                worker,
                &StagedWorker::ExistingDeployment(deployment.as_str().to_owned()),
                &deployment,
                None,
                None,
            )
            .await?;
        if observed != address {
            return Err(conflict("the recovered Worker address changed"));
        }
        self.verify_live_deployment(worker, &deployment).await
    }

    /// Check the active deployment and hash each stored module as a stream.
    ///
    /// # Errors
    /// Reports missing, changing or mismatched provider evidence.
    pub async fn reconcile_worker_content(
        &self,
        worker: &str,
        expected_deployment: Option<&str>,
        modules: &[WorkerContentDigest<'_>],
        limits: WranglerOutputLimits,
    ) -> Result<DeploymentId, DeployError> {
        self.verify_tracked_worker(worker).await?;
        let active = self.active_deployment(worker).await?;
        if expected_deployment.is_some_and(|expected| active.id != expected) {
            return Err(conflict("the expected Worker deployment is inactive"));
        }
        let id = DeploymentId::new(active.id);
        let response = worker_script_get_content_request(
            self.http.clone(),
            &WorkerScriptGetContentArgs {
                account_id: self.account_id.clone(),
                script_name: worker.to_owned(),
            },
            &self.base_url,
            Some(self.auth()),
        )
        .await
        .map_err(|error| self.operation_error("read the active Worker modules", worker, &error))?;
        let header = response
            .headers
            .get(&SimpleHeader::CONTENT_TYPE)
            .and_then(|values| match values.as_slice() {
                [value] => Some(value),
                _ => None,
            })
            .ok_or_else(|| conflict("the stored Worker has no module content type"))?;
        let boundary = multer::parse_boundary(header)
            .map_err(|_| conflict("the provider did not return a multipart module bundle"))?;
        let mut expected: BTreeMap<_, _> = modules
            .iter()
            .map(|module| {
                (
                    module.name.strip_prefix("./").unwrap_or(module.name),
                    module,
                )
            })
            .collect();
        if expected.len() != modules.len()
            || expected.is_empty()
            || expected.len() > limits.max_modules
        {
            return Err(conflict("the stored module declaration is invalid"));
        }
        let constraints = Constraints::new().size_limit(
            SizeLimit::new()
                .whole_stream(limits.max_artifact_bytes)
                .per_field(limits.max_part_bytes)
                .for_field("metadata", limits.max_metadata_bytes),
        );
        let mut multipart = Multipart::with_constraints(response.body, boundary, constraints);
        let invalid = |_| conflict("the provider returned an incomplete module bundle");
        let mut metadata = false;
        while let Some(mut field) = multipart.next_field().await.map_err(invalid)? {
            let name = field
                .name()
                .ok_or_else(|| conflict("a stored module has no name"))?;
            if name == "metadata" && !metadata {
                metadata = true;
                while field.chunk().await.map_err(invalid)?.is_some() {}
                continue;
            }
            let module = expected
                .remove(name.strip_prefix("./").unwrap_or(name))
                .ok_or_else(|| conflict("the provider returned an unexpected stored module"))?;
            if field
                .content_type()
                .is_none_or(|media| media.essence_str() != module.media)
            {
                return Err(conflict("a stored module has a different media type"));
            }
            let mut hash = Sha256::new();
            let mut count = 0_u64;
            while let Some(data) = field.chunk().await.map_err(invalid)? {
                count = count
                    .checked_add(data.len() as u64)
                    .filter(|count| *count <= module.length)
                    .ok_or_else(|| conflict("a stored module exceeds its expected length"))?;
                hash.update(data);
            }
            if count != module.length || !matches_digest(&hash.finalize(), module.sha256) {
                return Err(conflict("a stored module differs from the expected bytes"));
            }
        }
        if !expected.is_empty() {
            return Err(conflict("the provider omitted an expected module"));
        }
        self.verify_live_deployment(worker, &id).await?;
        Ok(id)
    }
}

fn matches_digest(actual: &[u8], expected: &str) -> bool {
    let digits = b"0123456789abcdef";
    expected.len() == actual.len() * 2
        && expected
            .as_bytes()
            .as_chunks::<2>()
            .0
            .iter()
            .zip(actual)
            .all(|(text, byte)| {
                *text
                    == [
                        digits[usize::from(byte >> 4)],
                        digits[usize::from(byte & 0xf)],
                    ]
            })
}
