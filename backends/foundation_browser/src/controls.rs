//! Control asynchronous operations in a browser test.

use std::{ops::RangeInclusive, time::Duration};

use foundation_compact::time::unix_millis;
use foundation_compact::Instant;
use foundation_context::Ctx;
use serde_json::json;

use crate::{BrowserError, Page, Result};

/// A selected file read that the test can hold and release.
pub struct DeferredFileRead<'page> {
    page: &'page Page<'page>,
}

impl<'page> DeferredFileRead<'page> {
    pub(crate) fn install(page: &'page Page<'page>, name: &str) -> Result<Self> {
        let name = json!(name);
        page.eval(&format!(
            r"(name => {{
                if (globalThis.__foundationFileRead) throw new Error('A file read is already held');
                const open = File.prototype.stream;
                const started = Promise.withResolvers();
                const ready = Promise.withResolvers();
                File.prototype.stream = function () {{
                    const stream = open.call(this);
                    if (this.name !== name) return stream;
                    File.prototype.stream = open;
                    return stream.pipeThrough(new TransformStream({{
                        async transform(chunk, controller) {{
                            started.resolve();
                            await ready.promise;
                            controller.enqueue(chunk);
                        }},
                    }}));
                }};
                globalThis.__foundationFileRead = {{
                    started: started.promise,
                    release() {{
                        File.prototype.stream = open;
                        ready.resolve();
                        delete globalThis.__foundationFileRead;
                    }},
                }};
            }})({name})"
        ))?;
        Ok(Self { page })
    }

    /// Wait for the first chunk from the selected file.
    ///
    /// # Errors
    /// The browser fails to report the read or the command times out.
    pub fn wait_until_started(&self) -> Result<()> {
        self.page.eval("globalThis.__foundationFileRead.started")?;
        Ok(())
    }

    /// Let the browser read the rest of the file.
    ///
    /// # Errors
    /// The browser fails to release the held read.
    pub fn release(self) -> Result<()> {
        self.page
            .eval("globalThis.__foundationFileRead.release()")?;
        Ok(())
    }
}

/// A clock for chosen elapsed-time timers in a test document.
pub struct TimerControl<'page> {
    page: &'page Page<'page>,
}

impl<'page> TimerControl<'page> {
    pub(crate) fn install(
        page: &'page Page<'page>,
        delays: RangeInclusive<Duration>,
    ) -> Result<Self> {
        let bounds = json!([delays.start().as_millis(), delays.end().as_millis()]);
        page.add_init_script(&format!(
            r"(([minimum, maximum]) => {{
                const now = performance.now.bind(performance);
                const set = window.setTimeout.bind(window);
                const cancel = window.clearTimeout.bind(window);
                const waiting = new Map();
                let id = -1;
                let offset = 0;
                const elapsed = () => now() + offset;
                Object.defineProperty(performance, 'now', {{ value: elapsed }});
                window.setTimeout = (callback, delay, ...args) => {{
                    const milliseconds = Number(delay);
                    if (milliseconds < minimum || milliseconds > maximum ||
                        !Number.isFinite(milliseconds) || typeof callback !== 'function') {{
                        return set(callback, delay, ...args);
                    }}
                    const token = id--;
                    waiting.set(token, {{
                        due: offset + milliseconds,
                        run: () => callback.apply(window, args),
                    }});
                    return token;
                }};
                window.clearTimeout = (token) => {{
                    if (!waiting.delete(token)) cancel(token);
                }};
                globalThis.__foundationTestTimer = milliseconds => {{
                    offset += milliseconds;
                    const due = offset;
                    const ready = Array.from(waiting).filter(([, timer]) => timer.due <= due);
                    ready.sort(([, a], [, b]) => a.due - b.due);
                    for (const [token, timer] of ready) {{
                        if (waiting.delete(token)) timer.run();
                    }}
                    return ready.length;
                }};
            }})({bounds})"
        ))?;
        Ok(Self { page })
    }

    /// Advance elapsed time and return the number of timers due at that time.
    ///
    /// # Errors
    /// The browser fails to advance the test clock.
    pub fn advance(&self, amount: Duration) -> Result<usize> {
        Ok(serde_json::from_value(self.page.eval(&format!(
            "globalThis.__foundationTestTimer({})",
            amount.as_millis()
        ))?)?)
    }
}

