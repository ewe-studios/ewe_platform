//! The build executor (feature 14, section 6.6).
//!
//! It runs the steps in file order. For each changing step it copies the
//! snapshot of the step before to a work image, boots one `Writable` sandbox on
//! that image, applies the step, stops the sandbox cleanly and moves the work
//! image to `<key>.ext4`. A failure stops the build at that step, kills its
//! sandbox and removes its work image; the snapshots of the steps that passed
//! stay, because they are the cache.
//!
//! The image key is `H(last step key, canonical metadata)`. The commit uses
//! that key, so an unchanged build gives the same image and starts no sandbox
//! (invariant I4).

use std::collections::HashSet;
use std::future::Future;
use std::path::{Path, PathBuf};
use std::pin::Pin;
use std::sync::Arc;
use std::task::{Context as TaskContext, Poll};

use foundation_context::Ctx;
use foundation_errstacks::ErrorTrace;
use futures::channel::oneshot;
use futures::future::{select, Either, Shared};
use futures::{FutureExt as _, SinkExt as _, Stream, StreamExt};

use crate::native::artifacts::{manifest, ArtifactStore};
use crate::native::driver_files::{files, path_exists};
use crate::native::images::build::cache::{SnapshotName, StepCache, StepRecord};
use crate::native::images::build::keys::{self, image_key};
use crate::native::images::build::steps::{
    self, plan_add_excluding, plan_fetch, AddPlan, DownloadContext,
};
use crate::native::images::build::{BuildMetadata, BuildOptions};
use crate::native::images::import::{
    ImageImporter, ImageSource, ImportEvent, ImportOptions, ImportReport,
};
use crate::native::images::sandboxfile::{BaseRef, Sandboxfile, StepKind};
use crate::native::images::ImageStore;
use crate::native::publication::file_error;
use crate::shared::command::{Command, ExecEvent, StdinMode};
use crate::shared::control::{SandboxHandle, SandboxProvider};
use crate::shared::error::{SandboxError, SandboxResult};
use crate::shared::host::SandboxHost;
use crate::shared::ids::DriverId;
use crate::shared::images::{ImageManifest, IMAGE_SCHEMA};
use crate::shared::spec::{
    FirecrackerLaunch, GuestArch, ImageRef, KernelSource, NetworkMode, RootFs, RootMode,
    SandboxSpec,
};
use crate::shared::unpack::UnpackOptions;
use crate::shared::BoxByteStream;

/// The line of a step, as an attachment on an error that has no line field.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BuildStepLine(pub u32);

impl std::fmt::Display for BuildStepLine {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(formatter, "line {}", self.0)
    }
}

/// One progress value of a build.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BuildProgress {
    /// A step started. `text` is its canonical line.
    StepStarted {
        /// The step number, starting at 1.
        index: u32,
        /// The number of steps.
        total: u32,
        /// The build file line.
        line: u32,
        /// The canonical text of the step.
        text: String,
    },
    /// The step is a cache hit. It started no sandbox.
    CacheHit {
        /// The step number.
        index: u32,
    },
    /// One chunk of a step's output.
    Output {
        /// The step number.
        index: u32,
        /// Whether the chunk came from standard error.
        stderr: bool,
        /// The chunk.
        data: Vec<u8>,
    },
    /// The step ended.
    StepDone {
        /// The step number.
        index: u32,
        /// The time that the step took.
        millis: u64,
    },
    /// The builder commits the final image.
    Committing,
}

/// One item of a build stream.
#[derive(Debug)]
pub enum BuildEvent {
    /// One progress value.
    Progress(BuildProgress),
    /// The build ended with an image reference or an error.
    Done(Box<SandboxResult<ImageRef>>),
}

/// The progress stream of one build.
///
/// It ends after one [`BuildEvent::Done`]. Dropping the stream cancels active
/// guest work. The builder keeps the snapshots of completed steps.
pub struct BuildStream {
    events: futures::channel::mpsc::Receiver<BuildEvent>,
    cancel: Option<oneshot::Sender<()>>,
}

impl BuildStream {
    pub(crate) fn request_cancel(&mut self) {
        if let Some(cancel) = self.cancel.take() {
            let _ = cancel.send(());
        }
    }
}

impl Drop for BuildStream {
    fn drop(&mut self) {
        self.request_cancel();
    }
}

type BuildCancellation = Shared<oneshot::Receiver<()>>;

fn check_build_cancelled(cancel: &BuildCancellation) -> SandboxResult<()> {
    if cancel.clone().now_or_never().is_some() {
        return Err(SandboxError::StreamLost.into());
    }
    Ok(())
}

async fn until_build_cancelled<T>(
    cancel: &BuildCancellation,
    operation: impl Future<Output = SandboxResult<T>>,
) -> SandboxResult<T> {
    futures::pin_mut!(operation);
    match select(cancel.clone(), operation).await {
        Either::Left(_) => Err(SandboxError::StreamLost.into()),
        Either::Right((result, _)) => result,
    }
}

impl std::fmt::Debug for BuildStream {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("BuildStream")
            .finish_non_exhaustive()
    }
}

impl BuildStream {
    /// The next event, `None` after the stream ends.
    pub async fn next(&mut self) -> Option<BuildEvent> {
        StreamExt::next(self).await
    }
}

