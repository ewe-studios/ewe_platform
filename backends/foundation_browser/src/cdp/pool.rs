//! Single-occupancy Chromium process pool with strict isolation guards.
//!
//! Each pooled Chromium process serves at most one active `BrowserContext` at a
//! time. This eliminates WebSocket head-of-line blocking, focus races, and
//! cross-test state bleed while cutting repeated browser cold starts.

use std::collections::VecDeque;
use std::path::PathBuf;
use std::sync::{Condvar, Mutex, OnceLock};
use std::time::Duration;

use foundation_context::Ctx;
use serde_json::{json, Value};

use crate::backend::Backend;
use crate::browser::{connect_with_retry, Page};
use crate::cdp::backend::CdpBackend;
use crate::cdp::context::BrowserContextId;
use crate::cdp::launch::{resolve_browser, Browser, LaunchConfig};
use crate::controls::{BrowserClockMode, VirtualClockBridge};
use crate::error::{BrowserError, Result};
use crate::jsonrpc::{RpcEngine, RpcEngineConfig, WireProtocol};
use crate::pause::WaitConfig;
use crate::supervisor::BrowserProcess;

/// Configuration for [`PoolCore`] and [`ChromiumPool`].
///
/// All limits are explicit fields with conservative defaults (owner rule 8).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BrowserPoolConfig {
    /// Maximum number of concurrent Chromium processes managed by this pool. Default: 2.
    pub max_pooled_browsers: usize,
    /// Recycle a pooled Chromium process after this many contexts. Default: 50.
    pub max_contexts_per_browser: u64,
    /// Maximum wait time when all pool slots are busy. Default: 30 s.
    pub acquire_timeout: Duration,
    /// Maximum time allowed for graceful `Target.disposeBrowserContext`. Default: 5 s.
    pub dispose_timeout: Duration,
}

impl Default for BrowserPoolConfig {
    fn default() -> Self {
        Self {
            max_pooled_browsers: 2,
            max_contexts_per_browser: 50,
            acquire_timeout: Duration::from_secs(30),
            dispose_timeout: Duration::from_secs(5),
        }
    }
}

impl BrowserPoolConfig {
    /// Set the maximum number of concurrent pooled Chromium processes.
    #[must_use]
    pub const fn with_max_pooled_browsers(mut self, max: usize) -> Self {
        self.max_pooled_browsers = max;
        self
    }

    /// Set the context recycle threshold per pooled Chromium process.
    #[must_use]
    pub const fn with_max_contexts_per_browser(mut self, max: u64) -> Self {
        self.max_contexts_per_browser = max;
        self
    }

    /// Set the maximum wait time for a busy pool slot.
    #[must_use]
    pub const fn with_acquire_timeout(mut self, timeout: Duration) -> Self {
        self.acquire_timeout = timeout;
        self
    }

    /// Set the timeout for `Target.disposeBrowserContext`.
    #[must_use]
    pub const fn with_dispose_timeout(mut self, timeout: Duration) -> Self {
        self.dispose_timeout = timeout;
        self
    }

    /// Validate that every configured limit is strictly positive.
    ///
    /// # Errors
    /// Returns [`BrowserError::Launch`] when any limit is zero.
    pub fn validate(&self) -> Result<()> {
        if self.max_pooled_browsers == 0 {
            return Err(BrowserError::Launch(
                "BrowserPoolConfig.max_pooled_browsers must be greater than zero".into(),
            ));
        }
        if self.max_contexts_per_browser == 0 {
            return Err(BrowserError::Launch(
                "BrowserPoolConfig.max_contexts_per_browser must be greater than zero".into(),
            ));
        }
        Ok(())
    }
}

/// Strict pool key: processes with different launch parameters never share a slot.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct PoolKey {
    /// Browser engine kind.
    pub browser: Browser,
    /// Headless flag.
    pub headless: bool,
    /// Resolved browser executable path.
    pub binary_path: PathBuf,
    /// Normalized extra command-line arguments.
    pub normalized_extra_args: Vec<String>,
}

impl PoolKey {
    /// Construct a strict pool key with trimmed, deduplicated extra arguments.
    #[must_use]
    pub fn new(
        browser: Browser,
        headless: bool,
        binary_path: PathBuf,
        extra_args: &[String],
    ) -> Self {
        let mut normalized = Vec::with_capacity(extra_args.len());
        for arg in extra_args {
            let trimmed = arg.trim();
            if !trimmed.is_empty() && !normalized.iter().any(|existing| existing == trimmed) {
                normalized.push(trimmed.to_string());
            }
        }
        Self {
            browser,
            headless,
            binary_path,
            normalized_extra_args: normalized,
        }
    }

