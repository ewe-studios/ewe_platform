//! The image importer (feature 13): a Docker image, a root file system tar or
//! the Alpine archive becomes a sandbox image.
//!
//! The import has six steps (feature 13, section 6.2): identify the source,
//! check the cache, open the export stream, fill a blank image in a writable
//! sandbox, commit the filled image, and always remove the temporary container.
//!
//! Every body is streamed. The export goes to the guest in bounded chunks, so
//! the host never holds the whole image (invariant I1). The image key comes
//! from the source identity, the guest architecture and the image size, so a
//! second import of the same source finds the image before it exports anything
//! (invariant I3).

use std::io::{self, Read};
use std::path::{Path, PathBuf};
use std::pin::Pin;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::task::{Context as TaskContext, Poll};

use foundation_compact::rng::Rng as _;
use foundation_context::Ctx;
use foundation_deployment_docker::client::body::{ByteBody, ProgressStream};
use foundation_deployment_docker::generated::create::CreateImageInfo;
use foundation_deployment_docker::generated::json::{ContainerConfig, HostConfig, ImageConfig};
use foundation_errstacks::ErrorTrace;
use foundation_nativeapis::native::vfs::NativeFs;
use foundation_nativeapis::shared::vfs::{AsyncVfsFile as _, OpenMode};
use futures::channel::{mpsc::UnboundedSender, oneshot};
use futures::future::{BoxFuture, Either, Shared, select};
use futures::{FutureExt as _, Stream, StreamExt};
use serde::{Deserialize, Serialize};
use serde_json::json;
use sha2::{Digest as _, Sha256};

use crate::native::driver_files::files;
use crate::native::publication::{file_error, hash_output};
use crate::shared::control::SandboxProvider;
use crate::shared::error::{SandboxError, SandboxResult};
use crate::shared::host::SandboxHost;
use crate::shared::ids::DriverId;
use crate::shared::images::{IMAGE_SCHEMA, ImageManifest};
use crate::shared::spec::{GuestArch, ImageRef};
use crate::shared::unpack::UnpackOptions;

use crate::native::artifacts::ArtifactStore;
use crate::native::docker::api::{DockerApi, LABEL_IMPORT, create_body, is_not_found, map_error};
use crate::native::images::ImageStore;
use crate::native::images::registry::{
    LayerKind, OciDescriptor, OciReference, RegistryClient, RegistryOptions, digest_hex, layer_kind,
};
use foundation_diskimage::{
    BuildRequest, Cancellation as DiskCancellation, Capacity, Compression, Layer, Limits,
};

/// The prefix of the text that a source identity is hashed with.
const KEY_PREFIX: &str = "ewe-image-v1";

/// The name of the export entry that a sandbox root does not need.
///
/// `docker export` writes `/.dockerenv`; the slave drops the entry, so no
/// command runs in the guest for it (feature 13, section 6.4).
const SKIP_EXPORT: &str = ".dockerenv";

/// The byte step at which one `Filling` progress value is sent.
const PROGRESS_STEP: u64 = 1024 * 1024;

/// Where an image comes from.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ImageSource {
    /// An image name or identifier in the local Docker daemon.
    ///
    /// The importer pulls it when the daemon does not have it and
    /// [`ImportOptions::pull`] is true.
    Docker(String),
    /// An uncompressed or gzip tar file of a root file system.
    Tar(PathBuf),
    /// A version of feature 03's Alpine manifest, for example `"3.22"`.
    Alpine(String),
    /// A reference to a container image in a registry (feature 15).
    Oci(String),
}

impl ImageSource {
    /// Parses a command-line source: `docker:NAME`, `tar:PATH`,
    /// `alpine:VERSION` or `oci:REFERENCE`.
    ///
    /// # Errors
    /// The reason, as text, when the value has no known prefix or its registry
    /// reference is not valid.
    pub fn parse(value: &str) -> Result<Self, String> {
        if let Some(name) = value.strip_prefix("docker:") {
            if name.is_empty() {
                return Err("the Docker image name is empty".to_string());
            }
            return Ok(Self::Docker(name.to_string()));
        }
        if let Some(path) = value.strip_prefix("tar:") {
            if path.is_empty() {
                return Err("the tar path is empty".to_string());
            }
            return Ok(Self::Tar(PathBuf::from(path)));
        }
        if let Some(version) = value.strip_prefix("alpine:") {
            if version.is_empty() {
                return Err("the Alpine version is empty".to_string());
            }
            return Ok(Self::Alpine(version.to_string()));
        }
        if let Some(reference) = value.strip_prefix("oci:") {
            if reference.is_empty() {
                return Err("the registry reference is empty".to_string());
            }
            OciReference::parse(reference).map_err(|error| error.to_string())?;
            return Ok(Self::Oci(reference.to_string()));
        }
        Err(format!(
            "the image source must be docker:NAME, tar:PATH, alpine:VERSION or oci:REFERENCE: {value}"
        ))
    }
}

/// The options of one import.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ImportOptions {
    /// The tag that the image gets, when the caller wants one.
    pub tag: Option<String>,
    /// The exact disk capacity in mebibytes. Use zero for automatic capacity.
    pub size_mib: u32,
    /// A start command that replaces the source's command.
    ///
    /// A tar source has no command, so a start command needs this field.
    pub cmd: Option<Vec<String>>,
    /// Environment entries that the source's entries are added to.
    pub env: Vec<(String, String)>,
    /// Whether to pull a Docker image that the daemon does not have.
    pub pull: bool,
}

impl Default for ImportOptions {
    fn default() -> Self {
        Self {
            tag: None,
            size_mib: 0,
            cmd: None,
            env: Vec::new(),
            pull: true,
        }
    }
}

/// One step of an import.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ImportProgress {
    /// The importer reads the source identity.
    Identifying,
    /// The importer pulls an image, or one layer of it. `done` is the number of
    /// bytes that arrived of this body; `total` is its full size when the
    /// source names it.
    Pulling {
        /// The bytes that arrived.
        done: u64,
        /// The full body size, when the source gives it.
        total: Option<u64>,
    },
    /// The store already has the image.
    CacheHit,
    /// The importer reads or stages archive bytes; `bytes` is the count so far.
    Filling {
        /// The export bytes sent so far.
        bytes: u64,
    },
    /// All required input is available. The importer can build the disk.
    InputComplete,
    /// The importer writes the manifest and commits the image.
    Committing,
}

/// One item of an import stream.
#[derive(Debug)]
pub enum ImportEvent {
    /// One step of the import.
    Progress(ImportProgress),
    /// The import ended.
    Done(Box<SandboxResult<ImportReport>>),
}