/// Selects whether a browser page uses the native clock or an injected virtual clock.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BrowserClockMode {
    /// Use the real browser `Date`, `performance.now`, `setTimeout`, and `setInterval` (default).
    #[default]
    Real,
    /// Override browser timers and clocks with [`VirtualClockBridge`] backed by `foundation_context::Clock`.
    Virtual(VirtualClockConfig),
}

/// Configuration for [`VirtualClockBridge`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct VirtualClockConfig {
    /// Maximum deadline-pumping rounds allowed in [`VirtualClockBridge::settle`]. Default: 16.
    pub max_settle_rounds: usize,
}

impl Default for VirtualClockConfig {
    fn default() -> Self {
        Self {
            max_settle_rounds: 16,
        }
    }
}

impl VirtualClockConfig {
    /// Create a virtual clock configuration with default limits.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            max_settle_rounds: 16,
        }
    }

    /// Set the maximum number of settle rounds.
    #[must_use]
    pub const fn with_max_settle_rounds(mut self, rounds: usize) -> Self {
        self.max_settle_rounds = rounds;
        self
    }

    /// Validate that every configured limit is strictly positive.
    ///
    /// # Errors
    /// Returns [`BrowserError::Protocol`] when `max_settle_rounds` is zero.
    pub fn validate(&self) -> Result<()> {
        if self.max_settle_rounds == 0 {
            return Err(BrowserError::Protocol {
                code: 0,
                message: "VirtualClockConfig.max_settle_rounds must be greater than zero".into(),
            });
        }
        Ok(())
    }
}

/// Deterministic browser clock bridge driven by an injected `foundation_context::Clock`.
///
/// Installs an initialization script via `Page.addScriptToEvaluateOnNewDocument`
/// that overrides `Date`, `performance.now`, `setTimeout`, `clearTimeout`,
/// `setInterval`, and `clearInterval`.
pub struct VirtualClockBridge<'page> {
    page: &'page Page<'page>,
    ctx: &'page Ctx,
    mono_origin: Instant,
    config: VirtualClockConfig,
}

impl<'page> VirtualClockBridge<'page> {
    /// Install the virtual clock bridge on `page`, seeded from `ctx.clock()`.
    ///
    /// # Errors
    /// Returns a validation or protocol error when installation fails.
    pub fn install(
        page: &'page Page<'page>,
        ctx: &'page Ctx,
        config: VirtualClockConfig,
    ) -> Result<Self> {
        config.validate()?;
        let wall_ms = unix_millis(ctx.clock().wall_now());
        let mono_origin = ctx.clock().now();
        let script = virtual_clock_init_script(wall_ms);
        page.add_init_script(&script)?;
        // Also install into the current document if a page is already loaded.
        let _ = page.eval(&script);
        Ok(Self {
            page,
            ctx,
            mono_origin,
            config,
        })
    }

    /// Synchronize browser time with the current `ctx.clock()` and fire due timers.
    ///
    /// Returns the number of timer callbacks executed.
    ///
    /// # Errors
    /// Returns a protocol error if evaluation fails.
    pub fn sync(&self) -> Result<usize> {
        let wall_ms = unix_millis(self.ctx.clock().wall_now());
        let mono_ms = self
            .ctx
            .clock()
            .now()
            .saturating_duration_since(self.mono_origin)
            .as_millis();
        let value = self.page.eval(&format!(
            "globalThis.__foundationVirtualClock.setTime({wall_ms}, {mono_ms})"
        ))?;
        Ok(serde_json::from_value(value)?)
    }

    /// Advance the virtual browser clock by `delta` and fire due timers.
    ///
    /// # Errors
    /// Returns a protocol error if evaluation fails.
    pub fn advance(&self, delta: Duration) -> Result<usize> {
        let value = self.page.eval(&format!(
            "globalThis.__foundationVirtualClock.advance({})",
            delta.as_millis()
        ))?;
        Ok(serde_json::from_value(value)?)
    }

