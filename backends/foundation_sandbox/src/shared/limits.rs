//! Every size and time limit of the platform.
//!
//! A limit is configuration, never a constant in a code path (root rule 8).
//! Each field has a default with the source of that default in its doc comment.

use std::time::Duration;

use serde::{Deserialize, Serialize};

use crate::shared::serde_helpers::duration_millis;

/// Every size and time limit of one sandbox.
///
/// Build a value with [`SandboxLimits::default`] and change the fields that
/// matter with the `with_` methods.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SandboxLimits {
    /// The deadline for one create: the driver launch, the readiness wait and
    /// `Prepare`.
    ///
    /// Default 10 s. Firecracker reaches user space in about 125 ms, and a cold
    /// Cloudflare container takes seconds. 10 s covers both and a slow CI host.
    #[serde(with = "duration_millis")]
    pub boot_timeout: Duration,
    /// Time for Cloudflare to distribute a container image and report a healthy placement.
    /// The default follows the ten-minute Kubernetes Deployment progress deadline.
    #[serde(with = "duration_millis", default = "default_placement_timeout")]
    pub cloudflare_placement_timeout: Duration,
    /// Interval between Cloudflare placement requests. The default matches container rollout polling.
    #[serde(with = "duration_millis", default = "default_placement_poll_interval")]
    pub cloudflare_placement_poll_interval: Duration,
    /// Time to verify a published Worker route. The ten-second default matches the sandbox boot budget.
    #[serde(with = "duration_millis", default = "default_route_timeout")]
    pub cloudflare_route_timeout: Duration,
    /// Interval between route checks. The default matches Cloudflare container rollout polling.
    #[serde(with = "duration_millis", default = "default_placement_poll_interval")]
    pub cloudflare_route_poll_interval: Duration,
    /// How many times a create starts a substrate again after an early exit or
    /// a start error.
    ///
    /// The count covers the driver launch (`start` and the settle window) and
    /// the slave readiness wait. A cold Cloudflare container can report an exit
    /// before the image or the microVM is ready, and a `start` call can fail.
    /// Each start attempt gets its own [`Self::boot_timeout`] readiness window.
    /// Default 2: the value that issues #1361 and #1378 name. A code `0` turns
    /// the retry off.
    #[serde(default = "default_start_retry_attempts")]
    pub start_retry_attempts: u32,
    /// The first backoff before a start retry.
    ///
    /// The backoff doubles on each retry and stops at [`Self::boot_timeout`].
    /// Default 250 ms: short enough for several retries inside a boot window.
    #[serde(with = "duration_millis", default = "default_start_retry_backoff")]
    pub start_retry_backoff: Duration,
    /// The time a started container must stay up before the driver trusts it.
    ///
    /// The driver races this window against the container exit. An exit inside
    /// the window starts the container again (issue #1378). Default 200 ms: a
    /// container that fails at start exits at once, and a healthy create pays
    /// only this short wait.
    #[serde(with = "duration_millis", default = "default_start_settle")]
    pub start_settle: Duration,
    /// The time a graceful stop waits before it forces the substrate down.
    ///
    /// Default 5 s: half of the Docker stop default of 10 s.
    #[serde(with = "duration_millis")]
    pub shutdown_grace: Duration,
    /// The deadline for one unary remote procedure call.
    ///
    /// Default 5 s. The calls are local or one hop.
    #[serde(with = "duration_millis")]
    pub rpc_timeout: Duration,
    /// The most time Create waits without a new stage or additional bytes.
    ///
    /// Default 60 s, matching the nginx proxy read timeout.
    #[serde(with = "duration_millis", default = "default_create_idle")]
    pub create_idle_timeout: Duration,
    /// A stage budget for work without a measurable byte count.
    ///
    /// When absent, use [`Self::create_idle_timeout`].
    #[serde(default)]
    pub create_opaque_timeout_ms: Option<u64>,
    /// The most time Create waits without receiving any event.
    ///
    /// Default 30 s, matching the Caddy HTTP idle check interval.
    #[serde(with = "duration_millis", default = "default_create_silence")]
    pub create_silence_timeout: Duration,
    /// A fixed caller deadline in milliseconds, when supplied.
    #[serde(default)]
    pub create_timeout_ms: Option<u64>,
    /// The interval between Create heartbeats during an opaque wait.
    ///
    /// Default 10 s, below the default stream silence limit.
    #[serde(with = "duration_millis", default = "default_create_heartbeat")]
    pub create_heartbeat_interval: Duration,
    /// The largest message that a server reads.
    ///
    /// Default 4 MiB: the default maximum message size of the gRPC protocol.
    pub max_message_bytes: usize,
    /// The maximum number of entries in one task history page or event batch.
    /// Default 100, which matches the GitHub REST API page limit.
    #[serde(default = "default_task_history_window")]
    pub max_task_history_window: usize,
    /// The largest byte chunk of one event, one input write or one file write.
    ///
    /// Default 64 KiB: the Linux pipe buffer size, so one pipe read is one
    /// event.
    pub chunk_bytes: usize,
    /// The most `Exec` sessions that one slave serves at the same time.
    ///
    /// Default 128: the default `SETTINGS_MAX_CONCURRENT_STREAMS` of nginx for
    /// HTTP/2.
    pub max_exec_sessions: usize,
    /// The most captured bytes for one output stream of `run`.
    ///
    /// Default 1 MiB: the `client_max_body_size` default of nginx.
    pub max_captured_output: usize,
    /// The most bytes of error text that one error carries.
    ///
    /// Default 64 KiB: `BodyLimits::max_error_body` in this repository.
    pub max_error_message: usize,
    /// The time the slave waits for output after a program exits.
    ///
    /// Default 2 s.
    #[serde(with = "duration_millis")]
    pub output_drain_timeout: Duration,
    /// The memory budget for output events from one background command.
    /// Default 1 MiB, the same as one capture from `run`.
    #[serde(default = "default_background_result_max_bytes")]
    pub background_result_max_bytes: usize,
    /// The time a running guest retains a completed background result.
    /// Default 5 minutes.
    #[serde(
        default = "default_background_result_retention",
        with = "duration_millis"
    )]
    pub background_result_retention: Duration,
    /// The time an upload may stay idle before the slave removes it.
    ///
    /// Default 60 s: the `client_body_timeout` default of nginx.
    #[serde(with = "duration_millis")]
    pub upload_idle_timeout: Duration,
    /// The maximum number of verified pending workload receipts per listener.
    /// Default 100, which matches the recommended concurrent stream limit in RFC 9113.
    #[serde(default = "default_workload_receipts")]
    pub max_workload_receipts: usize,
    /// The time one input write retries for queue space.
    ///
    /// Default 30 s: half of the `send_timeout` default of nginx (60 s).
    #[serde(with = "duration_millis")]
    pub input_retry_timeout: Duration,
    /// The most entries that one image unpack reads.
    ///
    /// Default 1 000 000. Feature 12 uses this limit.
    pub max_unpack_entries: usize,
    /// The most bytes that one image unpack writes.
    ///
    /// Default 16 GiB. The type is `u64` because a 32-bit target cannot hold
    /// 16 GiB in `usize`. Feature 12 uses this limit.
    pub max_unpack_bytes: u64,
    /// The longest path that one image unpack accepts.
    ///
    /// Default 4096: `PATH_MAX` on Linux. A longer path fails the unpack.
    pub max_unpack_path_bytes: usize,
    /// The most attempts for one personal Worker grant.
    ///
    /// One attempt adds the email to the authoritative durable set or applies
    /// the set to the Access policy. One apply costs one policy read and, when
    /// the policy lacks an email, one readback. Eight attempts cover a small
    /// administration group that adds emails at the same time. An attempt also
    /// follows a concurrent policy change, so both grants stay in the policy.
    #[serde(default = "default_grant_attempts")]
    pub max_grant_attempts: usize,
}