impl Stream for BuildStream {
    type Item = BuildEvent;

    fn poll_next(self: Pin<&mut Self>, context: &mut TaskContext<'_>) -> Poll<Option<Self::Item>> {
        self.get_mut().events.poll_next_unpin(context)
    }
}

/// The `Sandboxfile` builder of feature 14.
#[derive(Clone)]
pub struct ImageBuilder {
    ctx: Ctx,
    host: SandboxHost,
    store: ImageStore,
    importer: ImageImporter,
    control: Arc<dyn SandboxProvider>,
}

impl std::fmt::Debug for ImageBuilder {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("ImageBuilder")
            .field("store", &self.store)
            .finish_non_exhaustive()
    }
}

impl ImageBuilder {
    /// The builder over the store, the importer and the control plane.
    #[must_use]
    pub fn new(
        ctx: Ctx,
        host: SandboxHost,
        store: ImageStore,
        importer: ImageImporter,
        control: Arc<dyn SandboxProvider>,
    ) -> Self {
        Self {
            ctx,
            host,
            store,
            importer,
            control,
        }
    }

    /// The image store behind this builder.
    #[must_use]
    pub fn store(&self) -> &ImageStore {
        &self.store
    }

    /// Builds one image and returns its reference.
    ///
    /// # Errors
    /// The typed error of the failed step (feature 14, section 6.6).
    pub async fn build(
        &self,
        file: &Sandboxfile,
        context: &std::path::Path,
        options: BuildOptions,
    ) -> SandboxResult<ImageRef> {
        let mut stream = self.build_with_progress(file.clone(), context.to_path_buf(), options);
        while let Some(event) = stream.next().await {
            if let BuildEvent::Done(result) = event {
                return *result;
            }
        }
        Err(SandboxError::StreamLost.into())
    }

    /// Builds one image and reports its progress.
    #[must_use]
    pub fn build_with_progress(
        &self,
        file: Sandboxfile,
        context: PathBuf,
        options: BuildOptions,
    ) -> BuildStream {
        self.start_build(file, context, options, None)
    }

    /// Builds one image, reports progress, and exports the exact committed disk.
    #[must_use]
    pub fn build_portable_with_progress(
        &self,
        file: Sandboxfile,
        context: PathBuf,
        options: BuildOptions,
        output_dir: PathBuf,
    ) -> BuildStream {
        self.start_build(file, context, options, Some(output_dir))
    }

    fn start_build(
        &self,
        file: Sandboxfile,
        context: PathBuf,
        options: BuildOptions,
        output_dir: Option<PathBuf>,
    ) -> BuildStream {
        let capacity = options.limits.progress_queue.max(1);
        let (sender, events) = futures::channel::mpsc::channel(capacity);
        let mut on_failure = sender.clone();
        let builder = self.clone();
        let (cancel, cancelled) = oneshot::channel();
        let future = async move {
            let sink = ProgressSink(Some(sender.clone()));
            let mut sender = sender;
            let result = builder
                .build_inner(file, context, options, output_dir, sink, cancelled.shared())
                .await;
            let _ = sender.send(BuildEvent::Done(Box::new(result))).await;
        };
        if let Err(error) =
            foundation_core::valtron::send(foundation_core::valtron::from_future(future))
        {
            let error: ErrorTrace<SandboxError> = SandboxError::Io {
                op: "build".to_string(),
                message: format!("the valtron pool is not available: {error}"),
            }
            .into();
            let _ = on_failure.try_send(BuildEvent::Done(Box::new(Err(error))));
        }
        BuildStream {
            events,
            cancel: Some(cancel),
        }
    }

    /// The build story of section 6.6.
    async fn build_inner(
        &self,
        file: Sandboxfile,
        context: PathBuf,
        mut options: BuildOptions,
        output_dir: Option<PathBuf>,
        progress: ProgressSink,
        cancel: BuildCancellation,
    ) -> SandboxResult<ImageRef> {
        check_build_cancelled(&cancel)?;
        if options.release_recipe && options.size_mib == 0 {
            options.size_mib = crate::shared::limits::ImageLimits::default().default_size_mib;
        }
        let first = file
            .steps
            .first()
            .ok_or_else(|| SandboxError::InvalidSpec {
                field: "sandboxfile".to_string(),
                reason: "line 1: the build file has no steps".to_string(),
            })?;
        let StepKind::From(base) = &first.kind else {
            return Err(SandboxError::InvalidSpec {
                field: "sandboxfile".to_string(),
                reason: format!("line {}: the first instruction must be FROM", first.line),
            }
            .into());
        };

        if matches!(base, BaseRef::Alpine(version) if version == manifest::ALPINE_VERSION)
            && file.steps[1..].iter().all(|step| {
                !matches!(
                    step.kind,
                    StepKind::Add { .. } | StepKind::Fetch { .. } | StepKind::Run { .. }
                )
            })
        {
            return self
                .build_pinned_alpine(&file, &options, output_dir.as_deref(), &progress, &cancel)
                .await;
        }

        #[cfg(target_os = "linux")]
        if options.release_recipe
            && matches!(base, BaseRef::Oci(reference) if reference == crate::shared::release_catalog::RELEASE_PYTHON_OCI)
            && file.steps[1..].iter().all(|step| {
                !matches!(
                    step.kind,
                    StepKind::Add { .. } | StepKind::Fetch { .. } | StepKind::Run { .. }
                )
            })
        {
            return self
                .build_release_python(&file, &options, output_dir.as_deref(), &progress, &cancel)
                .await;
        }

        let native_files = files(&self.ctx)?;
        let cache = StepCache::new(
            self.ctx.clone(),
            native_files.clone(),
            &self.host.config.cache_dir,
            options.limits.clone(),
        )
        .await?;
        let mut state = self
            .resolve_build_base(&file, base, first.line, &options, &progress)
            .await?;
        state.excluded_dir = match output_dir.as_deref() {
            Some(path) if path_exists(&native_files, path).await => Some(
                native_files
                    .canonicalize_path_async(path.to_owned())
                    .await
                    .map_err(|error| {
                        file_error("resolve the build output directory", path, error)
                    })?,
            ),
            _ => None,
        };
        let mut driver = None;
        // Steps 2 and later: metadata or a changing step.
        for (position, step) in file.steps.iter().enumerate().skip(1) {
            check_build_cancelled(&cancel)?;
            self.run_step(
                &file,
                position,
                step,
                &context,
                &options,
                &cache,
                &mut driver,
                &progress,
                &mut state,
                &cancel,
            )
            .await?;
        }
        check_build_cancelled(&cancel)?;
        self.commit(
            &file,
            &options,
            output_dir.as_deref(),
            &cache,
            &progress,
            &mut state,
        )
        .await
    }