/// The result of one import.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ImportReport {
    /// The image, by tag when the caller gave one and by key otherwise.
    pub image: ImageRef,
    /// The manifest that the store now holds.
    pub manifest: ImageManifest,
    /// The container configuration fields that a sandbox cannot use.
    pub dropped_config: Vec<String>,
    /// Whether the store already had the image.
    pub cached: bool,
}

/// The progress stream of one import.
///
/// It ends after one [`ImportEvent::Done`]. The import itself runs on the
/// valtron pool. Dropping the stream rejects incomplete input and starts cleanup.
/// An import with complete input continues without an observer.
pub struct ImportStream {
    /// The events that the import sends.
    events: futures::channel::mpsc::UnboundedReceiver<ImportEvent>,
    cancel: Option<oneshot::Sender<()>>,
    /// Closing this sender signals that the caller stopped observing.
    _observer: oneshot::Sender<()>,
}

impl std::fmt::Debug for ImportStream {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("ImportStream")
            .finish_non_exhaustive()
    }
}

impl ImportStream {
    /// Request cancellation and retain the stream to wait for cleanup.
    pub fn cancel(&mut self) {
        if let Some(cancel) = self.cancel.take() {
            let _ = cancel.send(());
        }
    }

    /// The next event, `None` after the stream ends.
    pub async fn next(&mut self) -> Option<ImportEvent> {
        StreamExt::next(self).await
    }
}

impl Stream for ImportStream {
    type Item = ImportEvent;

    fn poll_next(self: Pin<&mut Self>, context: &mut TaskContext<'_>) -> Poll<Option<Self::Item>> {
        self.get_mut().events.poll_next_unpin(context)
    }
}

/// The import of feature 13.
///
/// It reads image layers, builds a disk on the host and commits it to the store.
#[derive(Clone)]
pub struct ImageImporter {
    ctx: Ctx,
    host: SandboxHost,
    store: ImageStore,
    docker: Option<Arc<dyn DockerApi>>,
    registry: RegistryOptions,
}

impl std::fmt::Debug for ImageImporter {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("ImageImporter")
            .field("store", &self.store)
            .field("docker", &self.docker.is_some())
            .finish_non_exhaustive()
    }
}

impl ImageImporter {
    /// The importer over `store`.
    ///
    /// `docker` is the Engine connection of the Docker source. A host without
    /// Docker gives `None`; the Docker source then fails with
    /// [`SandboxError::DriverUnavailable`].
    #[must_use]
    pub fn new(
        ctx: Ctx,
        host: SandboxHost,
        store: ImageStore,
        _control: Arc<dyn SandboxProvider>,
        docker: Option<Arc<dyn DockerApi>>,
    ) -> Self {
        Self {
            ctx,
            host,
            store,
            docker,
            registry: RegistryOptions::default(),
        }
    }

    /// The importer with the registry credentials and limits of feature 15.
    #[must_use]
    pub fn with_registry(mut self, options: RegistryOptions) -> Self {
        self.registry = options;
        self
    }

    /// The image store behind this importer.
    #[must_use]
    pub fn store(&self) -> &ImageStore {
        &self.store
    }

    /// Imports one source and returns its report.
    ///
    /// After the importer receives all required input, dropping this future
    /// ends the wait and lets the importer finish.
    ///
    /// # Errors
    /// The typed error of the failed step (feature 13, section 6.2).
    pub async fn import(
        &self,
        source: ImageSource,
        options: ImportOptions,
    ) -> SandboxResult<ImportReport> {
        let mut stream = self.import_with_progress(source, options);
        while let Some(event) = stream.next().await {
            if let ImportEvent::Done(result) = event {
                return *result;
            }
        }
        Err(SandboxError::StreamLost.into())
    }

    /// Imports one source and reports its progress.
    ///
    /// The import runs on the valtron pool. Dropping the stream rejects
    /// incomplete input. After input is complete, the import continues.
    #[must_use]
    pub fn import_with_progress(
        &self,
        source: ImageSource,
        options: ImportOptions,
    ) -> ImportStream {
        let (sender, events) = futures::channel::mpsc::unbounded();
        // A clone survives a failed schedule, so the caller still gets a typed
        // error instead of a stream that ends with no result.
        let on_failure = sender.clone();
        let (cancel, cancelled) = oneshot::channel();
        let (observer, disconnected) = oneshot::channel();
        let disconnected = disconnected.map(|_| ()).boxed().shared();
        let cancelled = async move {
            if cancelled.await.is_err() {
                std::future::pending::<()>().await;
            }
        }
        .boxed()
        .shared();
        let importer = self.clone();
        let future = async move {
            let sink = ProgressSink {
                events: sender.clone(),
                cancelled,
                disconnected,
            };
            let result = importer.import_inner(source, options, sink).await;
            let _ = sender.unbounded_send(ImportEvent::Done(Box::new(result)));
        };
        if let Err(error) =
            foundation_core::valtron::send(foundation_core::valtron::from_future(future))
        {
            let error: ErrorTrace<SandboxError> = SandboxError::Io {
                op: "import".to_string(),
                message: format!("the valtron pool is not available: {error}"),
            }
            .into();
            let _ = on_failure.unbounded_send(ImportEvent::Done(Box::new(Err(error))));
        }
        ImportStream {
            events,
            cancel: Some(cancel),
            _observer: observer,
        }
    }

    /// The import story of section 6.2.
    async fn import_inner(
        &self,
        source: ImageSource,
        options: ImportOptions,
        progress: ProgressSink,
    ) -> SandboxResult<ImportReport> {
        let native_files = files(&self.ctx)?;
        progress.progress(ImportProgress::Identifying);
        let identified = if matches!(source, ImageSource::Tar(_)) {
            self.identify(source, &options, &progress).await?
        } else {
            progress
                .wait_for_observer(self.identify(source, &options, &progress))
                .await??
        };

        let image_limits = &self.host.config.image_limits;
        let key = if options.size_mib == 0 {
            key_with_capacity(
                &identified.identity,
                identified.arch,
                &format!(
                    "auto:{}:{}",
                    image_limits.default_size_mib, image_limits.auto_reserve_bytes
                ),
            )
        } else {
            image_key(&identified.identity, identified.arch, options.size_mib)
        };

        let tag_record = options
            .tag
            .as_deref()
            .map(|tag| {
                self.store
                    .import_tag_bytes(&key, tag, options.cmd.as_deref())
                    .map(|record| (tag, record))
            })
            .transpose()?;
        // A cache hit never opens an export stream.
        let mut report = if let Some(manifest) = self.store.manifest_of(&key).await {
            progress.check_cancelled()?;
            progress.progress(ImportProgress::CacheHit);
            ImportReport {
                image: ImageRef::Key(key.clone()),
                manifest,
                dropped_config: identified.dropped,
                cached: true,
            }
        } else {
            // The temporary container comes first so every later failure removes it.
            let mut fill = Fill::new();
            let outcome = self
                .run_fill(&identified, &options, &key, &mut fill, &progress)
                .await;
            fill.remove_container().await;
            if outcome.is_err() {
                fill.discard(&native_files).await;
            } else if let SourcePlan::Oci(plan) = &identified.plan {
                self.prune_registry_cache(plan).await;
            }
            outcome?
        };

        match (tag_record, options.cmd) {
            (Some((tag, record)), command) => {
                let command = self
                    .store
                    .publish_import_tag(&key, tag, record, command)
                    .await?;
                report.image = ImageRef::Tag(tag.to_owned());
                if let Some(command) = command {
                    report.manifest.cmd = Some(command);
                }
            }
            (None, Some(command)) if report.manifest.cmd.as_ref() != Some(&command) => {
                return Err(SandboxError::InvalidSpec {
                    field: "tag".into(),
                    reason: "a different command on a cached image requires an explicit tag".into(),
                }
                .into());
            }
            _ => {}
        }
        Ok(report)
    }