    /// Pump pending timer deadlines up to `config.max_settle_rounds` without real sleeps.
    ///
    /// # Errors
    /// Returns a protocol error if evaluation fails.
    pub fn settle(&self) -> Result<usize> {
        let value = self.page.eval(&format!(
            "globalThis.__foundationVirtualClock.settle({})",
            self.config.max_settle_rounds
        ))?;
        Ok(serde_json::from_value(value)?)
    }

    /// Return the number of currently scheduled virtual timers.
    ///
    /// # Errors
    /// Returns a protocol error if evaluation fails.
    pub fn pending_timers(&self) -> Result<usize> {
        let value = self
            .page
            .eval("globalThis.__foundationVirtualClock.pendingCount()")?;
        Ok(serde_json::from_value(value)?)
    }
}

const VIRTUAL_CLOCK_SHIM_JS: &str = r"(initialWallMs => {
    if (globalThis.__foundationVirtualClock) {
        globalThis.__foundationVirtualClock.reset(initialWallMs);
        return;
    }
    const RealDate = globalThis.Date;
    let wallMs = Number(initialWallMs);
    let monoMs = 0;
    let nextId = 1;
    const timers = new Map();

    class VirtualDate extends RealDate {
        constructor(...args) {
            if (args.length === 0) {
                super(wallMs);
            } else {
                super(...args);
            }
        }
        static now() {
            return wallMs;
        }
    }
    globalThis.Date = VirtualDate;
    Object.defineProperty(globalThis.performance, 'now', {
        configurable: true,
        value: () => monoMs,
    });

    const schedule = (callback, delay, interval, args) => {
        const ms = Math.max(0, Number(delay) || 0);
        const id = nextId++;
        const fn = typeof callback === 'function'
            ? () => callback.apply(globalThis, args)
            : () => globalThis.eval(String(callback));
        timers.set(id, { due: monoMs + ms, interval, ms, run: fn });
        return id;
    };

    globalThis.setTimeout = (cb, delay, ...args) => schedule(cb, delay, false, args);
    globalThis.clearTimeout = (id) => { timers.delete(id); };
    globalThis.setInterval = (cb, delay, ...args) => schedule(cb, delay, true, args);
    globalThis.clearInterval = (id) => { timers.delete(id); };

    const pumpDue = () => {
        let fired = 0;
        for (;;) {
            let bestId = null;
            let best = null;
            for (const [id, entry] of timers.entries()) {
                if (entry.due <= monoMs && (best === null || entry.due < best.due || (entry.due === best.due && id < bestId))) {
                    bestId = id;
                    best = entry;
                }
            }
            if (best === null) break;
            if (best.interval) {
                best.due = monoMs + Math.max(1, best.ms);
            } else {
                timers.delete(bestId);
            }
            best.run();
            fired++;
        }
        return fired;
    };

    globalThis.__foundationVirtualClock = {
        reset(nextWall) {
            wallMs = Number(nextWall);
            monoMs = 0;
            timers.clear();
        },
        setTime(nextWall, nextMono) {
            wallMs = Number(nextWall);
            monoMs = Math.max(monoMs, Number(nextMono));
            return pumpDue();
        },
        advance(deltaMs) {
            const d = Math.max(0, Number(deltaMs) || 0);
            wallMs += d;
            monoMs += d;
            return pumpDue();
        },
        settle(maxRounds) {
            let total = 0;
            for (let r = 0; r < maxRounds; r++) {
                let nextDue = null;
                for (const entry of timers.values()) {
                    if (nextDue === null || entry.due < nextDue) nextDue = entry.due;
                }
                if (nextDue === null) break;
                const delta = Math.max(0, nextDue - monoMs);
                wallMs += delta;
                monoMs = nextDue;
                const fired = pumpDue();
                total += fired;
                if (fired === 0) break;
            }
            return total;
        },
        pendingCount() {
            return timers.size;
        },
        now() {
            return { wallMs, monoMs };
        },
    };
})";

fn virtual_clock_init_script(initial_wall_ms: i64) -> String {
    format!("{VIRTUAL_CLOCK_SHIM_JS}({initial_wall_ms})")
}