    /// Build a pool key from a [`LaunchConfig`] and resolved binary path.
    #[must_use]
    pub fn from_launch_config(config: &LaunchConfig, binary_path: PathBuf) -> Self {
        let args: Vec<String> = config
            .extra_args
            .iter()
            .map(|arg| arg.as_ref().to_string())
            .collect();
        Self::new(config.browser, config.headless, binary_path, &args)
    }
}

/// Backend contract for a single-occupancy pooled browser process.
pub trait PooledBrowserBackend: Send + 'static {
    /// Allocate a fresh isolated `BrowserContext`.
    ///
    /// # Errors
    /// Returns a protocol or connection error when the browser is dead or rejects the command.
    fn create_browser_context(&self) -> Result<BrowserContextId>;

    /// Dispose the isolated `BrowserContext` within `timeout`.
    ///
    /// # Errors
    /// Returns a protocol, timeout, or connection error if disposal fails.
    fn dispose_browser_context(&self, id: &BrowserContextId, timeout: Duration) -> Result<()>;

    /// Return whether the underlying browser connection is still alive.
    fn is_alive(&self) -> bool;
}

/// Factory that launches fresh browser backends for [`PoolCore`].
pub trait PooledBrowserFactory: Send + Sync + 'static {
    /// Concrete backend type managed by the pool.
    type Backend: PooledBrowserBackend;

    /// Launch a fresh browser process for `key`.
    ///
    /// # Errors
    /// Returns a launch or connection error.
    fn launch(&self, key: &PoolKey, ctx: &Ctx) -> Result<Self::Backend>;
}

struct PooledSlot<B> {
    key: PoolKey,
    backend: B,
    contexts_served: u64,
}

struct PoolState<B> {
    idle: VecDeque<PooledSlot<B>>,
    active: usize,
}

/// Generic single-occupancy pool enforcing caps, key isolation, recycling, and crash eviction.
pub struct PoolCore<F: PooledBrowserFactory> {
    factory: F,
    config: BrowserPoolConfig,
    state: Mutex<PoolState<F::Backend>>,
    available: Condvar,
}

impl<F: PooledBrowserFactory> PoolCore<F> {
    /// Create a new single-occupancy pool with `config`.
    ///
    /// # Errors
    /// Returns [`BrowserError::Launch`] when `config` is invalid.
    pub fn new(factory: F, config: BrowserPoolConfig) -> Result<Self> {
        config.validate()?;
        Ok(Self {
            factory,
            config,
            state: Mutex::new(PoolState {
                idle: VecDeque::new(),
                active: 0,
            }),
            available: Condvar::new(),
        })
    }

    /// Return the pool configuration.
    #[must_use]
    pub const fn config(&self) -> &BrowserPoolConfig {
        &self.config
    }

    /// Return the number of currently idle browsers in the pool.
    #[must_use]
    pub fn idle_count(&self) -> usize {
        self.state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .idle
            .len()
    }