    /// Steps 3 to 5: open the source, fill the work image, commit it.
    async fn run_fill(
        &self,
        identified: &Identified,
        options: &ImportOptions,
        key: &str,
        fill: &mut Fill,
        progress: &ProgressSink,
    ) -> SandboxResult<ImportReport> {
        if let SourcePlan::Oci(plan) = &identified.plan {
            return self
                .fill_oci(identified, plan, key, fill, progress, options)
                .await;
        }
        let layers = self.open_layers(identified, fill, progress).await?;
        self.build_and_commit(layers, identified, options, key, fill, progress)
            .await
    }

    /// Steps 3 to 5 for a registry image: fetch each layer, then unpack it in
    /// manifest order (feature 15, section 6.4).
    #[allow(
        clippy::too_many_arguments,
        reason = "one call carries the import state, the plan and the progress"
    )]
    async fn fill_oci(
        &self,
        identified: &Identified,
        plan: &OciPlan,
        key: &str,
        fill: &mut Fill,
        progress: &ProgressSink,
        options: &ImportOptions,
    ) -> SandboxResult<ImportReport> {
        let mut layers = Vec::with_capacity(plan.layers.len());
        let max_archive = self.host.config.image_limits.max_archive_bytes;
        for (descriptor, kind) in &plan.layers {
            let mut reported = 0_u64;
            let mut on_progress = |done: u64| {
                // Report each mebibyte to keep the event queue small.
                if done.saturating_sub(reported) >= PROGRESS_STEP {
                    reported = done;
                    progress.progress(ImportProgress::Pulling {
                        done,
                        total: Some(descriptor.size),
                    });
                }
            };
            let path = progress
                .wait_for_observer(plan.client.fetch_blob(
                    &plan.reference,
                    descriptor,
                    &mut on_progress,
                ))
                .await??;
            progress.progress(ImportProgress::Pulling {
                done: descriptor.size,
                total: Some(descriptor.size),
            });
            let reader = files(&self.ctx)?
                .open_path_async(path, OpenMode::Read)
                .await
                .map_err(|error| SandboxError::Io {
                    op: "read a cached image layer".into(),
                    message: error.to_string(),
                })?
                .into_reader();
            let compression = match kind {
                LayerKind::Plain => Compression::Tar,
                LayerKind::Gzip => Compression::Gzip,
            };
            layers.push(Layer::new(
                ArchiveReader::new(reader, max_archive),
                compression,
            ));
        }
        self.build_and_commit(layers, identified, options, key, fill, progress)
            .await
    }

    async fn open_layers(
        &self,
        identified: &Identified,
        fill: &mut Fill,
        progress: &ProgressSink,
    ) -> SandboxResult<Vec<Layer>> {
        match &identified.plan {
            SourcePlan::File { path } => {
                let (reader, compression) = self.file_layer(path).await?;
                Ok(vec![Layer::new(reader, compression)])
            }
            SourcePlan::Docker {
                name,
                needs_export_command,
            } => {
                let api = self.docker()?;
                let container = ContainerConfig {
                    image: Some(name.clone()),
                    // Docker requires a command even when the export container stays stopped.
                    cmd: needs_export_command.then(|| vec!["/bin/false".to_string()]),
                    labels: Some(json!({ LABEL_IMPORT: "1" })),
                    ..ContainerConfig::default()
                };
                let host = HostConfig {
                    auto_remove: Some(false),
                    network_mode: Some("none".to_string()),
                    ..HostConfig::default()
                };
                let body = create_body(container, host);
                let container_name = format!("ewe-import-{}", self.random_name()?);
                progress.check_observer()?;
                // Wait for the identifier so cleanup can remove the container.
                let created = api
                    .create_container(&body, Some(&container_name))
                    .await
                    .map_err(map_error)?;
                fill.container = Some((Arc::clone(api), created.id.clone()));
                let export = progress
                    .wait_for_observer(api.container_export(&created.id))
                    .await?
                    .map_err(map_error)?;
                let (path, stage) = self.store.create_builder_output().await?;
                fill.stages.push(stage);
                let spool = path.with_file_name("layer.tar");
                spool_docker_export(
                    files(&self.ctx)?,
                    export,
                    &spool,
                    self.host.config.image_limits.max_archive_bytes,
                    progress.clone(),
                )
                .await?;
                let reader = files(&self.ctx)?
                    .open_path_async(spool.clone(), OpenMode::Read)
                    .await
                    .map_err(|error| file_error("read the staged Docker export", &spool, error))?
                    .into_reader();
                Ok(vec![Layer::new(reader, Compression::Tar)])
            }
            SourcePlan::Oci(_) => Err(SandboxError::InvalidSpec {
                field: "source".into(),
                reason: "registry layers are opened by the OCI importer".into(),
            }
            .into()),
        }
    }

    #[allow(
        clippy::too_many_arguments,
        reason = "the importer keeps source identity, cache, build, and publication inputs explicit"
    )]
    async fn build_and_commit(
        &self,
        layers: Vec<Layer>,
        identified: &Identified,
        options: &ImportOptions,
        key: &str,
        fill: &mut Fill,
        progress: &ProgressSink,
    ) -> SandboxResult<ImportReport> {
        progress.progress(ImportProgress::InputComplete);
        let (output, stage) = self.store.create_builder_output().await?;
        fill.stages.push(stage);
        fill.work = Some(output.clone());
        let image_limits = &self.host.config.image_limits;
        let (capacity, capacity_bytes) = if options.size_mib == 0 {
            (
                Capacity::Automatic {
                    reserve_bytes: image_limits.auto_reserve_bytes,
                },
                u64::from(image_limits.default_size_mib) * 1024 * 1024,
            )
        } else {
            let bytes = u64::from(options.size_mib) * 1024 * 1024;
            (Capacity::Exact { bytes }, bytes)
        };
        let limits = Limits::default()
            .with_capacity_bytes(capacity_bytes)
            .with_expanded_bytes(image_limits.max_archive_bytes);
        let cancellation = DiskCancellation::default();
        let verify_cancelled = Arc::new(AtomicBool::new(false));
        let verifier_cancelled = Arc::clone(&verify_cancelled);
        let verify_entries = limits.entries;
        let verify_path_bytes = limits.path_bytes;
        let verify_buffer_bytes = limits.buffer_bytes;
        let build_future = foundation_diskimage::build(
            BuildRequest {
                layers,
                output: output.clone(),
                capacity,
                limits: limits.clone(),
                cancellation: cancellation.clone(),
            },
            move |path| {
                verify_ext4(
                    path,
                    &verifier_cancelled,
                    verify_entries,
                    verify_path_bytes,
                    verify_buffer_bytes,
                )
            },
        );
        let result = progress
            .until_builder_cancelled(build_future, cancellation, verify_cancelled)
            .await?;
        result.map_err(|error| {
            map_diskimage_error(
                error,
                options.size_mib,
                capacity_bytes,
                image_limits.max_archive_bytes,
            )
        })?;
        progress.progress(ImportProgress::Committing);
        let image = self
            .store
            .commit_keyed(output, identified.manifest.clone(), None, key.into())
            .await?;
        fill.work = None;
        let manifest = self
            .store
            .manifest_of(key)
            .await
            .ok_or_else(|| SandboxError::NotFound {
                what: format!("image key {key}"),
            })?;
        Ok(ImportReport {
            image,
            manifest,
            dropped_config: identified.dropped.clone(),
            cached: false,
        })
    }

    async fn file_layer(
        &self,
        path: &Path,
    ) -> SandboxResult<(Box<dyn std::io::Read + Send>, Compression)> {
        let file = files(&self.ctx)?
            .open_path_async(path.to_owned(), OpenMode::Read)
            .await
            .map_err(|error| file_error("read the image source", path, error))?;
        let mut first = Vec::with_capacity(2);
        while first.len() < 2 {
            let chunk = file
                .read_at_async(2 - first.len(), first.len() as u64)
                .await
                .map_err(|error| file_error("read the image source header", path, error))?;
            if chunk.is_empty() {
                break;
            }
            first.extend(chunk);
        }
        let reader = file.into_reader();
        if first == [0x1f, 0x8b] {
            Ok((
                Box::new(ArchiveReader::new(
                    reader,
                    self.host.config.image_limits.max_archive_bytes,
                )),
                Compression::Gzip,
            ))
        } else {
            Ok((
                Box::new(ArchiveReader::new(
                    reader,
                    self.host.config.image_limits.max_archive_bytes,
                )),
                Compression::Tar,
            ))
        }
    }

    /// Removes the oldest blobs when the blob cache passes its size limit.
    ///
    /// It never removes a blob of the image that this import just named.
    async fn prune_registry_cache(&self, plan: &OciPlan) {
        let limits = &self.host.config.image_limits;
        if let Err(error) = plan
            .client
            .prune_blob_cache(
                limits.blob_cache_max_bytes,
                limits.blob_cache_min_age,
                &plan.keep_hexes(),
            )
            .await
        {
            tracing::warn!(%error, "the registry blob cache cannot be pruned");
        }
    }

    /// The source identity, architecture and manifest of one import.
    async fn identify(
        &self,
        source: ImageSource,
        options: &ImportOptions,
        progress: &ProgressSink,
    ) -> SandboxResult<Identified> {
        match source {
            ImageSource::Docker(name) => {
                let api = self.docker()?;
                let inspect = match api.image_inspect(&name).await {
                    Ok(inspect) => inspect,
                    Err(error) if is_not_found(&error) && options.pull => {
                        self.pull(api, &name, progress).await?;
                        api.image_inspect(&name).await.map_err(map_error)?
                    }
                    Err(error) => return Err(map_error(error).into()),
                };
                let arch = image_arch(&name, inspect.architecture.as_deref())?;
                let image_id = inspect.id.clone().unwrap_or_default();
                let identity = format!("docker:{name}@{image_id}");
                let config = inspect.config.clone().unwrap_or_default();
                let needs_export_command = config.entrypoint.as_ref().is_none_or(Vec::is_empty)
                    && config.cmd.as_ref().is_none_or(Vec::is_empty);
                let (manifest, dropped) = config_to_manifest(&config, options, arch, &identity);
                Ok(Identified {
                    identity,
                    arch,
                    plan: SourcePlan::Docker {
                        name,
                        needs_export_command,
                    },
                    manifest,
                    dropped,
                })
            }
            ImageSource::Tar(path) => {
                let hash = hash_output(files(&self.ctx)?.as_ref(), &path).await?.0;
                let identity = format!("tar:sha256:{hash}");
                let arch = GuestArch::host();
                let manifest = options_manifest(options, arch, &identity);
                Ok(Identified {
                    identity,
                    arch,
                    plan: SourcePlan::File { path },
                    manifest,
                    dropped: Vec::new(),
                })
            }
            ImageSource::Alpine(version) => {
                check_alpine_version(&version)?;
                let arch = GuestArch::host();
                let artifacts = ArtifactStore::new(self.ctx.clone(), self.store.cache_dir().into());
                let path = artifacts.alpine_rootfs_archive(arch).await?;
                let hash = hash_output(files(&self.ctx)?.as_ref(), &path).await?.0;
                let identity = format!("alpine:{hash}");
                let manifest = options_manifest(options, arch, &identity);
                Ok(Identified {
                    identity,
                    arch,
                    plan: SourcePlan::File { path },
                    manifest,
                    dropped: Vec::new(),
                })
            }
            ImageSource::Oci(text) => self.identify_oci(&text, options).await,
        }
    }

    /// Realize the verified Python layers in a private release build directory.
    #[cfg(target_os = "linux")]
    pub(super) async fn stage_release_python(
        &self,
        root: &Path,
        stage: &foundation_nativeapis::native::vfs::native_fs::NativeStagingDirectory,
        size_mib: u32,
    ) -> SandboxResult<ImageManifest> {
        use crate::shared::release_catalog::{
            RELEASE_PYTHON_OCI, ReleaseGuest, release_python_platform_digest,
        };

        let options = ImportOptions {
            size_mib,
            ..ImportOptions::default()
        };
        let identified = self.identify_oci(RELEASE_PYTHON_OCI, &options).await?;
        let expected_version = ReleaseGuest::Python.name().strip_prefix("ewe/python:");
        if !identified
            .identity
            .ends_with(release_python_platform_digest(identified.arch))
            || !identified.manifest.env.iter().any(|(key, version)| {
                key == "PYTHON_VERSION" && expected_version == Some(version.as_str())
            })
        {
            return Err(SandboxError::InvalidSpec {
                field: "release Python manifest".to_owned(),
                reason: "the platform digest or interpreter version does not match the release pin"
                    .to_owned(),
            }
            .into());
        }
        let SourcePlan::Oci(plan) = identified.plan else {
            return Err(SandboxError::InvalidSpec {
                field: "release Python manifest".to_owned(),
                reason: "the release base needs a registry manifest".to_owned(),
            }
            .into());
        };
        let artifact_limits = &self.host.config.artifact_limits;
        let limits = crate::native::unpack::UnpackLimits {
            max_entries: artifact_limits.max_entries,
            max_bytes: artifact_limits
                .max_unpacked_bytes
                .min(u64::from(size_mib) * 1024 * 1024),
            ..crate::native::unpack::UnpackLimits::default()
        };
        for (descriptor, kind) in &plan.layers {
            let path = plan
                .client
                .fetch_blob(&plan.reference, descriptor, &mut |_| {})
                .await?;
            let reader = files(&self.ctx)?
                .open_path_async(path.clone(), OpenMode::Read)
                .await
                .map_err(|error| file_error("read a cached release image layer", &path, error))?
                .into_reader();
            let reader =
                ArchiveReader::new(reader, self.host.config.image_limits.max_archive_bytes);
            let reader: Box<dyn std::io::Read + Send> = match kind {
                LayerKind::Plain => Box::new(reader),
                LayerKind::Gzip => Box::new(flate2::read::GzDecoder::new(reader)),
            };
            unpack_release_layer(reader, root.to_owned(), stage.clone(), limits).await?;
        }
        Ok(identified.manifest)
    }

    /// The source identity, architecture and manifest of one registry image
    /// (feature 15, section 6.4).
    async fn identify_oci(&self, text: &str, options: &ImportOptions) -> SandboxResult<Identified> {
        let reference = OciReference::parse(text)?;
        let client = RegistryClient::new(
            self.ctx.clone(),
            files(&self.ctx)?,
            self.store.cache_dir().into(),
            self.registry.clone(),
        );
        let resolved = client.resolve_manifest(&reference).await?;
        let Some(config_descriptor) = resolved.manifest.config.clone() else {
            return Err(SandboxError::InvalidSpec {
                field: "manifest".to_string(),
                reason: format!("the manifest of {reference} has no configuration"),
            }
            .into());
        };
        let config = client.fetch_config(&reference, &config_descriptor).await?;
        client.check_arch(&config, &reference)?;
        let arch = GuestArch::host();
        let identity = format!(
            "oci:{}/{}@{}",
            reference.registry, reference.repository, resolved.digest
        );
        let inner = config.config.clone().unwrap_or_default();
        let (manifest, dropped) = config_to_manifest(&inner, options, arch, &identity);
        let mut layers = Vec::with_capacity(resolved.manifest.layers.len());
        for layer in &resolved.manifest.layers {
            let kind = layer_kind(&layer.media_type)?;
            layers.push((layer.clone(), kind));
        }
        Ok(Identified {
            identity,
            arch,
            plan: SourcePlan::Oci(Box::new(OciPlan {
                client,
                reference,
                config_digest: config_descriptor.digest,
                layers,
            })),
            manifest,
            dropped,
        })
    }

    /// Pulls one Docker image to its last progress line.
    async fn pull(
        &self,
        api: &Arc<dyn DockerApi>,
        name: &str,
        progress: &ProgressSink,
    ) -> SandboxResult<()> {
        progress.progress(ImportProgress::Pulling {
            done: 0,
            total: None,
        });
        let stream = api.image_pull(name).await.map_err(map_error)?;
        let timeout = self.host.config.image_limits.pull_timeout;
        read_pull(stream, &self.ctx, timeout).await
    }

    /// The Docker Engine connection, or the typed error of a host without one.
    fn docker(&self) -> SandboxResult<&Arc<dyn DockerApi>> {
        self.docker.as_ref().ok_or_else(|| {
            SandboxError::DriverUnavailable {
                driver: DriverId::Docker,
                reason: "no Docker Engine client is configured".to_string(),
            }
            .into()
        })
    }

    /// A fresh random name for one temporary container.
    fn random_name(&self) -> SandboxResult<String> {
        let rng = self.ctx.rng();
        let mut rng = rng.lock().map_err(|_| SandboxError::Io {
            op: "name the import container".to_string(),
            message: "the random number generator lock is poisoned".to_string(),
        })?;
        Ok(format!("{:016x}", rng.next_u64()))
    }
}