fn default_create_idle() -> Duration {
    Duration::from_secs(60)
}

fn default_create_silence() -> Duration {
    Duration::from_secs(30)
}

fn default_task_history_window() -> usize {
    100
}

fn default_workload_receipts() -> usize {
    100
}

fn default_create_heartbeat() -> Duration {
    Duration::from_secs(10)
}

/// The default number of start retries (issue #1361).
fn default_start_retry_attempts() -> u32 {
    2
}

/// The default first start-retry backoff (issue #1361).
fn default_start_retry_backoff() -> Duration {
    Duration::from_millis(250)
}

/// The default settle window of a started container (issue #1378).
fn default_start_settle() -> Duration {
    Duration::from_millis(200)
}

fn default_placement_timeout() -> Duration {
    Duration::from_secs(600)
}

fn default_placement_poll_interval() -> Duration {
    Duration::from_secs(2)
}

fn default_route_timeout() -> Duration {
    Duration::from_secs(10)
}

/// The default number of personal Worker grant reconcile rounds.
fn default_grant_attempts() -> usize {
    8
}

impl Default for SandboxLimits {
    fn default() -> Self {
        Self {
            boot_timeout: Duration::from_secs(10),
            cloudflare_placement_timeout: default_placement_timeout(),
            cloudflare_placement_poll_interval: default_placement_poll_interval(),
            cloudflare_route_timeout: default_route_timeout(),
            cloudflare_route_poll_interval: default_placement_poll_interval(),
            start_retry_attempts: default_start_retry_attempts(),
            start_retry_backoff: default_start_retry_backoff(),
            start_settle: default_start_settle(),
            shutdown_grace: Duration::from_secs(5),
            rpc_timeout: Duration::from_secs(5),
            create_idle_timeout: default_create_idle(),
            create_opaque_timeout_ms: None,
            create_silence_timeout: default_create_silence(),
            create_timeout_ms: None,
            create_heartbeat_interval: default_create_heartbeat(),
            max_message_bytes: 4 * 1024 * 1024,
            max_task_history_window: default_task_history_window(),
            chunk_bytes: 64 * 1024,
            max_exec_sessions: 128,
            max_captured_output: 1024 * 1024,
            max_error_message: 64 * 1024,
            output_drain_timeout: Duration::from_secs(2),
            background_result_max_bytes: default_background_result_max_bytes(),
            background_result_retention: default_background_result_retention(),
            upload_idle_timeout: Duration::from_secs(60),
            max_workload_receipts: default_workload_receipts(),
            input_retry_timeout: Duration::from_secs(30),
            max_unpack_entries: 1_000_000,
            max_unpack_bytes: 16 * 1024 * 1024 * 1024,
            max_unpack_path_bytes: 4096,
            max_grant_attempts: default_grant_attempts(),
        }
    }
}