    /// Acquire a single-occupancy lease for `key` with an isolated `BrowserContext`.
    ///
    /// If a reused idle process fails `Target.createBrowserContext`, this method
    /// evicts that process and relaunches once.
    ///
    /// # Errors
    /// Returns [`BrowserError::PoolExhausted`] if all slots remain busy until
    /// `acquire_timeout`, or a launch/protocol error.
    pub fn acquire<'p>(&'p self, key: &PoolKey, ctx: &Ctx) -> Result<PoolLease<'p, F>> {
        let mut slot = self.checkout_slot(key, ctx)?;
        match slot.backend.create_browser_context() {
            Ok(context_id) => {
                slot.contexts_served = slot.contexts_served.saturating_add(1);
                Ok(PoolLease {
                    pool: self,
                    slot: Some(slot),
                    context_id,
                    evict_on_drop: false,
                })
            }
            Err(first_err) => {
                tracing::warn!(%first_err, "Pooled browser failed createBrowserContext; evicting and relaunching once");
                drop(slot);
                let fresh_backend = match self.factory.launch(key, ctx) {
                    Ok(backend) => backend,
                    Err(launch_err) => {
                        self.release_active_slot();
                        return Err(launch_err);
                    }
                };
                match fresh_backend.create_browser_context() {
                    Ok(context_id) => Ok(PoolLease {
                        pool: self,
                        slot: Some(PooledSlot {
                            key: key.clone(),
                            backend: fresh_backend,
                            contexts_served: 1,
                        }),
                        context_id,
                        evict_on_drop: false,
                    }),
                    Err(second_err) => {
                        drop(fresh_backend);
                        self.release_active_slot();
                        Err(second_err)
                    }
                }
            }
        }
    }

    /// Terminate and drop all currently idle pooled browsers.
    pub fn drain(&self) {
        let drained: Vec<PooledSlot<F::Backend>> = {
            let mut guard = self
                .state
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            guard.idle.drain(..).collect()
        };
        drop(drained);
        self.available.notify_all();
    }

    fn checkout_slot(&self, key: &PoolKey, ctx: &Ctx) -> Result<PooledSlot<F::Backend>> {
        let clock = ctx.clock();
        let start = clock.now();
        let mut guard = self
            .state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);

        loop {
            // 1. Prefer an idle slot with an exact PoolKey match.
            if let Some(pos) = guard.idle.iter().position(|slot| &slot.key == key) {
                let slot = guard.idle.remove(pos).expect("position verified");
                if slot.backend.is_alive()
                    && slot.contexts_served < self.config.max_contexts_per_browser
                {
                    guard.active += 1;
                    return Ok(slot);
                }
                // Dead or over-limit slot: drop it outside lock? Dropping here is quick.
                drop(slot);
                continue;
            }

            // 2. If total (active + idle) is below cap, reserve an active slot and launch.
            if guard.active + guard.idle.len() < self.config.max_pooled_browsers {
                guard.active += 1;
                drop(guard);
                return match self.factory.launch(key, ctx) {
                    Ok(backend) => Ok(PooledSlot {
                        key: key.clone(),
                        backend,
                        contexts_served: 0,
                    }),
                    Err(error) => {
                        self.release_active_slot();
                        Err(error)
                    }
                };
            }

            // 3. If an idle slot with a different key exists, evict the oldest idle slot
            //    so the cap is respected and launch for the requested key.
            if let Some(evicted) = guard.idle.pop_front() {
                guard.active += 1;
                drop(guard);
                drop(evicted);
                return match self.factory.launch(key, ctx) {
                    Ok(backend) => Ok(PooledSlot {
                        key: key.clone(),
                        backend,
                        contexts_served: 0,
                    }),
                    Err(error) => {
                        self.release_active_slot();
                        Err(error)
                    }
                };
            }

            // 4. All max_pooled_browsers slots are actively leased. Wait using ctx.clock().
            let elapsed = clock.now().saturating_duration_since(start);
            if elapsed >= self.config.acquire_timeout {
                return Err(BrowserError::PoolExhausted {
                    max_browsers: self.config.max_pooled_browsers,
                    after_ms: u64::try_from(self.config.acquire_timeout.as_millis())
                        .unwrap_or(u64::MAX),
                });
            }
            let remaining = self.config.acquire_timeout.saturating_sub(elapsed);
            let wait_slice = remaining.min(Duration::from_millis(5));
            let (next_guard, _) = self
                .available
                .wait_timeout(guard, wait_slice)
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            guard = next_guard;
        }
    }

    fn release_active_slot(&self) {
        let mut guard = self
            .state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        guard.active = guard.active.saturating_sub(1);
        self.available.notify_one();
    }

    fn return_slot(&self, slot: PooledSlot<F::Backend>, evict: bool) {
        let keep = !evict
            && slot.backend.is_alive()
            && slot.contexts_served < self.config.max_contexts_per_browser;
        let mut guard = self
            .state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        guard.active = guard.active.saturating_sub(1);
        if keep {
            guard.idle.push_back(slot);
        } else {
            drop(guard);
            drop(slot);
            self.available.notify_one();
            return;
        }
        drop(guard);
        self.available.notify_one();
    }
}

/// An exclusive lease on one pooled browser and its isolated `BrowserContext`.
pub struct PoolLease<'p, F: PooledBrowserFactory> {
    pool: &'p PoolCore<F>,
    slot: Option<PooledSlot<F::Backend>>,
    context_id: BrowserContextId,
    evict_on_drop: bool,
}

impl<F: PooledBrowserFactory> PoolLease<'_, F> {
    /// Access the underlying leased browser backend.
    ///
    /// # Panics
    /// Never panics while the lease is alive; the slot is only taken inside `Drop`.
    #[must_use]
    pub fn backend(&self) -> &F::Backend {
        &self
            .slot
            .as_ref()
            .expect("slot present while leased")
            .backend
    }

    /// Return the isolated `BrowserContextId` assigned to this lease.
    #[must_use]
    pub fn context_id(&self) -> &BrowserContextId {
        &self.context_id
    }

    /// Mark this browser for eviction when the lease drops.
    pub fn mark_evict(&mut self) {
        self.evict_on_drop = true;
    }
}