    /// Resolve the `FROM` image and initialize the state for guest build steps.
    async fn resolve_build_base(
        &self,
        file: &Sandboxfile,
        base: &BaseRef,
        line: u32,
        options: &BuildOptions,
        progress: &ProgressSink,
    ) -> SandboxResult<BuildState> {
        let total = u32::try_from(file.steps.len()).unwrap_or(u32::MAX);
        // Step 1: FROM. The base image is already a complete root file system.
        progress
            .step_started(1, total, line, &file.lines()[0])
            .await;
        let started = self.started();
        let (_base_path, base_manifest, base_cached) = self.resolve_base(base, options).await?;
        let metadata = metadata_from_manifest(&base_manifest);
        let base_rootfs_sha256 = match base {
            BaseRef::Image(ImageRef::Tag(name))
                if crate::shared::release_name::ReleaseGuestName::parse(name).is_some() =>
            {
                Some(base_manifest.rootfs_sha256.clone())
            }
            _ => None,
        };
        let previous_key = keys::base_key(&base_manifest.key, GuestArch::host(), options.size_mib);
        let snapshot = SnapshotName::Image(base_manifest.key.clone());
        let mut protected = HashSet::new();
        protected.insert(previous_key.clone());
        if base_cached {
            progress.cache_hit(1).await;
        }
        progress.step_done(1, self.elapsed(started)).await;

        Ok(BuildState {
            base_rootfs_sha256,
            excluded_dir: None,
            metadata,
            previous_key,
            snapshot,
            protected,
        })
    }