/// Every size and time limit of one `Sandboxfile` build (feature 14).
///
/// Build a value with [`BuildLimits::default`] and change the fields that
/// matter with the `with_` methods.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct BuildLimits {
    /// The largest build file that the parser reads.
    ///
    /// Default 1 MiB: the `client_max_body_size` default of nginx. A build
    /// file is text, so this is generous.
    pub max_file_bytes: u64,
    /// The most instructions that one build file may hold.
    ///
    /// Default 1000. A build file that needs more steps is a script that
    /// belongs in a `RUN` step.
    pub max_steps: usize,
    /// The most progress values that the builder holds for a slow consumer.
    ///
    /// Default 8: the `proxy_buffers` count default of nginx. The build waits
    /// for room, so a consumer that pauses does not let output collect in
    /// host memory (invariant I12).
    pub progress_queue: usize,
    /// The largest file that one `FETCH` downloads.
    ///
    /// Default 1 GiB: the default of
    /// [`ArtifactLimits::max_download_bytes`].
    pub max_fetch_bytes: u64,
    /// The longest time that one `RUN` step may take.
    ///
    /// Default 30 minutes. A build step that compiles a large program is
    /// slower than a sandbox command, so the value is larger than the
    /// shutdown grace.
    #[serde(with = "duration_millis")]
    pub step_timeout: Duration,
    /// The most bytes that the step cache keeps.
    ///
    /// Default 20 GiB. When the cache passes this size, the builder removes
    /// the snapshots whose access time is oldest, and never one that the
    /// running build named.
    pub cache_max_bytes: u64,
    /// The most bytes that one `ADD` copies from the build context.
    ///
    /// Default 2 GiB: a smaller limit than the image size, because a build
    /// context is source code and data, not a whole root file system.
    pub max_context_bytes: u64,
    /// The most entries that one `ADD` copies.
    ///
    /// Default 100 000. A source tree with more entries is larger than the
    /// default image size in metadata alone.
    pub max_context_entries: usize,
}

impl Default for BuildLimits {
    fn default() -> Self {
        Self {
            max_file_bytes: 1024 * 1024,
            max_steps: 1000,
            progress_queue: 8,
            max_fetch_bytes: 1024 * 1024 * 1024,
            step_timeout: Duration::from_mins(30),
            cache_max_bytes: 20 * 1024 * 1024 * 1024,
            max_context_bytes: 2 * 1024 * 1024 * 1024,
            max_context_entries: 100_000,
        }
    }
}

impl BuildLimits {
    /// A set of limits with every default.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Replaces [`Self::max_file_bytes`].
    #[must_use]
    pub fn with_max_file_bytes(mut self, value: u64) -> Self {
        self.max_file_bytes = value;
        self
    }

    /// Replaces [`Self::max_steps`].
    #[must_use]
    pub fn with_max_steps(mut self, value: usize) -> Self {
        self.max_steps = value;
        self
    }

    /// Replaces [`Self::progress_queue`].
    #[must_use]
    pub fn with_progress_queue(mut self, value: usize) -> Self {
        self.progress_queue = value;
        self
    }

    /// Replaces [`Self::max_fetch_bytes`].
    #[must_use]
    pub fn with_max_fetch_bytes(mut self, value: u64) -> Self {
        self.max_fetch_bytes = value;
        self
    }

    /// Replaces [`Self::step_timeout`].
    #[must_use]
    pub fn with_step_timeout(mut self, value: Duration) -> Self {
        self.step_timeout = value;
        self
    }

    /// Replaces [`Self::cache_max_bytes`].
    #[must_use]
    pub fn with_cache_max_bytes(mut self, value: u64) -> Self {
        self.cache_max_bytes = value;
        self
    }

    /// Replaces [`Self::max_context_bytes`].
    #[must_use]
    pub fn with_max_context_bytes(mut self, value: u64) -> Self {
        self.max_context_bytes = value;
        self
    }