/// Keep the private root alive while the archive decoder runs.
#[cfg(target_os = "linux")]
async fn unpack_release_layer(
    reader: Box<dyn std::io::Read + Send>,
    root: PathBuf,
    stage: foundation_nativeapis::native::vfs::native_fs::NativeStagingDirectory,
    limits: crate::native::unpack::UnpackLimits,
) -> SandboxResult<()> {
    let io = |message: String| SandboxError::Io {
        op: "unpack a pinned release layer".to_owned(),
        message,
    };
    let (done, result) = futures::channel::oneshot::channel();
    foundation_core::valtron::run_background_job(move || {
        let _stage = stage;
        let outcome = crate::native::unpack::unpack(reader, &root, &oci_unpack_options(), &limits);
        let _ = done.send(outcome);
    })
    .map_err(|error| io(error.to_string()))?;
    result
        .await
        .map_err(|error| io(error.to_string()))?
        .map_err(|error| io(error.to_string()))?;
    Ok(())
}

/// One identified source: its identity, architecture, plan and manifest.
struct Identified {
    /// The text that names the exact content.
    identity: String,
    /// The architecture of the programs in the image.
    arch: GuestArch,
    /// How the export stream is opened.
    plan: SourcePlan,
    /// The manifest, before the commit fills the size and the hash.
    manifest: ImageManifest,
    /// The container configuration fields that a sandbox cannot use.
    dropped: Vec<String>,
}