    /// Runs one step after `FROM`.
    #[allow(
        clippy::too_many_arguments,
        reason = "one call carries the step, its state and its progress"
    )]
    #[allow(
        clippy::too_many_lines,
        reason = "a step shares one cache key and one progress lifecycle"
    )]
    async fn run_step(
        &self,
        file: &Sandboxfile,
        position: usize,
        step: &crate::native::images::sandboxfile::Step,
        context: &std::path::Path,
        options: &BuildOptions,
        cache: &StepCache,
        driver: &mut Option<DriverId>,
        progress: &ProgressSink,
        state: &mut BuildState,
        cancel: &BuildCancellation,
    ) -> SandboxResult<()> {
        let total = u32::try_from(file.steps.len()).unwrap_or(u32::MAX);
        let index = u32::try_from(position + 1).unwrap_or(u32::MAX);
        let text = file.lines().get(position).cloned().unwrap_or_default();
        progress.step_started(index, total, step.line, &text).await;
        let started = self.started();
        let canonical = text.trim_end();
        let (key, plan) = match &step.kind {
            StepKind::Add {
                source,
                destination,
                mode,
            } => {
                let plan = plan_add_excluding(
                    files(&self.ctx)?.as_ref(),
                    context,
                    source,
                    destination,
                    *mode,
                    &options.limits,
                    state.excluded_dir.as_deref(),
                )
                .await
                .map_err(|error| with_line(error, step.line))?;
                let key = keys::step_key(&state.previous_key, canonical, Some(&plan.tree_hash));
                (key, Some(Action::Add(plan)))
            }
            StepKind::Fetch {
                url,
                sha256,
                destination,
            } => {
                let key = keys::step_key(&state.previous_key, canonical, None);
                let plan = Action::Fetch {
                    url: url.clone(),
                    sha256: sha256.clone(),
                    destination: destination.clone(),
                };
                (key, Some(plan))
            }
            StepKind::Run { .. } => {
                let key = keys::step_key(&state.previous_key, canonical, None);
                (key, Some(Action::Run))
            }
            _ => (keys::step_key(&state.previous_key, canonical, None), None),
        };

        if !options.no_cache {
            if let Some(record) = cache
                .hit(&key, |image| async move {
                    self.store.has(&ImageRef::Key(image)).await
                })
                .await
            {
                state.metadata = record.metadata;
                state.snapshot = record.snapshot;
                state.previous_key = key;
                state.protected.insert(state.previous_key.clone());
                cache.touch(&state.previous_key).await;
                progress.cache_hit(index).await;
                progress.step_done(index, self.elapsed(started)).await;
                return Ok(());
            }
        }

        match plan {
            None => apply_metadata(&mut state.metadata, &step.kind)?,
            Some(action) => {
                let selected = if let Some(selected) = *driver {
                    selected
                } else {
                    let selected = until_build_cancelled(
                        cancel,
                        self.choose_driver(file, options.firecracker_launch),
                    )
                    .await?;
                    *driver = Some(selected);
                    selected
                };
                let snapshot = self
                    .run_changing_step(
                        cache,
                        &selected,
                        &step.kind,
                        &state.metadata,
                        &state.snapshot,
                        &key,
                        action,
                        step.line,
                        index,
                        options,
                        progress,
                        cancel,
                    )
                    .await
                    .map_err(|error| with_line(error, step.line))?;
                state.snapshot = snapshot;
            }
        }
        let record = StepRecord {
            step: record_text(&text),
            metadata: state.metadata.clone(),
            snapshot: state.snapshot.clone(),
        };
        cache.save_record(&key, &record).await?;
        state.previous_key = key;
        state.protected.insert(state.previous_key.clone());
        cache.touch(&state.previous_key).await;
        progress.step_done(index, self.elapsed(started)).await;
        Ok(())
    }

    /// Commits the final image under the key of the last step and metadata.
    async fn commit(
        &self,
        file: &Sandboxfile,
        options: &BuildOptions,
        output_dir: Option<&std::path::Path>,
        cache: &StepCache,
        progress: &ProgressSink,
        state: &mut BuildState,
    ) -> SandboxResult<ImageRef> {
        progress.committing().await;
        let final_key = image_key(&state.previous_key, &state.metadata.canonical_json());
        let last_snapshot = self.snapshot_path(&state.snapshot).await?;
        let work = self.store.snapshot(&last_snapshot).await?;
        let manifest = final_manifest(
            &final_key,
            &state.metadata,
            file,
            state.base_rootfs_sha256.clone(),
        );
        let cache_tag = if output_dir.is_some() {
            None
        } else {
            options.tag.as_deref()
        };
        let mut image = match self
            .store
            .commit_keyed(work.clone(), manifest, cache_tag, final_key.clone())
            .await
        {
            Ok(image) => image,
            Err(error) => {
                super::super::remove_work_file(files(&self.ctx)?.as_ref(), &work).await;
                return Err(error);
            }
        };
        if let Some(output_dir) = output_dir {
            self.store.export_portable(&image, output_dir).await?;
            if let Some(tag) = &options.tag {
                self.store.set_tag(&final_key, tag).await?;
                image = ImageRef::Tag(tag.clone());
            }
        }
        state.protected.insert(state.previous_key.clone());
        cache.evict(&state.protected).await;
        Ok(image)
    }

    /// Format the verified Alpine base when a recipe only changes image metadata.
    async fn build_pinned_alpine(
        &self,
        file: &Sandboxfile,
        options: &BuildOptions,
        output_dir: Option<&Path>,
        progress: &ProgressSink,
        cancel: &BuildCancellation,
    ) -> SandboxResult<ImageRef> {
        let arch = GuestArch::host();
        let source = manifest::alpine_minirootfs(arch);
        let mut key = if options.size_mib == 0 {
            let limits = &self.host.config.image_limits;
            let source = format!(
                "{}/auto/{}/{}",
                source.sha256, limits.default_size_mib, limits.auto_reserve_bytes,
            );
            keys::base_key(&source, arch, 0)
        } else {
            keys::base_key(source.sha256, arch, options.size_mib)
        };
        let mut metadata = BuildMetadata::default();
        for (step, line) in file.steps[1..].iter().zip(&file.lines()[1..]) {
            apply_metadata(&mut metadata, &step.kind)?;
            key = keys::step_key(&key, line, None);
        }
        let key = image_key(&key, &metadata.canonical_json());
        let mut image = ImageRef::Key(key.clone());
        if options.no_cache || !self.store.has(&image).await {
            let artifacts =
                ArtifactStore::new(self.ctx.clone(), self.host.config.cache_dir.clone());
            let root = artifacts.alpine_rootfs_dir(arch).await?;
            check_build_cancelled(cancel)?;
            progress.committing().await;
            let work = self
                .store
                .create_work_image(options.size_mib, Some(&root))
                .await?;
            let manifest = final_manifest(&key, &metadata, file, None);
            match self
                .store
                .commit_keyed(work.clone(), manifest, None, key.clone())
                .await
            {
                Ok(reference) => image = reference,
                Err(error) => {
                    super::super::remove_work_file(files(&self.ctx)?.as_ref(), &work).await;
                    return Err(error);
                }
            }
        }
        if let Some(output_dir) = output_dir {
            self.store.export_portable(&image, output_dir).await?;
        }
        if let Some(tag) = &options.tag {
            self.store.set_tag(&key, tag).await?;
            image = ImageRef::Tag(tag.clone());
        }
        Ok(image)
    }

    /// Format the pinned Python recipe without starting a guest.
    #[cfg(target_os = "linux")]
    async fn build_release_python(
        &self,
        file: &Sandboxfile,
        options: &BuildOptions,
        output_dir: Option<&Path>,
        progress: &ProgressSink,
        cancel: &BuildCancellation,
    ) -> SandboxResult<ImageRef> {
        let files = files(&self.ctx)?;
        self.store.initialize().await?;
        let stage_path = self
            .store
            .work_dir()
            .join(format!("release-{}", self.store.random_name()?));
        let stage = files
            .create_staging_directory_async(stage_path.clone(), 0o700)
            .await
            .map_err(|error| file_error("stage the Python release root", &stage_path, error))?;
        let root = stage_path.join("root");
        files
            .create_directory_tree_async(root.clone(), 0o755)
            .await
            .map_err(|error| file_error("prepare the Python root filesystem", &root, error))?;
        let base = self
            .importer
            .stage_release_python(&root, &stage, options.size_mib)
            .await?;
        let mut metadata = metadata_from_manifest(&base);
        let mut key = keys::base_key(&base.source, base.arch, options.size_mib);
        for (step, line) in file.steps[1..].iter().zip(&file.lines()[1..]) {
            apply_metadata(&mut metadata, &step.kind)?;
            key = keys::step_key(&key, line, None);
        }
        check_build_cancelled(cancel)?;
        progress.committing().await;
        let key = image_key(&key, &metadata.canonical_json());
        let work = self
            .store
            .create_work_image(options.size_mib, Some(&root))
            .await?;
        let mut manifest = final_manifest(&key, &metadata, file, None);
        manifest.source = base.source;
        let outcome = self
            .store
            .commit_keyed(work.clone(), manifest, options.tag.as_deref(), key)
            .await;
        if outcome.is_err() {
            super::super::remove_work_file(&files, &work).await;
        }
        let image = outcome?;
        if let Some(directory) = output_dir {
            self.store.export_portable(&image, directory).await?;
        }
        Ok(image)
    }

    /// The driver that can run every step of `file`.
    async fn choose_driver(
        &self,
        file: &Sandboxfile,
        launch: FirecrackerLaunch,
    ) -> SandboxResult<DriverId> {
        let reports = self.control.probe().await?;
        let network_line = file.steps.iter().find_map(|step| match &step.kind {
            StepKind::Run {
                network: NetworkMode::Host,
                ..
            } => Some(step.line),
            _ => None,
        });
        let mut writable = false;
        for report in &reports {
            if launch == FirecrackerLaunch::Unjailed && report.driver != DriverId::Firecracker {
                continue;
            }
            if !report.usable || !has_writable(&report.capabilities) {
                continue;
            }
            writable = true;
            if network_line.is_some() && !report.capabilities.network_host {
                continue;
            }
            return Ok(report.driver);
        }
        if let Some(line) = network_line {
            if writable {
                return Err(
                    ErrorTrace::new(SandboxError::UnsupportedNetwork).attach(BuildStepLine(line))
                );
            }
        }
        Err(SandboxError::NoDriver { reports }.into())
    }

    /// Resolves the base of the `FROM` step, and whether it was cached.
    async fn resolve_base(
        &self,
        base: &BaseRef,
        options: &BuildOptions,
    ) -> SandboxResult<(PathBuf, ImageManifest, bool)> {
        match base {
            BaseRef::Preset(_) => Err(SandboxError::UnsupportedCapability {
                capability: "build a workload preset with the project deployment command"
                    .to_owned(),
            }
            .into()),
            BaseRef::Worker(_) => Err(SandboxError::UnsupportedCapability {
                capability: "building a Worker recipe as a guest image".to_string(),
            }
            .into()),
            BaseRef::Image(reference) => {
                let (path, manifest) = self.store.resolve(reference).await?;
                Ok((path, manifest, true))
            }
            BaseRef::Alpine(version) => {
                let report = self
                    .import_base(ImageSource::Alpine(version.clone()), options)
                    .await?;
                let (path, manifest) = self.store.resolve(&report.image).await?;
                Ok((path, manifest, report.cached))
            }
            BaseRef::Docker(name) => {
                let report = self
                    .import_base(ImageSource::Docker(name.clone()), options)
                    .await?;
                let (path, manifest) = self.store.resolve(&report.image).await?;
                Ok((path, manifest, report.cached))
            }
            BaseRef::Tar(path) => {
                let report = self
                    .import_base(ImageSource::Tar(path.clone()), options)
                    .await?;
                let (path, manifest) = self.store.resolve(&report.image).await?;
                Ok((path, manifest, report.cached))
            }
            BaseRef::Oci(reference) => {
                let report = self
                    .import_base(ImageSource::Oci(reference.clone()), options)
                    .await?;
                let (path, manifest) = self.store.resolve(&report.image).await?;
                Ok((path, manifest, report.cached))
            }
        }
    }

    /// Imports one base image.
    async fn import_base(
        &self,
        source: ImageSource,
        options: &BuildOptions,
    ) -> SandboxResult<ImportReport> {
        let mut stream = self.importer.import_with_progress(
            source,
            ImportOptions {
                tag: None,
                size_mib: options.size_mib,
                cmd: None,
                env: Vec::new(),
                pull: true,
            },
        );
        while let Some(event) = stream.next().await {
            match event {
                ImportEvent::Progress(_) => {}
                ImportEvent::Done(result) => return *result,
            }
        }
        Err(SandboxError::StreamLost.into())
    }

    /// Runs one changing step and returns the snapshot after it.
    ///
    /// # Errors
    /// The error of the step. The sandbox is killed and the work image is
    /// removed on every failure.
    #[allow(
        clippy::too_many_arguments,
        reason = "one call carries the step, its state and its progress"
    )]
    async fn run_changing_step(
        &self,
        cache: &StepCache,
        driver: &DriverId,
        kind: &StepKind,
        metadata: &BuildMetadata,
        snapshot: &SnapshotName,
        key: &str,
        action: Action,
        line: u32,
        index: u32,
        options: &BuildOptions,
        progress: &ProgressSink,
        cancel: &BuildCancellation,
    ) -> SandboxResult<SnapshotName> {
        let previous = self.snapshot_path(snapshot).await?;
        #[cfg(all(target_os = "linux", feature = "firecracker", feature = "cli"))]
        let (_stage, work, build_snapshot) = self
            .build_snapshot(&previous, *driver, options.firecracker_launch)
            .await?;
        #[cfg(not(all(target_os = "linux", feature = "firecracker", feature = "cli")))]
        let work = self.store.snapshot(&previous).await?;
        let network = match kind {
            StepKind::Run { network, .. } => *network,
            _ => NetworkMode::None,
        };
        let mut spec = SandboxSpec::new(RootFs::Ext4Image(work.clone()));
        spec.driver = Some(*driver);
        spec.firecracker_launch = options.firecracker_launch;
        #[cfg(all(target_os = "linux", feature = "firecracker", feature = "cli"))]
        {
            spec.build_snapshot = build_snapshot;
        }
        spec.root_mode = RootMode::Writable;
        spec.vcpus = options.vcpus;
        spec.memory_mib = options.memory_mib;
        spec.network = network;
        spec.env = metadata.env.clone();
        spec.workdir = metadata.workdir.clone().unwrap_or_else(|| "/".to_string());
        spec.kernel = metadata
            .kernel
            .as_ref()
            .map(|name| KernelSource::Named(name.clone()));
        let sandbox = match until_build_cancelled(cancel, self.control.create(spec)).await {
            Ok(sandbox) => sandbox,
            Err(error) => {
                super::super::remove_work_file(files(&self.ctx)?.as_ref(), &work).await;
                return Err(error);
            }
        };

        let applied = until_build_cancelled(
            cancel,
            self.apply_action(
                &sandbox, kind, action, metadata, line, index, options, progress,
            ),
        )
        .await;
        if let Err(error) = applied {
            let _ = sandbox.kill().await;
            super::super::remove_work_file(files(&self.ctx)?.as_ref(), &work).await;
            return Err(error);
        }
        let report = match sandbox.stop().await {
            Ok(report) => report,
            Err(error) => {
                let _ = sandbox.kill().await;
                super::super::remove_work_file(files(&self.ctx)?.as_ref(), &work).await;
                return Err(error);
            }
        };
        if report.killed {
            super::super::remove_work_file(files(&self.ctx)?.as_ref(), &work).await;
            return Err(SandboxError::Io {
                op: "unmount image".to_string(),
                message: "the sandbox was killed; the image may not be clean".to_string(),
            }
            .into());
        }
        if let Err(error) = check_build_cancelled(cancel) {
            super::super::remove_work_file(files(&self.ctx)?.as_ref(), &work).await;
            return Err(error);
        }
        cache.store_snapshot(key, &work).await?;
        Ok(SnapshotName::Step(key.to_string()))
    }

    #[cfg(all(target_os = "linux", feature = "firecracker", feature = "cli"))]
    async fn build_snapshot(
        &self,
        source: &Path,
        driver: DriverId,
        launch: crate::shared::spec::FirecrackerLaunch,
    ) -> SandboxResult<(
        Option<foundation_nativeapis::native::vfs::native_fs::NativeStagingDirectory>,
        PathBuf,
        Option<crate::native::firecracker::jailer::BuildSnapshot>,
    )> {
        use crate::native::firecracker::jailer;

        if driver != DriverId::Firecracker
            || !launch.is_default()
            || jailer::policy(&self.ctx, launch)?.is_none()
        {
            return Ok((None, self.store.snapshot(source).await?, None));
        }
        let files = files(&self.ctx)?;
        let path = self
            .store
            .work_dir()
            .join(format!("{}.run", self.store.random_name()?));
        let stage = files
            .create_staging_directory_async(path.clone(), 0o700)
            .await
            .map_err(|error| file_error("allocate a private build directory", &path, error))?;
        let disk = path.join("rootfs.ext4");
        files
            .clone_path_async(source.to_owned(), disk.clone())
            .await
            .map_err(|error| file_error("copy the build image", &disk, error))?;
        files
            .set_path_mode_async(disk.clone(), 0o600)
            .await
            .map_err(|error| file_error("protect the build image", &disk, error))?;
        let metadata = files
            .inspect_path_async(disk.clone())
            .await
            .map_err(|error| file_error("inspect the build image", &disk, error))?;
        let snapshot = jailer::BuildSnapshot::new(&metadata).map_err(|error| SandboxError::Io {
            op: "verify the private build image".into(),
            message: error.to_string(),
        })?;
        Ok((Some(stage), disk, Some(snapshot)))
    }

    /// Applies the action of one changing step in its sandbox.
    #[allow(
        clippy::too_many_arguments,
        reason = "one call carries the step, its sandbox and its progress"
    )]
    async fn apply_action(
        &self,
        sandbox: &SandboxHandle,
        kind: &StepKind,
        action: Action,
        metadata: &BuildMetadata,
        line: u32,
        index: u32,
        options: &BuildOptions,
        progress: &ProgressSink,
    ) -> SandboxResult<()> {
        match action {
            Action::Add(plan) => self.unpack(sandbox, plan.tar).await,
            Action::Fetch {
                url,
                sha256,
                destination,
            } => {
                let context = DownloadContext {
                    ctx: &self.ctx,
                    limits: &options.limits,
                };
                let path =
                    steps::download(&context, &self.host.config.cache_dir, &url, &sha256).await?;
                let size = files(&self.ctx)?
                    .stat_path_async(path.clone())
                    .await
                    .map_err(|error| file_error("inspect the downloaded build file", &path, error))?
                    .size;
                let plan = plan_fetch(&path, &destination, size);
                self.unpack(sandbox, plan).await
            }
            Action::Run => {
                let StepKind::Run { shell, script, .. } = kind else {
                    return Err(SandboxError::InvalidSpec {
                        field: "sandboxfile".to_string(),
                        reason: "the RUN action needs a RUN step".to_string(),
                    }
                    .into());
                };
                let mut command = Command::new(shell.clone());
                command.env = metadata.env.clone();
                command.cwd = Some(metadata.workdir.clone().unwrap_or_else(|| "/".to_string()));
                command.stdin = StdinMode::Piped;
                command.timeout = Some(options.limits.step_timeout);
                let mut handle = sandbox.exec(command).await?;
                let mut stdin = handle.stdin().ok_or(SandboxError::StreamLost)?;
                steps::write_script(
                    &mut stdin,
                    script,
                    steps::RunLimits {
                        chunk_bytes: self.host.config.artifact_limits.chunk_bytes,
                    },
                )
                .await?;
                stdin.close().await?;
                let mut events = handle.events();
                let mut exit = None;
                while let Some(item) = events.next().await {
                    match item? {
                        ExecEvent::Stdout(data) => {
                            progress.output(index, false, data).await;
                        }
                        ExecEvent::Stderr(data) => {
                            progress.output(index, true, data).await;
                        }
                        ExecEvent::Exit(status) => {
                            exit = Some(status);
                            break;
                        }
                    }
                }
                let status = match exit {
                    Some(status) => status,
                    None if handle.timed_out() => {
                        return Err(SandboxError::BuildStepFailed {
                            line,
                            exit: None,
                            signal: Some(9),
                        }
                        .into());
                    }
                    None => return Err(SandboxError::StreamLost.into()),
                };
                if status.exit_code() == Some(0) {
                    return Ok(());
                }
                Err(SandboxError::BuildStepFailed {
                    line,
                    exit: status.exit_code(),
                    signal: status.terminating_signal(),
                }
                .into())
            }
        }
    }

    /// Sends one tar plan to the sandbox root.
    async fn unpack(&self, sandbox: &SandboxHandle, plan: steps::TarPlan) -> SandboxResult<()> {
        let stream: BoxByteStream = plan.tar_stream(files(&self.ctx)?);
        sandbox
            .unpack(
                "/",
                stream,
                UnpackOptions {
                    keep_existing_dirs: true,
                    ..UnpackOptions::default()
                },
            )
            .await?;
        Ok(())
    }

    /// The host path of one snapshot name.
    async fn snapshot_path(&self, snapshot: &SnapshotName) -> SandboxResult<PathBuf> {
        match snapshot {
            SnapshotName::Image(key) => {
                let (path, _) = self.store.resolve(&ImageRef::Key(key.clone())).await?;
                Ok(path)
            }
            SnapshotName::Step(key) => {
                let path = self
                    .host
                    .config
                    .cache_dir
                    .join("images")
                    .join("steps")
                    .join(format!("{key}.ext4"));
                if path_exists(files(&self.ctx)?.as_ref(), &path).await {
                    Ok(path)
                } else {
                    Err(SandboxError::NotFound {
                        what: format!("the snapshot of step {key}"),
                    }
                    .into())
                }
            }
        }
    }

    /// The monotonic time now, for one step's duration.
    fn started(&self) -> foundation_compact::Instant {
        self.ctx.clock().now()
    }

    /// The milliseconds since `started`.
    fn elapsed(&self, started: foundation_compact::Instant) -> u64 {
        let elapsed = self.ctx.clock().now().saturating_duration_since(started);
        u64::try_from(elapsed.as_millis()).unwrap_or(u64::MAX)
    }
}