    /// Replaces [`Self::max_context_entries`].
    #[must_use]
    pub fn with_max_context_entries(mut self, value: usize) -> Self {
        self.max_context_entries = value;
        self
    }

    /// Whether every time and every size limit is more than zero.
    #[must_use]
    pub fn all_positive(&self) -> bool {
        self.max_file_bytes > 0
            && self.max_steps > 0
            && self.progress_queue > 0
            && self.max_fetch_bytes > 0
            && !self.step_timeout.is_zero()
            && self.cache_max_bytes > 0
            && self.max_context_bytes > 0
            && self.max_context_entries > 0
    }
}

/// Integrity checks for an image resolved from the local store.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ImageVerification {
    /// Hash the disk when the file or expected digest changes.
    #[default]
    OnChange,
    /// Hash the disk every time it is resolved.
    Always,
    /// Hash the disk only when verification is explicitly requested.
    Manual,
}

/// Every size and time limit of the sandbox image store.
///
/// Build a value with [`ImageLimits::default`] and change the fields that
/// matter with the `with_` methods.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ImageLimits {
    /// Verification policy for stored images. Defaults to on-change.
    #[serde(default)]
    pub verification: ImageVerification,
    /// Maximum bytes to read from a cached verification receipt.
    /// The default is 2,048 bytes.
    #[serde(default = "image_verification_receipt_max_bytes")]
    pub verification_receipt_max_bytes: usize,
    /// Maximum bytes in a local image tag record that stores a command.
    /// Defaults to 32 KiB, one quarter of the Linux limit for one process argument on a 4 KiB page.
    #[serde(default = "image_tag_record_max_bytes")]
    pub tag_record_max_bytes: usize,
    /// The size of a blank work image and the automatic capacity limit in mebibytes.
    ///
    /// Default 4096. The file is sparse, so its disk use is its content; a
    /// guest that fills it gets `ENOSPC` and the error names this limit.
    pub default_size_mib: u32,
    /// Free filesystem bytes to leave in an automatically sized guest disk.
    /// The default is 8 mebibytes, as in the disk image builder example.
    #[serde(default = "image_auto_reserve_bytes")]
    pub auto_reserve_bytes: u64,
    /// The longest time to format and populate one local image.
    /// Default 5 minutes, the containerd container runtime's default image pull window.
    #[serde(default = "image_format_timeout", with = "duration_millis")]
    pub format_timeout: Duration,
    /// The oldest age of a work image that the store removes at start.
    ///
    /// Default 24 h. A work image older than this belongs to a tool that died;
    /// the store removes it at start.
    #[serde(with = "duration_millis")]
    pub work_max_age: Duration,
    /// The longest time that one image import waits for a Docker image pull.
    ///
    /// Default 10 minutes: the default pull deadline of the containerd
    /// container runtime interface (CRI) is 5 minutes, and a full pull gets
    /// twice that (feature 10, section 6.2). The import of feature 13 uses it.
    #[serde(with = "duration_millis")]
    pub pull_timeout: Duration,
    /// The most bytes that one image export may stream into the guest.
    ///
    /// Default 16 GiB: the same value as
    /// [`SandboxLimits::max_unpack_bytes`], the limit that the slave applies.
    /// The importer counts the export chunks and stops one that passes this
    /// limit (feature 13, invariant I1).
    pub max_archive_bytes: u64,
    /// The most bytes that the registry blob cache keeps.
    ///
    /// Default 20 GiB: the same value as
    /// [`BuildLimits::cache_max_bytes`]. When the cache passes this size, the
    /// importer removes the blobs whose last use is oldest, and never one that
    /// the running import named (feature 15, section 6.4).
    pub blob_cache_max_bytes: u64,
    /// The youngest age of a blob that the importer keeps in the cache.
    ///
    /// Default 1 hour. A blob that another import used within this age is not
    /// removed, so a concurrent import keeps the blob that it just read. The
    /// limit bounds the overshoot of the cache to the pulls of one hour.
    #[serde(with = "duration_millis")]
    pub blob_cache_min_age: Duration,
}

fn image_auto_reserve_bytes() -> u64 {
    8 * 1024 * 1024
}

fn image_format_timeout() -> Duration {
    Duration::from_mins(5)
}

fn image_verification_receipt_max_bytes() -> usize {
    2 * 1024
}

fn image_tag_record_max_bytes() -> usize {
    32 * 1024
}

impl Default for ImageLimits {
    fn default() -> Self {
        Self {
            verification: ImageVerification::default(),
            verification_receipt_max_bytes: image_verification_receipt_max_bytes(),
            tag_record_max_bytes: image_tag_record_max_bytes(),
            default_size_mib: 4096,
            auto_reserve_bytes: image_auto_reserve_bytes(),
            format_timeout: image_format_timeout(),
            work_max_age: Duration::from_hours(24),
            pull_timeout: Duration::from_mins(10),
            max_archive_bytes: 16 * 1024 * 1024 * 1024,
            blob_cache_max_bytes: 20 * 1024 * 1024 * 1024,
            blob_cache_min_age: Duration::from_hours(1),
        }
    }
}