impl<F: PooledBrowserFactory> Drop for PoolLease<'_, F> {
    fn drop(&mut self) {
        let Some(slot) = self.slot.take() else {
            return;
        };
        let dispose_failed = slot
            .backend
            .dispose_browser_context(&self.context_id, self.pool.config.dispose_timeout)
            .is_err();
        let evict = self.evict_on_drop || dispose_failed || std::thread::panicking();
        self.pool.return_slot(slot, evict);
    }
}

/// A live Chromium process + CDP [`RpcEngine`] managed by [`ChromiumPool`].
///
/// Field drop order closes `engine` before reaping `process`.
pub struct RealChromiumBackend {
    engine: RpcEngine,
    _process: BrowserProcess,
}

impl RealChromiumBackend {
    fn launch_from_config(config: &LaunchConfig, ctx: &Ctx) -> Result<Self> {
        let process = BrowserProcess::launch(config, ctx)?;
        let engine = connect_with_retry(
            process.ws_url(),
            Browser::Chromium,
            &config.wait,
            ctx,
            &config.engine,
        )?;
        Ok(Self {
            engine,
            _process: process,
        })
    }

    /// Access the underlying CDP [`RpcEngine`].
    #[must_use]
    pub fn engine(&self) -> &RpcEngine {
        &self.engine
    }
}

impl PooledBrowserBackend for RealChromiumBackend {
    fn create_browser_context(&self) -> Result<BrowserContextId> {
        let created = self
            .engine
            .call("Target.createBrowserContext", json!({}), None)?;
        let id = created
            .get("browserContextId")
            .and_then(Value::as_str)
            .ok_or_else(|| BrowserError::Protocol {
                code: 0,
                message: "Target.createBrowserContext returned no browserContextId".into(),
            })?;
        Ok(BrowserContextId::new(id))
    }

    fn dispose_browser_context(&self, id: &BrowserContextId, timeout: Duration) -> Result<()> {
        self.engine.call_with_timeout(
            "Target.disposeBrowserContext",
            &json!({ "browserContextId": id.as_str() }),
            None,
            timeout,
        )?;
        Ok(())
    }

    fn is_alive(&self) -> bool {
        self.engine.closed_reason().is_none()
    }
}

/// Factory that launches real headless Chromium instances for [`ChromiumPool`].
#[derive(Default)]
pub struct RealChromiumFactory {
    wait: WaitConfig,
    engine: RpcEngineConfig,
}

impl PooledBrowserFactory for RealChromiumFactory {
    type Backend = RealChromiumBackend;

    fn launch(&self, key: &PoolKey, ctx: &Ctx) -> Result<Self::Backend> {
        let mut config = LaunchConfig::chromium()
            .headless(key.headless)
            .wait(self.wait)
            .engine(self.engine);
        for arg in &key.normalized_extra_args {
            config.extra_args.push(arg.clone().into());
        }
        RealChromiumBackend::launch_from_config(&config, ctx)
    }
}

/// Process-wide global [`ChromiumPool`] with automatic `atexit` drain on Unix.
static GLOBAL_POOL: OnceLock<ChromiumPool> = OnceLock::new();

#[cfg(unix)]
extern "C" fn drain_global_pool_at_exit() {
    if let Some(pool) = GLOBAL_POOL.get() {
        pool.drain();
    }
}

#[cfg(unix)]
extern "C" {
    fn atexit(cb: extern "C" fn()) -> std::ffi::c_int;
}

/// Single-occupancy Chromium pool with mandatory `fresh_process()` opt-out rules.
pub struct ChromiumPool {
    core: PoolCore<RealChromiumFactory>,
}

impl ChromiumPool {
    /// Create a dedicated Chromium pool with `config`.
    ///
    /// # Errors
    /// Returns [`BrowserError::Launch`] when `config` is invalid.
    pub fn new(config: BrowserPoolConfig) -> Result<Self> {
        Ok(Self {
            core: PoolCore::new(RealChromiumFactory::default(), config)?,
        })
    }