/// The state that the steps of one build carry.
struct BuildState {
    /// The resolved base digest when the recipe selects a release guest.
    base_rootfs_sha256: Option<String>,
    /// The portable output directory that an ancestor ADD skips.
    excluded_dir: Option<PathBuf>,
    /// The metadata so far.
    metadata: BuildMetadata,
    /// The key of the step before.
    previous_key: String,
    /// The snapshot of the step before.
    snapshot: SnapshotName,
    /// The keys that this build named. An eviction never removes one.
    protected: HashSet<String>,
}

/// The action that one changing step needs.
enum Action {
    /// Copy a tree from the build context.
    Add(AddPlan),
    /// Download and copy one file.
    Fetch {
        url: String,
        sha256: String,
        destination: String,
    },
    /// Run one script.
    Run,
}

/// The progress sink of one build.
#[derive(Clone, Default)]
struct ProgressSink(Option<futures::channel::mpsc::Sender<BuildEvent>>);

impl ProgressSink {
    /// Sends one value, and waits for room in a full queue.
    ///
    /// The queue has `BuildLimits::progress_queue` slots, so a consumer that
    /// pauses stops the build at this point instead of letting output collect
    /// in memory (invariant I12).
    async fn send(&self, progress: BuildProgress) {
        if let Some(sender) = &self.0 {
            let mut sender = sender.clone();
            let _ = sender.send(BuildEvent::Progress(progress)).await;
        }
    }

