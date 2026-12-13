//! Control asynchronous operations in a browser test.

use std::{ops::RangeInclusive, time::Duration};

use serde_json::json;

use crate::{Page, Result};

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