impl ImageLimits {
    /// Sets the stored image integrity policy.
    #[must_use]
    pub fn with_verification(mut self, verification: ImageVerification) -> Self {
        self.verification = verification;
        self
    }

    /// Replaces [`Self::verification_receipt_max_bytes`].
    #[must_use]
    pub fn with_verification_receipt_max_bytes(mut self, value: usize) -> Self {
        self.verification_receipt_max_bytes = value;
        self
    }

    /// Replaces [`Self::tag_record_max_bytes`].
    #[must_use]
    pub fn with_tag_record_max_bytes(mut self, value: usize) -> Self {
        self.tag_record_max_bytes = value;
        self
    }

    /// A set of limits with every default.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the free space for automatically sized disks.
    #[must_use]
    pub fn with_auto_reserve_bytes(mut self, value: u64) -> Self {
        self.auto_reserve_bytes = value;
        self
    }

    /// Replaces [`Self::default_size_mib`].
    #[must_use]
    pub fn with_default_size_mib(mut self, value: u32) -> Self {
        self.default_size_mib = value;
        self
    }

    /// Replaces [`Self::format_timeout`].
    #[must_use]
    pub fn with_format_timeout(mut self, value: Duration) -> Self {
        self.format_timeout = value;
        self
    }

    /// Replaces [`Self::work_max_age`].
    #[must_use]
    pub fn with_work_max_age(mut self, value: Duration) -> Self {
        self.work_max_age = value;
        self
    }

    /// Replaces [`Self::pull_timeout`].
    #[must_use]
    pub fn with_pull_timeout(mut self, value: Duration) -> Self {
        self.pull_timeout = value;
        self
    }

    /// Replaces [`Self::max_archive_bytes`].
    #[must_use]
    pub fn with_max_archive_bytes(mut self, value: u64) -> Self {
        self.max_archive_bytes = value;
        self
    }

    /// Replaces [`Self::blob_cache_max_bytes`].
    #[must_use]
    pub fn with_blob_cache_max_bytes(mut self, value: u64) -> Self {
        self.blob_cache_max_bytes = value;
        self
    }

    /// Replaces [`Self::blob_cache_min_age`].
    #[must_use]
    pub fn with_blob_cache_min_age(mut self, value: Duration) -> Self {
        self.blob_cache_min_age = value;
        self
    }
}

/// Every size and time limit of the guest-artifact store.
///
/// Build a value with [`ArtifactLimits::default`] and change the fields that
/// matter with the `with_` methods. The store reads it from
/// [`HostConfig`](crate::shared::host::HostConfig)`::artifact_limits`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ArtifactLimits {
    /// The most bytes in a private runtime checksum manifest.
    /// The release installer uses the same one mebibyte limit.
    #[serde(default = "default_runtime_manifest_limit")]
    pub max_runtime_manifest_bytes: usize,
    /// The most bytes in one page of the release index.
    /// The release bootstrap uses the same sixteen mebibyte limit.
    #[serde(default = "default_runtime_index_limit")]
    pub max_runtime_index_bytes: usize,
    /// The largest body that one download writes.
    ///
    /// Default 1 GiB. The largest pinned artifact is the Firecracker kernel at
    /// about 40 MiB; a user image can be larger.
    pub max_download_bytes: u64,
    /// The most bytes that one archive unpack writes.
    ///
    /// Default 4 GiB. The type is `u64` because a 32-bit target cannot hold
    /// 4 GiB in `usize`.
    pub max_unpacked_bytes: u64,
    /// The most entries that one archive unpack reads.
    ///
    /// Default 1 000 000. The Alpine minirootfs has about 500 entries.
    pub max_entries: usize,
    /// The byte allowance for tar headers per entry and the end-of-archive trailer.
    ///
    /// Default 1024 bytes: two 512-byte POSIX tar blocks per entry for a header
    /// plus a PAX or GNU long-path extension, and a 1024-byte zero trailer.
    #[serde(default = "default_tar_header_overhead_bytes")]
    pub tar_header_overhead_bytes: u64,
    /// The most bytes of an error body that the store reads.
    ///
    /// Default 64 KiB: `BodyLimits::max_error_body` in this repository, the
    /// same value as [`SandboxLimits::max_error_message`].
    pub max_error_message: usize,
    /// The largest buffer that one body read or one file write uses.
    ///
    /// Default 64 KiB: the Linux pipe buffer size. The download holds at most
    /// one buffer of this size.
    pub chunk_bytes: usize,
    /// The deadline for the connection to the artifact server.
    ///
    /// Default 10 s. The transport of Go `net/http` waits 30 s, and the
    /// `dial_timeout` default of Caddy is 5 s. 10 s covers a slow CI host.
    #[serde(with = "duration_millis")]
    pub connect_timeout: Duration,
    /// The longest time that one body read waits for the next bytes.
    ///
    /// Default 60 s: the `client_body_timeout` default of nginx. A body that
    /// sends no byte in this time fails the download.
    #[serde(with = "duration_millis")]
    pub idle_timeout: Duration,
    /// Minimum interval between measured download updates for Create.
    ///
    /// Default 250 ms. The first bytes and each new stage are immediate.
    #[serde(
        with = "duration_millis",
        default = "default_artifact_progress_interval"
    )]
    pub progress_interval: Duration,
}