/// How one source gives its file tree.
enum SourcePlan {
    /// A container of the local Docker daemon.
    Docker {
        name: String,
        needs_export_command: bool,
    },
    /// A tar file on the host.
    File { path: PathBuf },
    /// A container image in a registry (feature 15).
    Oci(Box<OciPlan>),
}

/// The registry image that one import reads.
struct OciPlan {
    /// The client, with the token that the manifest read got.
    client: RegistryClient,
    /// The reference that the import read.
    reference: OciReference,
    /// The digest of the configuration blob.
    config_digest: String,
    /// The layers with their readers, in manifest order.
    layers: Vec<(OciDescriptor, LayerKind)>,
}

impl OciPlan {
    /// The hex names of the blobs that this import named.
    ///
    /// The blob cache never removes one of them (feature 15, section 6.4).
    fn keep_hexes(&self) -> Vec<String> {
        let mut keep = Vec::with_capacity(self.layers.len() + 1);
        if let Ok(hex) = digest_hex(&self.config_digest) {
            keep.push(hex.to_string());
        }
        for (descriptor, _) in &self.layers {
            if let Ok(hex) = digest_hex(&descriptor.digest) {
                keep.push(hex.to_string());
            }
        }
        keep
    }
}

/// The state that a failed import must undo.
struct Fill {
    /// The temporary container, until it is removed.
    container: Option<(Arc<dyn DockerApi>, String)>,
    /// The work image, until it is committed or removed.
    work: Option<PathBuf>,
    /// Private directories for the builder output and Docker spool.
    stages: Vec<foundation_nativeapis::native::vfs::native_fs::NativeStagingDirectory>,
}