    async fn step_started(&self, index: u32, total: u32, line: u32, text: &str) {
        self.send(BuildProgress::StepStarted {
            index,
            total,
            line,
            text: text.lines().next().unwrap_or("").trim_end().to_string(),
        })
        .await;
    }

    async fn cache_hit(&self, index: u32) {
        self.send(BuildProgress::CacheHit { index }).await;
    }

    async fn output(&self, index: u32, stderr: bool, data: Vec<u8>) {
        self.send(BuildProgress::Output {
            index,
            stderr,
            data,
        })
        .await;
    }

    async fn step_done(&self, index: u32, millis: u64) {
        self.send(BuildProgress::StepDone { index, millis }).await;
    }

    async fn committing(&self) {
        self.send(BuildProgress::Committing).await;
    }
}

/// Whether one host has a writable ext4 root.
fn has_writable(caps: &crate::shared::driver::Capabilities) -> bool {
    caps.rootfs_ext4 && caps.root_modes.contains(&RootMode::Writable)
}

/// The metadata that a base image gives the build.
fn metadata_from_manifest(manifest: &ImageManifest) -> BuildMetadata {
    BuildMetadata {
        env: manifest.env.clone(),
        workdir: manifest.workdir.clone(),
        user: manifest.user.clone(),
        cmd: manifest.cmd.clone(),
        kernel: manifest.kernel.clone(),
        ports: manifest.ports.clone(),
    }
}