fn default_runtime_index_limit() -> usize {
    16 * 1024 * 1024
}

fn default_runtime_manifest_limit() -> usize {
    1024 * 1024
}

fn default_artifact_progress_interval() -> Duration {
    Duration::from_millis(250)
}

fn default_tar_header_overhead_bytes() -> u64 {
    1024
}

impl Default for ArtifactLimits {
    fn default() -> Self {
        Self {
            max_runtime_manifest_bytes: default_runtime_manifest_limit(),
            max_runtime_index_bytes: default_runtime_index_limit(),
            max_download_bytes: 1024 * 1024 * 1024,
            max_unpacked_bytes: 4 * 1024 * 1024 * 1024,
            max_entries: 1_000_000,
            tar_header_overhead_bytes: default_tar_header_overhead_bytes(),
            max_error_message: 64 * 1024,
            chunk_bytes: 64 * 1024,
            connect_timeout: Duration::from_secs(10),
            idle_timeout: Duration::from_secs(60),
            progress_interval: default_artifact_progress_interval(),
        }
    }
}

impl ArtifactLimits {
    /// A set of limits with every default.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Replaces [`Self::max_runtime_index_bytes`].
    #[must_use]
    pub fn with_max_runtime_index_bytes(mut self, value: usize) -> Self {
        self.max_runtime_index_bytes = value;
        self
    }

    /// Replaces [`Self::max_runtime_manifest_bytes`].
    #[must_use]
    pub fn with_max_runtime_manifest_bytes(mut self, value: usize) -> Self {
        self.max_runtime_manifest_bytes = value;
        self
    }

    /// Replaces [`Self::max_download_bytes`].
    #[must_use]
    pub fn with_max_download_bytes(mut self, value: u64) -> Self {
        self.max_download_bytes = value;
        self
    }

    /// Replaces [`Self::max_unpacked_bytes`].
    #[must_use]
    pub fn with_max_unpacked_bytes(mut self, value: u64) -> Self {
        self.max_unpacked_bytes = value;
        self
    }

    /// Replaces [`Self::max_entries`].
    #[must_use]
    pub fn with_max_entries(mut self, value: usize) -> Self {
        self.max_entries = value;
        self
    }

    /// Replaces [`Self::tar_header_overhead_bytes`].
    #[must_use]
    pub fn with_tar_header_overhead_bytes(mut self, value: u64) -> Self {
        self.tar_header_overhead_bytes = value;
        self
    }

    /// Returns the total byte limit for a tar stream including header overhead.
    #[must_use]
    pub fn max_tar_stream_bytes(&self) -> u64 {
        let overhead = (self.max_entries as u64)
            .saturating_mul(self.tar_header_overhead_bytes)
            .saturating_add(self.tar_header_overhead_bytes);
        self.max_unpacked_bytes.saturating_add(overhead)
    }

    /// Replaces [`Self::max_error_message`].
    #[must_use]
    pub fn with_max_error_message(mut self, value: usize) -> Self {
        self.max_error_message = value;
        self
    }

    /// Replaces [`Self::chunk_bytes`].
    #[must_use]
    pub fn with_chunk_bytes(mut self, value: usize) -> Self {
        self.chunk_bytes = value;
        self
    }

    /// Replaces [`Self::connect_timeout`].
    #[must_use]
    pub fn with_connect_timeout(mut self, value: Duration) -> Self {
        self.connect_timeout = value;
        self
    }

    /// Replaces [`Self::idle_timeout`].
    #[must_use]
    pub fn with_idle_timeout(mut self, value: Duration) -> Self {
        self.idle_timeout = value;
        self
    }

    /// Replaces [`Self::progress_interval`].
    #[must_use]
    pub fn with_progress_interval(mut self, value: Duration) -> Self {
        self.progress_interval = value;
        self
    }