impl Fill {
    fn new() -> Self {
        Self {
            container: None,
            work: None,
            stages: Vec::new(),
        }
    }

    /// Removes the temporary container (step 6). A missing container is `Ok`.
    async fn remove_container(&mut self) {
        if let Some((api, id)) = self.container.take() {
            let _ = api.remove_container(&id, true).await;
        }
    }

    /// Stops the fill sandbox and removes the work image.
    async fn discard(&mut self, files: &NativeFs) {
        if let Some(work) = self.work.take() {
            if let Err(error) = files.remove_file_entry_async(work.clone()).await {
                tracing::debug!(%error, path = %work.display(), "cannot remove the import work image");
            }
        }
    }
}

/// The import reports progress and accepts an explicit cancellation request.
#[derive(Clone)]
struct ProgressSink {
    events: UnboundedSender<ImportEvent>,
    cancelled: Shared<BoxFuture<'static, ()>>,
    disconnected: Shared<BoxFuture<'static, ()>>,
}

impl ProgressSink {
    fn progress(&self, progress: ImportProgress) {
        let _ = self.events.unbounded_send(ImportEvent::Progress(progress));
    }

    fn check_cancelled(&self) -> SandboxResult<()> {
        if self.cancelled.clone().now_or_never().is_some() {
            return Err(import_cancelled());
        }
        Ok(())
    }

    async fn until_builder_cancelled<T>(
        &self,
        operation: impl std::future::Future<Output = Result<T, foundation_diskimage::BuildError>>,
        cancellation: DiskCancellation,
        verify_cancelled: Arc<AtomicBool>,
    ) -> SandboxResult<Result<T, foundation_diskimage::BuildError>> {
        let operation = Box::pin(operation);
        match select(self.cancelled.clone(), operation).await {
            Either::Left(((), operation)) => {
                cancellation.cancel();
                verify_cancelled.store(true, Ordering::Release);
                match operation.await {
                    Err(foundation_diskimage::BuildError::Cancelled) | Ok(_) => {
                        Err(import_cancelled())
                    }
                    Err(error) => Ok(Err(error)),
                }
            }
            Either::Right((result, _)) => Ok(result),
        }
    }

    fn check_observer(&self) -> SandboxResult<()> {
        if self.disconnected.clone().now_or_never().is_some() {
            return Err(import_disconnected());
        }
        Ok(())
    }

    async fn wait_for_observer<T>(
        &self,
        operation: impl std::future::Future<Output = T>,
    ) -> SandboxResult<T> {
        match select(self.disconnected.clone(), Box::pin(operation)).await {
            Either::Left(_) => Err(import_disconnected()),
            Either::Right((result, _)) => Ok(result),
        }
    }

    async fn wait_for_source<T>(
        &self,
        operation: impl std::future::Future<Output = T>,
    ) -> SandboxResult<T> {
        self.wait_for_observer(async {
            match select(self.cancelled.clone(), Box::pin(operation)).await {
                Either::Left(_) => Err(import_cancelled()),
                Either::Right((result, _)) => Ok(result),
            }
        })
        .await?
    }
}

fn import_disconnected() -> ErrorTrace<SandboxError> {
    SandboxError::Io {
        op: "import image".into(),
        message: "the observer disconnected before the import received all input".into(),
    }
    .into()
}

fn import_cancelled() -> ErrorTrace<SandboxError> {
    SandboxError::Io {
        op: "import image".into(),
        message: "the import was cancelled".into(),
    }
    .into()
}

fn map_diskimage_error(
    error: foundation_diskimage::BuildError,
    size_mib: u32,
    capacity_bytes: u64,
    max_archive_bytes: u64,
) -> ErrorTrace<SandboxError> {
    match error {
        foundation_diskimage::BuildError::Path { path } => SandboxError::InvalidSpec {
            field: "image archive path".into(),
            reason: format!("the archive path is unsafe: {path:?}"),
        }
        .into(),
        foundation_diskimage::BuildError::Unsupported { detail } => SandboxError::InvalidSpec {
            field: "image archive".into(),
            reason: format!("the archive uses unsupported data: {detail}"),
        }
        .into(),
        foundation_diskimage::BuildError::Limit { resource, limit } => {
            SandboxError::ArtifactTooLarge {
                limit,
                message: format!("the image archive exceeds the {resource} limit of {limit}"),
            }
            .into()
        }
        foundation_diskimage::BuildError::Space => SandboxError::ArtifactTooLarge {
            limit: capacity_bytes,
            message: if size_mib == 0 {
                format!("the automatically sized image exceeds the configured limit of {capacity_bytes} bytes")
            } else {
                format!("the image needs more than size_mib = {size_mib}; pass a larger size")
            },
        }
        .into(),
        foundation_diskimage::BuildError::Cancelled => import_cancelled(),
        foundation_diskimage::BuildError::Verification { detail }
            if detail == "the image verification was cancelled" =>
        {
            import_cancelled()
        }
        foundation_diskimage::BuildError::Verification { detail } => SandboxError::InvalidSpec {
            field: "image verification".into(),
            reason: detail,
        }
        .into(),
        foundation_diskimage::BuildError::Io(error)
            if error.kind() == io::ErrorKind::InvalidData
                && error.to_string() == "the source archive exceeds its byte limit" =>
        {
            SandboxError::ArtifactTooLarge {
                limit: max_archive_bytes,
                message: format!("the source archive exceeds {max_archive_bytes} bytes"),
            }
            .into()
        }
        foundation_diskimage::BuildError::Io(error) => SandboxError::Io {
            op: "build the private image".into(),
            message: error.to_string(),
        }
        .into(),
    }
}