    /// Access the process-wide shared Chromium pool with default conservative limits.
    ///
    /// Registers a Unix `atexit` hook so all idle Chromium processes and temp
    /// profiles are cleaned up when the test binary exits.
    ///
    /// # Panics
    /// Never panics because [`BrowserPoolConfig::default`] is always valid.
    #[must_use]
    pub fn global() -> &'static Self {
        GLOBAL_POOL.get_or_init(|| {
            #[cfg(unix)]
            {
                // SAFETY: `drain_global_pool_at_exit` is a valid `extern "C"` function pointer
                // with static lifetime that only accesses the initialized `GLOBAL_POOL`.
                unsafe {
                    let _ = atexit(drain_global_pool_at_exit);
                }
            }
            Self::new(BrowserPoolConfig::default())
                .expect("default BrowserPoolConfig is always valid")
        })
    }

    /// Return the number of idle Chromium processes currently held in the pool.
    #[must_use]
    pub fn idle_count(&self) -> usize {
        self.core.idle_count()
    }

    /// Terminate and drop all idle Chromium processes in this pool.
    pub fn drain(&self) {
        self.core.drain();
    }

    /// Acquire a single-occupancy Chromium lease.
    ///
    /// When [`LaunchConfig::requires_fresh_process`] returns `Some(_)`, this
    /// method bypasses the pool and launches a dedicated Chromium process that
    /// exits when the lease drops.
    ///
    /// # Errors
    /// Returns launch, connection, protocol, or [`BrowserError::PoolExhausted`] errors.
    #[expect(
        clippy::needless_pass_by_value,
        reason = "matches BrowserDriver::launch public API taking LaunchConfig by value"
    )]
    pub fn acquire(&self, config: LaunchConfig) -> Result<ChromiumLease<'_>> {
        let ctx = config.ctx.clone().ok_or_else(|| {
            BrowserError::Launch("LaunchConfig has no Ctx: call .ctx(ctx) before acquire".into())
        })?;
        let navigate_timeout = config.navigate_timeout;
        let clock_mode = config.clock_mode;

        if let Some(reason) = config.requires_fresh_process() {
            tracing::debug!(reason, "Bypassing Chromium pool for fresh process");
            let backend = RealChromiumBackend::launch_from_config(&config, &ctx)?;
            return Ok(ChromiumLease {
                inner: LeaseInner::Fresh(backend),
                ctx,
                navigate_timeout,
                clock_mode,
            });
        }

        let binary_path = resolve_browser(&config)?;
        let key = PoolKey::from_launch_config(&config, binary_path);
        let lease = self.core.acquire(&key, &ctx)?;
        Ok(ChromiumLease {
            inner: LeaseInner::Pooled(lease),
            ctx,
            navigate_timeout,
            clock_mode,
        })
    }
}

enum LeaseInner<'p> {
    Pooled(PoolLease<'p, RealChromiumFactory>),
    Fresh(RealChromiumBackend),
}

/// An exclusive lease on either a pooled Chromium `BrowserContext` or a fresh Chromium process.
pub struct ChromiumLease<'p> {
    inner: LeaseInner<'p>,
    ctx: Ctx,
    navigate_timeout: Duration,
    clock_mode: BrowserClockMode,
}

impl ChromiumLease<'_> {
    /// Open a new page inside this lease's isolated `BrowserContext`.
    ///
    /// When [`BrowserClockMode::Virtual`] is configured on `LaunchConfig`,
    /// this installs the virtual clock init script automatically on the page.
    ///
    /// # Errors
    /// Returns a CDP protocol error when target creation or setup fails.
    pub fn new_page(&self) -> Result<Page<'_>> {
        let backend: Box<dyn Backend + '_> = match &self.inner {
            LeaseInner::Pooled(lease) => Box::new(CdpBackend::attach_in_context(
                lease.backend().engine(),
                &self.ctx,
                self.navigate_timeout,
                lease.context_id().clone(),
            )?),
            LeaseInner::Fresh(fresh) => Box::new(CdpBackend::attach(
                fresh.engine(),
                &self.ctx,
                self.navigate_timeout,
            )?),
        };
        let page = Page::from_backend(backend, &self.ctx);
        if let BrowserClockMode::Virtual(clock_cfg) = self.clock_mode {
            let _ = VirtualClockBridge::install(&page, &self.ctx, clock_cfg)?;
        }
        Ok(page)
    }

    /// Return the isolated `BrowserContextId` when backed by a pooled Chromium process.
    #[must_use]
    pub fn context_id(&self) -> Option<&BrowserContextId> {
        match &self.inner {
            LeaseInner::Pooled(lease) => Some(lease.context_id()),
            LeaseInner::Fresh(_) => None,
        }
    }
}