    /// Whether every time and every size limit is more than zero.
    #[must_use]
    pub fn all_positive(&self) -> bool {
        self.max_runtime_manifest_bytes > 0
            && self.max_runtime_index_bytes > 0
            && self.max_download_bytes > 0
            && self.max_unpacked_bytes > 0
            && self.max_entries > 0
            && self.tar_header_overhead_bytes > 0
            && self.max_error_message > 0
            && self.chunk_bytes > 0
            && !self.connect_timeout.is_zero()
            && !self.idle_timeout.is_zero()
            && !self.progress_interval.is_zero()
    }
}

impl SandboxLimits {
    /// Set the deadline and polling interval for Cloudflare container placement.
    #[must_use]
    pub fn with_cloudflare_placement(mut self, timeout: Duration, poll_interval: Duration) -> Self {
        self.cloudflare_placement_timeout = timeout;
        self.cloudflare_placement_poll_interval = poll_interval;
        self
    }

    /// Set the deadline and polling interval for a published Cloudflare Worker route.
    #[must_use]
    pub fn with_cloudflare_route_readiness(
        mut self,
        timeout: Duration,
        poll_interval: Duration,
    ) -> Self {
        self.cloudflare_route_timeout = timeout;
        self.cloudflare_route_poll_interval = poll_interval;
        self
    }

    /// A set of limits with every default.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Replaces [`Self::boot_timeout`].
    #[must_use]
    pub fn with_boot_timeout(mut self, value: Duration) -> Self {
        self.boot_timeout = value;
        self
    }

    /// Replaces [`Self::start_retry_attempts`].
    #[must_use]
    pub fn with_start_retry_attempts(mut self, value: u32) -> Self {
        self.start_retry_attempts = value;
        self
    }

    /// Replaces [`Self::start_retry_backoff`].
    #[must_use]
    pub fn with_start_retry_backoff(mut self, value: Duration) -> Self {
        self.start_retry_backoff = value;
        self
    }

    /// Replaces [`Self::start_settle`].
    #[must_use]
    pub fn with_start_settle(mut self, value: Duration) -> Self {
        self.start_settle = value;
        self
    }

    /// Match the default remote Cloudflare container and control call deadlines.
    #[must_use]
    pub fn for_cloudflare(self) -> Self {
        self.with_boot_timeout(Duration::from_secs(60))
            .with_rpc_timeout(Duration::from_secs(30))
    }

    /// Use the selected driver's defaults for a remote create request.
    #[must_use]
    pub fn for_remote_create(self, driver: Option<super::ids::DriverId>) -> Self {
        if driver == Some(super::ids::DriverId::CloudflareContainer) {
            let limits = self.for_cloudflare();
            let wait = limits.create_deadline();
            let limits = limits.with_rpc_timeout(wait);
            if limits.create_opaque_timeout_ms.is_none() {
                return limits.with_create_opaque_timeout(wait);
            }
            return limits;
        }
        self
    }

    /// The deadline for driver launch, guest readiness, and `Prepare`.
    #[must_use]
    pub fn create_deadline(&self) -> Duration {
        self.boot_timeout
    }

    /// A fixed caller deadline for the remote operation, when set.
    #[must_use]
    pub fn create_timeout(&self) -> Option<Duration> {
        self.create_timeout_ms.map(Duration::from_millis)
    }

    /// Replaces [`Self::shutdown_grace`].
    #[must_use]
    pub fn with_shutdown_grace(mut self, value: Duration) -> Self {
        self.shutdown_grace = value;
        self
    }

    /// Replaces [`Self::rpc_timeout`].
    #[must_use]
    pub fn with_rpc_timeout(mut self, value: Duration) -> Self {
        self.rpc_timeout = value;
        self
    }

    /// Replaces [`Self::create_idle_timeout`].
    #[must_use]
    pub fn with_create_idle_timeout(mut self, value: Duration) -> Self {
        self.create_idle_timeout = value;
        self
    }

    /// Sets the budget for one stage without a measurable byte count.
    #[must_use]
    pub fn with_create_opaque_timeout(mut self, value: Duration) -> Self {
        self.create_opaque_timeout_ms = Some(u64::try_from(value.as_millis()).unwrap_or(u64::MAX));
        self
    }

    /// Replaces [`Self::create_silence_timeout`].
    #[must_use]
    pub fn with_create_silence_timeout(mut self, value: Duration) -> Self {
        self.create_silence_timeout = value;
        self
    }

    /// Sets a fixed deadline for a remote create.
    #[must_use]
    pub fn with_create_timeout(mut self, value: Duration) -> Self {
        self.create_timeout_ms = Some(u64::try_from(value.as_millis()).unwrap_or(u64::MAX));
        self
    }

    /// Apply optional caller timeout overrides given in seconds.
    #[must_use]
    pub fn with_create_timeout_seconds(
        mut self,
        idle: Option<u64>,
        opaque: Option<u64>,
        overall: Option<u64>,
    ) -> Self {
        if let Some(seconds) = idle {
            self = self.with_create_idle_timeout(Duration::from_secs(seconds));
        }
        if let Some(seconds) = opaque {
            self = self.with_create_opaque_timeout(Duration::from_secs(seconds));
        }
        if let Some(seconds) = overall {
            self = self.with_create_timeout(Duration::from_secs(seconds));
        }
        self
    }