struct ArchiveReader<R> {
    inner: R,
    limit: u64,
    consumed: u64,
}

impl<R> ArchiveReader<R> {
    fn new(inner: R, limit: u64) -> Self {
        Self {
            inner,
            limit,
            consumed: 0,
        }
    }
}

impl<R: Read> Read for ArchiveReader<R> {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        if buffer.is_empty() {
            return Ok(0);
        }
        if self.consumed == self.limit {
            let mut probe = [0_u8; 1];
            return match self.inner.read(&mut probe)? {
                0 => Ok(0),
                _ => Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    "the source archive exceeds its byte limit",
                )),
            };
        }
        let remaining = usize::try_from(self.limit - self.consumed).unwrap_or(usize::MAX);
        let available = buffer.len().min(remaining);
        let read = self.inner.read(&mut buffer[..available])?;
        self.consumed = self.consumed.saturating_add(read as u64);
        Ok(read)
    }
}

fn verify_ext4(
    path: &Path,
    cancelled: &AtomicBool,
    max_entries: u32,
    max_path_bytes: usize,
    buffer_bytes: usize,
) -> Result<(), String> {
    let image = ext4_view::Ext4::load_from_path(path).map_err(ext4_verification_error)?;
    let mut directories =
        vec![ext4_view::PathBuf::try_from("/").map_err(|error| error.to_string())?];
    let mut checked = 0_u32;
    let mut buffer = vec![0_u8; buffer_bytes];
    while let Some(directory) = directories.pop() {
        check_verifier_cancelled(cancelled)?;
        let entries = image.read_dir(&directory).map_err(|error| {
            format!(
                "could not read directory {}: {}",
                String::from_utf8_lossy(AsRef::<[u8]>::as_ref(&directory)),
                ext4_verification_error(error)
            )
        })?;
        for entry in entries {
            check_verifier_cancelled(cancelled)?;
            let entry = entry.map_err(ext4_verification_error)?;
            let name = entry.file_name();
            if name.as_ref() == b"." || name.as_ref() == b".." {
                continue;
            }
            checked = checked.saturating_add(1);
            if checked > max_entries {
                return Err(format!("the image has more than {max_entries} entries"));
            }
            let kind = entry.file_type().map_err(ext4_verification_error)?;
            let entry_path = entry.path();
            let display_path = String::from_utf8_lossy(AsRef::<[u8]>::as_ref(&entry_path));
            if AsRef::<[u8]>::as_ref(&entry_path).len() > max_path_bytes {
                return Err(format!("an image path exceeds {max_path_bytes} bytes"));
            }
            if kind.is_dir() {
                directories.push(entry_path);
            } else if kind.is_symlink() {
                image.read_link(&entry_path).map_err(|error| {
                    format!(
                        "could not read symlink {display_path}: {}",
                        ext4_verification_error(error)
                    )
                })?;
            } else if kind.is_regular_file() {
                let mut file = image.open(&entry_path).map_err(|error| {
                    format!(
                        "could not open file {display_path}: {}",
                        ext4_verification_error(error)
                    )
                })?;
                loop {
                    check_verifier_cancelled(cancelled)?;
                    if file.read(&mut buffer).map_err(ext4_verification_error)? == 0 {
                        break;
                    }
                }
            }
        }
    }
    Ok(())
}

fn check_verifier_cancelled(cancelled: &AtomicBool) -> Result<(), String> {
    if cancelled.load(Ordering::Acquire) {
        Err("the image verification was cancelled".into())
    } else {
        Ok(())
    }
}

fn ext4_verification_error(error: impl std::fmt::Display) -> String {
    let detail = error.to_string();
    if detail.to_ascii_lowercase().contains("timestamp") {
        format!("the independent ext4 reader cannot verify this inode timestamp: {detail}")
    } else {
        format!("the independent ext4 reader rejected the disk: {detail}")
    }
}

async fn spool_docker_export(
    files: Arc<NativeFs>,
    mut body: ByteBody,
    path: &Path,
    max_bytes: u64,
    progress: ProgressSink,
) -> SandboxResult<()> {
    let file = files
        .replace_path_async(path.to_owned(), 0o600)
        .await
        .map_err(|error| file_error("create the bounded Docker export spool", path, error))?;
    let mut total = 0_u64;
    let mut reported = 0_u64;
    loop {
        let chunk = progress.wait_for_source(body.next()).await?;
        let Some(chunk) = chunk else {
            break;
        };
        progress.check_cancelled()?;
        let bytes = chunk.map_err(map_error)?;
        total = total.saturating_add(bytes.len() as u64);
        if total > max_bytes {
            return Err(SandboxError::ArtifactTooLarge {
                limit: max_bytes,
                message: format!("the Docker export is larger than {max_bytes} bytes"),
            }
            .into());
        }
        file.write_all_at_async(bytes.to_vec(), total - bytes.len() as u64)
            .await
            .map_err(|error| file_error("write the bounded Docker export spool", path, error))?;
        if total.saturating_sub(reported) >= PROGRESS_STEP {
            reported = total;
            progress.progress(ImportProgress::Filling { bytes: total });
        }
    }
    Ok(())
}

/// The image key of a source identity (feature 13, section 4.1):
/// `SHA-256("ewe-image-v1\n" + identity + "\n" + arch + "\n" + size_mib)`,
/// first 32 hexadecimal characters.
#[must_use]
pub fn image_key(identity: &str, arch: GuestArch, size_mib: u32) -> String {
    key_with_capacity(identity, arch, &size_mib.to_string())
}

fn key_with_capacity(identity: &str, arch: GuestArch, capacity: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(KEY_PREFIX.as_bytes());
    hasher.update(b"\n");
    hasher.update(identity.as_bytes());
    hasher.update(b"\n");
    hasher.update(arch.as_str().as_bytes());
    hasher.update(b"\n");
    hasher.update(capacity.as_bytes());
    hex_lower(&hasher.finalize())[..32].to_string()
}