/// Applies one metadata-only step.
fn apply_metadata(metadata: &mut BuildMetadata, kind: &StepKind) -> SandboxResult<()> {
    match kind {
        StepKind::Env { key, value } => {
            if let Some(entry) = metadata.env.iter_mut().find(|entry| &entry.0 == key) {
                entry.1.clone_from(value);
            } else {
                metadata.env.push((key.clone(), value.clone()));
            }
        }
        StepKind::Workdir(path) => metadata.workdir = Some(path.clone()),
        StepKind::User(user) => metadata.user = Some(user.clone()),
        StepKind::Cmd(argv) => metadata.cmd = Some(argv.clone()),
        StepKind::Kernel(name) => metadata.kernel = Some(name.clone()),
        StepKind::Expose(port) => {
            if !metadata.ports.contains(port) {
                metadata.ports.push(*port);
            }
        }
        _ => {
            return Err(SandboxError::InvalidSpec {
                field: "sandboxfile".to_string(),
                reason: "the step changes the image".to_string(),
            }
            .into());
        }
    }
    Ok(())
}

/// The manifest of the final image.
fn final_manifest(
    key: &str,
    metadata: &BuildMetadata,
    file: &Sandboxfile,
    base_rootfs_sha256: Option<String>,
) -> ImageManifest {
    ImageManifest {
        schema: IMAGE_SCHEMA,
        key: key.to_string(),
        arch: GuestArch::host(),
        created_unix_ms: 0,
        cmd: metadata.cmd.clone(),
        env: metadata.env.clone(),
        workdir: metadata.workdir.clone(),
        user: metadata.user.clone(),
        kernel: metadata.kernel.clone(),
        ports: metadata.ports.clone(),
        base_rootfs_sha256,
        rootfs_sha256: String::new(),
        rootfs_size: 0,
        source: format!("sandboxfile:{key}"),
        steps: file.lines().iter().map(|line| record_text(line)).collect(),
    }
}

/// The one-line text of a canonical step.
fn record_text(text: &str) -> String {
    text.trim_end().to_string()
}

/// Adds the step line to an error that has no line field.
fn with_line(error: ErrorTrace<SandboxError>, line: u32) -> ErrorTrace<SandboxError> {
    let context = error.current_context().clone();
    if let SandboxError::InvalidSpec { field, reason } = context {
        if field == "sandboxfile" && !reason.starts_with("line ") {
            return error.change_context(SandboxError::InvalidSpec {
                field,
                reason: format!("line {line}: {reason}"),
            });
        }
    }
    error.attach(BuildStepLine(line))
}