    /// Replaces [`Self::create_heartbeat_interval`].
    #[must_use]
    pub fn with_create_heartbeat_interval(mut self, value: Duration) -> Self {
        self.create_heartbeat_interval = value;
        self
    }

    /// Replaces [`Self::max_message_bytes`].
    #[must_use]
    pub fn with_max_message_bytes(mut self, value: usize) -> Self {
        self.max_message_bytes = value;
        self
    }

    /// Replaces [`Self::max_task_history_window`].
    #[must_use]
    pub fn with_max_task_history_window(mut self, value: usize) -> Self {
        self.max_task_history_window = value;
        self
    }

    /// Replaces [`Self::chunk_bytes`].
    #[must_use]
    pub fn with_chunk_bytes(mut self, value: usize) -> Self {
        self.chunk_bytes = value;
        self
    }

    /// Replaces [`Self::max_exec_sessions`].
    #[must_use]
    pub fn with_max_exec_sessions(mut self, value: usize) -> Self {
        self.max_exec_sessions = value;
        self
    }

    /// Replaces [`Self::max_captured_output`].
    #[must_use]
    pub fn with_max_captured_output(mut self, value: usize) -> Self {
        self.max_captured_output = value;
        self
    }

    /// Replaces [`Self::max_error_message`].
    #[must_use]
    pub fn with_max_error_message(mut self, value: usize) -> Self {
        self.max_error_message = value;
        self
    }

    /// Replaces [`Self::output_drain_timeout`].
    #[must_use]
    pub fn with_output_drain_timeout(mut self, value: Duration) -> Self {
        self.output_drain_timeout = value;
        self
    }

    /// Replaces the byte budget for one background result.
    #[must_use]
    pub fn with_background_result_max_bytes(mut self, value: usize) -> Self {
        self.background_result_max_bytes = value;
        self
    }

    /// Replaces the retention time for completed background results.
    #[must_use]
    pub fn with_background_result_retention(mut self, value: Duration) -> Self {
        self.background_result_retention = value;
        self
    }

    /// Replaces [`Self::max_workload_receipts`].
    #[must_use]
    pub fn with_max_workload_receipts(mut self, value: usize) -> Self {
        self.max_workload_receipts = value;
        self
    }

    /// Replaces [`Self::upload_idle_timeout`].
    #[must_use]
    pub fn with_upload_idle_timeout(mut self, value: Duration) -> Self {
        self.upload_idle_timeout = value;
        self
    }

    /// Replaces [`Self::input_retry_timeout`].
    #[must_use]
    pub fn with_input_retry_timeout(mut self, value: Duration) -> Self {
        self.input_retry_timeout = value;
        self
    }

    /// Replaces [`Self::max_unpack_entries`].
    #[must_use]
    pub fn with_max_unpack_entries(mut self, value: usize) -> Self {
        self.max_unpack_entries = value;
        self
    }

    /// Replaces [`Self::max_unpack_bytes`].
    #[must_use]
    pub fn with_max_unpack_bytes(mut self, value: u64) -> Self {
        self.max_unpack_bytes = value;
        self
    }

    /// Replaces [`Self::max_unpack_path_bytes`].
    #[must_use]
    pub fn with_max_unpack_path_bytes(mut self, value: usize) -> Self {
        self.max_unpack_path_bytes = value;
        self
    }

    /// Whether every time and every size limit is more than zero.
    #[must_use]
    pub fn all_positive(&self) -> bool {
        !self.boot_timeout.is_zero()
            && !self.cloudflare_placement_timeout.is_zero()
            && !self.cloudflare_placement_poll_interval.is_zero()
            && !self.cloudflare_route_timeout.is_zero()
            && !self.cloudflare_route_poll_interval.is_zero()
            && !self.shutdown_grace.is_zero()
            && !self.rpc_timeout.is_zero()
            && self.max_message_bytes > 0
            && self.max_task_history_window > 0
            && self.chunk_bytes > 0
            && self.max_exec_sessions > 0
            && self.max_captured_output > 0
            && self.max_error_message > 0
            && !self.output_drain_timeout.is_zero()
            && !self.upload_idle_timeout.is_zero()
            && self.max_workload_receipts > 0
            && !self.input_retry_timeout.is_zero()
            && self.max_unpack_entries > 0
            && self.max_unpack_bytes > 0
            && self.max_unpack_path_bytes > 0
    }
}

fn default_background_result_max_bytes() -> usize {
    super::rpc::messages::default_background_result_max_bytes() as usize
}

fn default_background_result_retention() -> Duration {
    Duration::from_millis(u64::from(
        super::rpc::messages::default_background_result_retention_ms(),
    ))
}