/// Maps the container configuration to a manifest (feature 13, section 6.3).
///
/// It returns the manifest and the container fields that a sandbox cannot use.
/// A sandbox has no port publishing and no volume in this spec.
#[must_use]
pub fn config_to_manifest(
    config: &ImageConfig,
    options: &ImportOptions,
    arch: GuestArch,
    source: &str,
) -> (ImageManifest, Vec<String>) {
    let mut argv = Vec::new();
    if let Some(entrypoint) = &config.entrypoint {
        argv.extend(entrypoint.iter().cloned());
    }
    if let Some(cmd) = &config.cmd {
        argv.extend(cmd.iter().cloned());
    }
    let cmd = if let Some(replaced) = &options.cmd {
        Some(replaced.clone())
    } else if argv.is_empty() {
        None
    } else {
        Some(argv)
    };

    let mut env = Vec::new();
    if let Some(entries) = &config.env {
        for entry in entries {
            let (key, value) = entry.split_once('=').unwrap_or((entry.as_str(), ""));
            env.push((key.to_string(), value.to_string()));
        }
    }
    env.extend(options.env.iter().cloned());

    let workdir = config.working_dir.clone().filter(|value| !value.is_empty());
    let user = config.user.clone().filter(|value| !value.is_empty());

    let mut dropped = Vec::new();
    for (set, name) in [
        (json_is_set(config.exposed_ports.as_ref()), "ExposedPorts"),
        (json_is_set(config.volumes.as_ref()), "Volumes"),
        (config.healthcheck.is_some(), "Healthcheck"),
        (
            config
                .stop_signal
                .as_ref()
                .is_some_and(|value| !value.is_empty()),
            "StopSignal",
        ),
        (json_is_set(config.labels.as_ref()), "Labels"),
        (
            config
                .on_build
                .as_ref()
                .is_some_and(|list| !list.is_empty()),
            "OnBuild",
        ),
        (
            config.shell.as_ref().is_some_and(|list| !list.is_empty()),
            "Shell",
        ),
    ] {
        if set {
            dropped.push(name.to_string());
        }
    }

    let manifest = ImageManifest {
        schema: IMAGE_SCHEMA,
        key: String::new(),
        arch,
        created_unix_ms: 0,
        cmd,
        env,
        workdir,
        user,
        kernel: None,
        ports: Vec::new(),
        base_rootfs_sha256: None,
        rootfs_sha256: String::new(),
        rootfs_size: 0,
        source: source.to_string(),
        steps: Vec::new(),
    };
    (manifest, dropped)
}

/// The manifest of a source without a container configuration.
#[must_use]
pub fn options_manifest(options: &ImportOptions, arch: GuestArch, source: &str) -> ImageManifest {
    ImageManifest {
        schema: IMAGE_SCHEMA,
        key: String::new(),
        arch,
        created_unix_ms: 0,
        cmd: options.cmd.clone(),
        env: options.env.clone(),
        workdir: None,
        user: None,
        kernel: None,
        ports: Vec::new(),
        base_rootfs_sha256: None,
        rootfs_sha256: String::new(),
        rootfs_size: 0,
        source: source.to_string(),
        steps: Vec::new(),
    }
}

/// The unpack options of a container export (feature 13, section 6.4).
///
/// The export is a flat file tree, so it has no whiteouts. `/.dockerenv` is
/// the one entry that a sandbox root does not need; `/etc/hosts`,
/// `/etc/hostname`, `/etc/resolv.conf` and `/dev` stay, and the slave replaces
/// them when the sandbox has a network or uses `devtmpfs`.
#[must_use]
pub fn export_unpack_options() -> UnpackOptions {
    UnpackOptions {
        oci_whiteouts: false,
        skip: vec![SKIP_EXPORT.to_string()],
        keep_existing_dirs: false,
    }
}

/// The unpack options of one registry layer (feature 15, section 6.4).
///
/// A layer carries whiteouts, so a later layer removes or replaces the files of
/// an earlier one. No entry is skipped: the layer is the image.
#[must_use]
pub fn oci_unpack_options() -> UnpackOptions {
    UnpackOptions {
        oci_whiteouts: true,
        skip: Vec::new(),
        keep_existing_dirs: false,
    }
}

/// Maps one architecture word of the daemon to a guest architecture.
///
/// # Errors
/// [`SandboxError::ImageArchMismatch`] when the image is not for this guest,
/// including an architecture that this platform does not name.
pub fn image_arch(name: &str, architecture: Option<&str>) -> SandboxResult<GuestArch> {
    let host = GuestArch::host();
    let arch = match architecture {
        Some("amd64" | "x86_64") => Some(GuestArch::X86_64),
        Some("arm64" | "aarch64") => Some(GuestArch::Aarch64),
        _ => None,
    };
    match arch {
        Some(arch) if arch == host => Ok(arch),
        _ => Err(SandboxError::ImageArchMismatch {
            image: format!("{name} (arch {})", architecture.unwrap_or("unknown")),
            host: host.as_str().to_string(),
        }
        .into()),
    }
}

/// Refuses an Alpine version that feature 03's manifest does not pin.
fn check_alpine_version(version: &str) -> SandboxResult<()> {
    let pinned = crate::native::artifacts::manifest::ALPINE_VERSION;
    let short = pinned
        .rsplit_once('.')
        .map_or(pinned, |(major_minor, _patch)| major_minor);
    if version == pinned || version == short {
        Ok(())
    } else {
        Err(SandboxError::InvalidSpec {
            field: "version".to_string(),
            reason: format!("Alpine {version} is unavailable. Use {pinned} or {short}."),
        }
        .into())
    }
}

/// Whether one JSON configuration value is set and not empty.
fn json_is_set(value: Option<&serde_json::Value>) -> bool {
    match value {
        None | Some(serde_json::Value::Null) => false,
        Some(serde_json::Value::Object(map)) => !map.is_empty(),
        Some(serde_json::Value::Array(list)) => !list.is_empty(),
        Some(_) => true,
    }
}

/// Reads a pull to its last progress line, with the pull time limit.
async fn read_pull(
    mut stream: ProgressStream<CreateImageInfo>,
    ctx: &Ctx,
    timeout: std::time::Duration,
) -> SandboxResult<()> {
    let read = async {
        while let Some(item) = stream.next().await {
            item.map_err(map_error)?;
        }
        Ok(())
    };
    let timer = match ctx.require_env() {
        Ok(env) => env.timer(),
        Err(_) => None,
    };
    match timer {
        Some(timer) => {
            let deadline = ctx.clock().now() + timeout;
            match select(Box::pin(read), timer.sleep_until(ctx.clone(), deadline)).await {
                Either::Left((result, _)) => result,
                Either::Right(_) => Err(SandboxError::ApiTimeout {
                    timeout_ms: u64::try_from(timeout.as_millis()).unwrap_or(u64::MAX),
                }
                .into()),
            }
        }
        None => read.await,
    }
}

/// The lower-case hexadecimal text of `bytes`.
fn hex_lower(bytes: &[u8]) -> String {
    const DIGITS: &[u8; 16] = b"0123456789abcdef";
    let mut text = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        text.push(char::from(DIGITS[usize::from(byte >> 4)]));
        text.push(char::from(DIGITS[usize::from(byte & 0x0f)]));
    }
    text
}
