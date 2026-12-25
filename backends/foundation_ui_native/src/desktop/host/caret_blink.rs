//! Manage caret blink timing and visibility for focused desktop text inputs.

use std::time::{Duration, Instant};

use gpui::{px, Context, Pixels, Task, Window};

/// Configuration for desktop text input caret size and blink timing.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct CaretBlinkConfig {
    /// Half-period for caret visibility toggles.
    ///
    /// Uses the 500 millisecond default from GPUI Kit.
    pub(super) interval: Duration,
    /// Caret width in logical pixels before device-pixel snapping.
    ///
    /// Uses the 1.0 pixel width from GPUI Kit.
    pub(super) width: Pixels,
}

impl Default for CaretBlinkConfig {
    fn default() -> Self {
        Self {
            interval: Duration::from_millis(500),
            width: px(1.0),
        }
    }
}

/// Tracks the active focused text field and its caret blink timer.
pub(super) struct CaretBlink {
    config: CaretBlinkConfig,
    focused_node: Option<u32>,
    phase_start: Option<Instant>,
    next_deadline: Option<Instant>,
    visible: bool,
    epoch: u64,
    task: Task<()>,
}

impl Default for CaretBlink {
    fn default() -> Self {
        Self {
            config: CaretBlinkConfig::default(),
            focused_node: None,
            phase_start: None,
            next_deadline: None,
            visible: false,
            epoch: 0,
            task: Task::ready(()),
        }
    }
}

impl CaretBlink {
    /// Synchronize blink state with the focused text input for the current frame.
    pub(super) fn sync(
        &mut self,
        focused_node: Option<u32>,
        window: &Window,
        cx: &mut Context<super::Surface>,
    ) {
        let Some(node_id) = focused_node else {
            self.stop();
            return;
        };
        let now = cx.background_executor().now();
        let reduce_motion = cx.reduce_motion();
        let active = window.is_window_active();
        if self.focused_node != Some(node_id) {
            self.focused_node = Some(node_id);
            self.phase_start = Some(now);
            self.visible = true;
            if active {
                self.schedule(now, reduce_motion, window, cx);
            } else {
                self.cancel_timer();
            }
            return;
        }
        self.visible = self.visible_at(now, reduce_motion || !active);
        if reduce_motion || !active || self.config.interval.is_zero() {
            if self.next_deadline.is_some() {
                self.cancel_timer();
            }
        } else if self.next_deadline.is_none_or(|deadline| now >= deadline) {
            self.schedule(now, false, window, cx);
        }
    }

    /// Reset the caret to visible immediately after an edit, click, or cursor move.
    pub(super) fn reset_for(
        &mut self,
        node_id: u32,
        window: &Window,
        cx: &mut Context<super::Surface>,
    ) {
        let now = cx.background_executor().now();
        self.focused_node = Some(node_id);
        self.phase_start = Some(now);
        self.visible = true;
        if window.is_window_active() {
            self.schedule(now, cx.reduce_motion(), window, cx);
        } else {
            self.cancel_timer();
        }
        cx.notify();
    }

    /// Preserve the active blink timer when an incremental update replaces a focused node.
    pub(super) fn remap_node(&mut self, old_id: u32, new_id: u32) {
        if self.focused_node == Some(old_id) {
            self.focused_node = Some(new_id);
        }
    }

    /// Return whether the caret for `node_id` paints in the current frame.
    pub(super) fn is_visible(&self, node_id: u32, reduce_motion: bool, now: Instant) -> bool {
        self.focused_node == Some(node_id) && self.visible_at(now, reduce_motion)
    }

    /// Return the configured caret width in logical pixels.
    pub(super) const fn width(&self) -> Pixels {
        self.config.width
    }

    fn stop(&mut self) {
        if self.focused_node.is_none()
            && self.phase_start.is_none()
            && !self.visible
            && self.next_deadline.is_none()
        {
            return;
        }
        self.focused_node = None;
        self.phase_start = None;
        self.visible = false;
        self.cancel_timer();
    }

    fn cancel_timer(&mut self) {
        self.epoch = self.epoch.wrapping_add(1);
        self.next_deadline = None;
        self.task = Task::ready(());
    }

    fn visible_at(&self, now: Instant, reduce_motion: bool) -> bool {
        if self.focused_node.is_none() {
            return false;
        }
        if reduce_motion || self.config.interval.is_zero() {
            return true;
        }
        let Some(start) = self.phase_start else {
            return true;
        };
        let elapsed_ms = now.saturating_duration_since(start).as_millis();
        let interval_ms = self.config.interval.as_millis();
        (elapsed_ms / interval_ms).is_multiple_of(2)
    }

    fn remaining_delay(&self, now: Instant) -> Option<Duration> {
        let start = self.phase_start?;
        if self.config.interval.is_zero() {
            return None;
        }
        let interval_ns = self.config.interval.as_nanos();
        let into_phase = now.saturating_duration_since(start).as_nanos() % interval_ns;
        let remaining_ns = interval_ns - into_phase;
        let nanos = u64::try_from(remaining_ns).unwrap_or(u64::MAX).max(1);
        Some(Duration::from_nanos(nanos))
    }

    fn schedule(
        &mut self,
        now: Instant,
        reduce_motion: bool,
        window: &Window,
        cx: &mut Context<super::Surface>,
    ) {
        self.cancel_timer();
        if reduce_motion || self.focused_node.is_none() {
            return;
        }
        let Some(delay) = self.remaining_delay(now) else {
            return;
        };
        let Some(deadline) = now.checked_add(delay) else {
            return;
        };
        self.next_deadline = Some(deadline);
        let epoch = self.epoch;
        let timer = cx.background_executor().timer(delay);
        self.task = cx.spawn_in(window, async move |surface, cx| {
            timer.await;
            let _closed = surface.update_in(cx, |surface, window, cx| {
                if surface.is_mounted() {
                    surface.caret_blink.on_timer(epoch, window, cx);
                } else {
                    surface.caret_blink.stop();
                }
            });
        });
    }

    fn on_timer(&mut self, epoch: u64, window: &Window, cx: &mut Context<super::Surface>) {
        if epoch != self.epoch || self.focused_node.is_none() {
            return;
        }
        if !window.is_window_active() {
            self.cancel_timer();
            return;
        }
        let reduce_motion = cx.reduce_motion();
        let now = cx.background_executor().now();
        self.visible = self.visible_at(now, reduce_motion);
        self.schedule(now, reduce_motion, window, cx);
        cx.notify();
    }
}
