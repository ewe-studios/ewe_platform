//! Shared desktop motion tokens, transitions, springs, and retained presence state.

use std::{
    cell::RefCell,
    collections::{BTreeMap, BTreeSet},
    time::{Duration, Instant},
};

use foundation_context::{Clock, MonotonicClock};
use gpui::{SpringConfig, SpringState};

use super::{DesktopDirection, DesktopNode};

const DEFAULT_SPRING_EPSILON: f32 = 0.001;
const PIXEL_SPRING_EPSILON: f32 = 0.1;

/// Timing curve that maps normalized linear progress to eased progress.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Easing {
    /// Identity curve with constant speed.
    Linear,
    /// Decelerating cubic curve (`1 - (1 - t)^3`).
    EaseOutCubic,
    /// Accelerating cubic curve (`t^3`).
    EaseInCubic,
    /// Symmetric accelerating and decelerating cubic curve.
    EaseInOutCubic,
    /// Cubic Bezier curve defined by control points `(x1, y1)` and `(x2, y2)`.
    CubicBezier(f32, f32, f32, f32),
}

impl Easing {
    /// Sample this easing curve at normalized time `t` in `[0.0, 1.0]`.
    #[must_use]
    pub(crate) fn sample(self, t: f32) -> f32 {
        let t = t.clamp(0.0, 1.0);
        if t <= 0.0 {
            return 0.0;
        }
        if t >= 1.0 {
            return 1.0;
        }
        match self {
            Self::Linear => t,
            Self::EaseOutCubic => 1.0 - (1.0 - t).powi(3),
            Self::EaseInCubic => t * t * t,
            Self::EaseInOutCubic => {
                if t < 0.5 {
                    4.0 * t * t * t
                } else {
                    1.0 - (-2.0 * t + 2.0).powi(3) / 2.0
                }
            }
            Self::CubicBezier(x1, y1, x2, y2) => sample_cubic_bezier(x1, y1, x2, y2, t),
        }
    }
}

fn cubic_component(p1: f32, p2: f32, u: f32) -> f32 {
    let inv = 1.0 - u;
    3.0 * inv * inv * u * p1 + 3.0 * inv * u * u * p2 + u * u * u
}

fn cubic_derivative(p1: f32, p2: f32, u: f32) -> f32 {
    let inv = 1.0 - u;
    3.0 * inv * inv * p1 + 6.0 * inv * u * (p2 - p1) + 3.0 * u * u * (1.0 - p2)
}

fn sample_cubic_bezier(x1: f32, y1: f32, x2: f32, y2: f32, x: f32) -> f32 {
    // Solve B_x(u) = x using Newton-Raphson iterations with bisection fallback.
    let mut u = x;
    for _ in 0..6 {
        let err = cubic_component(x1, x2, u) - x;
        if err.abs() < 1e-5 {
            return cubic_component(y1, y2, u);
        }
        let slope = cubic_derivative(x1, x2, u);
        if slope.abs() < 1e-6 {
            break;
        }
        u = (u - err / slope).clamp(0.0, 1.0);
    }
    let mut low = 0.0_f32;
    let mut high = 1.0_f32;
    u = x;
    for _ in 0..16 {
        let cur = cubic_component(x1, x2, u);
        if (cur - x).abs() < 1e-5 {
            break;
        }
        if cur < x {
            low = u;
        } else {
            high = u;
        }
        u = f32::midpoint(low, high);
    }
    cubic_component(y1, y2, u)
}

/// Physical spring configuration matching `gpui-kit`'s `Spring` policy.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct SpringPolicy {
    /// Approximate undamped period that sets the motion response speed.
    pub(crate) response: Duration,
    /// Damping ratio (`1.0` for critical damping without overshoot).
    pub(crate) damping: f32,
    /// Settling tolerance in the target's own units.
    pub(crate) epsilon: f32,
}

impl SpringPolicy {
    /// Create a spring policy with the given response, damping ratio, and tolerance.
    #[must_use]
    pub(crate) const fn new(response: Duration, damping: f32, epsilon: f32) -> Self {
        Self {
            response,
            damping,
            epsilon,
        }
    }

    fn step(self, state: SpringState, target: f32, dt: f32) -> (SpringState, bool) {
        if self.response.is_zero() {
            return (
                SpringState {
                    position: target,
                    velocity: 0.0,
                },
                true,
            );
        }
        let frequency = std::f32::consts::TAU / self.response.as_secs_f32();
        let config = SpringConfig::new(frequency * frequency, 2.0 * self.damping * frequency, 1.0);
        let stepped = config.step(state, target, dt);
        if config.is_settled(stepped, target, self.epsilon) {
            (
                SpringState {
                    position: target,
                    velocity: 0.0,
                },
                true,
            )
        } else {
            (stepped, false)
        }
    }
}

/// Semantic motion tokens shared across desktop host components.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct MotionTokens {
    /// Fast duration for micro-interactions (120 ms).
    pub(crate) duration_fast: Duration,
    /// Standard duration for control transitions (180 ms).
    pub(crate) duration_normal: Duration,
    /// Slow duration for larger layout or overlay moves (280 ms).
    pub(crate) duration_slow: Duration,
    /// Decelerating curve for entering surfaces.
    pub(crate) easing_enter: Easing,
    /// Accelerating curve for exiting surfaces.
    pub(crate) easing_exit: Easing,
    /// Asymmetric curve for spatial movement.
    pub(crate) easing_move: Easing,
    /// Critically damped control spring (180 ms, damping 1.0).
    pub(crate) spring_control: SpringPolicy,
    /// Spatial movement spring (280 ms, damping 0.85).
    pub(crate) spring_move: SpringPolicy,
}

impl Default for MotionTokens {
    fn default() -> Self {
        Self {
            duration_fast: Duration::from_millis(120),
            duration_normal: Duration::from_millis(180),
            duration_slow: Duration::from_millis(280),
            easing_enter: Easing::CubicBezier(0.16, 1.0, 0.3, 1.0),
            easing_exit: Easing::CubicBezier(0.4, 0.0, 1.0, 1.0),
            easing_move: Easing::CubicBezier(0.2, 0.0, 0.0, 1.0),
            spring_control: SpringPolicy::new(
                Duration::from_millis(180),
                1.0,
                DEFAULT_SPRING_EPSILON,
            ),
            spring_move: SpringPolicy::new(Duration::from_millis(280), 0.85, PIXEL_SPRING_EPSILON),
        }
    }
}

/// Lifecycle phase of a presence-tracked node.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum PresencePhase {
    /// The node is animating in from `0.0` toward `1.0`.
    Entering,
    /// The node is fully present at `1.0`.
    Present,
    /// The node is animating out from `1.0` toward `0.0` while retained.
    Exiting,
    /// The node is fully dismissed at `0.0`.
    Absent,
}

/// Current progress and phase for a presence-tracked node.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct PresenceSample {
    /// Lifecycle phase of the node.
    pub(crate) phase: PresencePhase,
    /// Normalized visibility progress in `[0.0, 1.0]`.
    pub(crate) progress: f32,
}

impl PresenceSample {
    const fn settled(present: bool) -> Self {
        Self {
            phase: if present {
                PresencePhase::Present
            } else {
                PresencePhase::Absent
            },
            progress: if present { 1.0 } else { 0.0 },
        }
    }

    const fn moving(present: bool, progress: f32) -> Self {
        Self {
            phase: if present {
                PresencePhase::Entering
            } else {
                PresencePhase::Exiting
            },
            progress,
        }
    }
}

#[derive(Clone, Copy)]
struct ScalarTransition {
    from: f32,
    reversing_adjusted_start: f32,
    target: f32,
    started_at: Instant,
    duration: Duration,
    reversing_factor: f32,
    easing: Easing,
    value: f32,
}

#[derive(Clone, Copy)]
struct ScalarSpring {
    state: SpringState,
    target: f32,
    updated_at: Instant,
}

#[derive(Clone)]
pub(crate) struct RetainedModal {
    pub(crate) node: DesktopNode,
    pub(crate) direction: DesktopDirection,
    pub(crate) progress: f32,
}

#[derive(Clone)]
struct PresenceEntry<T> {
    from: f32,
    target: f32,
    started_at: Instant,
    duration: Duration,
    reversing_factor: f32,
    enter_duration: Duration,
    exit_duration: Duration,
    enter_easing: Easing,
    exit_easing: Easing,
    active_easing: Easing,
    progress: f32,
    retained: Option<T>,
}

impl<T> PresenceEntry<T> {
    fn sample_progress(&self, now: Instant) -> (f32, bool) {
        if self.duration.is_zero() {
            return (self.target, true);
        }
        let elapsed = now.saturating_duration_since(self.started_at);
        if elapsed >= self.duration {
            return (self.target, true);
        }
        let t = elapsed.as_secs_f32() / self.duration.as_secs_f32();
        let eased = self.active_easing.sample(t);
        (self.from + (self.target - self.from) * eased, false)
    }

    fn update(
        &mut self,
        present: bool,
        now: Instant,
        reduce_motion: bool,
    ) -> (PresenceSample, bool) {
        let target = if present { 1.0 } else { 0.0 };
        let instant = reduce_motion
            || (present && self.enter_duration.is_zero())
            || (!present && self.exit_duration.is_zero());
        if instant {
            self.from = target;
            self.target = target;
            self.started_at = now;
            self.reversing_factor = 1.0;
            self.progress = target;
            return (PresenceSample::settled(present), false);
        }

        let (current, finished) = self.sample_progress(now);
        if (self.target - target).abs() > 1e-4 {
            let reversing = !finished && (target - self.from).abs() < 1e-4;
            let (base_duration, easing) = if present {
                (self.enter_duration, self.enter_easing)
            } else {
                (self.exit_duration, self.exit_easing)
            };
            let factor = if reversing {
                let raw_t = if self.duration.is_zero() {
                    1.0
                } else {
                    (now.saturating_duration_since(self.started_at).as_secs_f32()
                        / self.duration.as_secs_f32())
                    .clamp(0.0, 1.0)
                };
                (self.active_easing.sample(raw_t) * self.reversing_factor
                    + (1.0 - self.reversing_factor))
                    .abs()
                    .clamp(0.0, 1.0)
            } else {
                1.0
            };
            self.from = current;
            self.target = target;
            self.started_at = now;
            self.reversing_factor = factor;
            self.duration = base_duration.mul_f64(f64::from(factor));
            self.active_easing = easing;
            self.progress = current;
            let running = !self.duration.is_zero();
            return (
                if running {
                    PresenceSample::moving(present, current)
                } else {
                    PresenceSample::settled(present)
                },
                running,
            );
        }

        self.progress = current;
        if finished {
            (PresenceSample::settled(present), false)
        } else {
            (PresenceSample::moving(present, current), true)
        }
    }
}

struct MotionState {
    now: Instant,
    reduce_motion: bool,
    needs_frame: bool,
    has_rendered_frame: bool,
    tokens: MotionTokens,
    transitions: BTreeMap<String, ScalarTransition>,
    seen_transitions: BTreeSet<String>,
    springs: BTreeMap<String, ScalarSpring>,
    seen_springs: BTreeSet<String>,
    modal_presences: BTreeMap<String, PresenceEntry<(DesktopNode, DesktopDirection)>>,
    toast_presences: BTreeMap<String, PresenceEntry<DesktopNode>>,
}

impl Default for MotionState {
    fn default() -> Self {
        Self {
            now: MonotonicClock::default().now(),
            reduce_motion: false,
            needs_frame: false,
            has_rendered_frame: false,
            tokens: MotionTokens::default(),
            transitions: BTreeMap::new(),
            seen_transitions: BTreeSet::new(),
            springs: BTreeMap::new(),
            seen_springs: BTreeSet::new(),
            modal_presences: BTreeMap::new(),
            toast_presences: BTreeMap::new(),
        }
    }
}

/// Surface-owned motion runtime for transitions, springs, and retained presence.
#[derive(Default)]
pub(crate) struct MotionRuntime {
    state: RefCell<MotionState>,
}

impl MotionRuntime {
    /// Return the default semantic motion tokens.
    #[must_use]
    pub(crate) fn tokens(&self) -> MotionTokens {
        self.state.borrow().tokens
    }

    /// Return the frame timestamp captured by `begin_frame`.
    #[must_use]
    pub(crate) fn now(&self) -> Instant {
        self.state.borrow().now
    }

    /// Return whether reduced motion is active for this frame.
    #[must_use]
    pub(crate) fn reduce_motion(&self) -> bool {
        self.state.borrow().reduce_motion
    }

    /// Mark that another animation frame is required.
    pub(crate) fn request_frame(&self) {
        self.state.borrow_mut().needs_frame = true;
    }

    /// Start a new frame with the simulated or real clock and motion preference.
    pub(crate) fn begin_frame(&self, now: Instant, reduce_motion: bool) {
        let mut state = self.state.borrow_mut();
        state.now = now;
        state.reduce_motion = reduce_motion;
        state.needs_frame = false;
        state.seen_transitions.clear();
        state.seen_springs.clear();
    }

    /// Prune unused keys from this frame and return whether another frame must be scheduled.
    pub(crate) fn end_frame(&self) -> bool {
        let mut state = self.state.borrow_mut();
        state.has_rendered_frame = true;
        let seen_t = std::mem::take(&mut state.seen_transitions);
        state.transitions.retain(|key, _| seen_t.contains(key));
        let seen_s = std::mem::take(&mut state.seen_springs);
        state.springs.retain(|key, _| seen_s.contains(key));
        state.needs_frame
    }

    /// Sample a keyed duration-based transition, adopting `target` immediately on first mount.
    #[must_use]
    pub(crate) fn transition(
        &self,
        key: impl Into<String>,
        target: f32,
        duration: Duration,
        easing: Easing,
    ) -> f32 {
        self.transition_with_initial(key, target, target, duration, easing)
    }

    /// Sample a keyed enter transition that starts from `0.0` on first mount and moves to `1.0`.
    #[must_use]
    pub(crate) fn enter_progress(
        &self,
        key: impl Into<String>,
        duration: Duration,
        easing: Easing,
    ) -> f32 {
        self.transition_with_initial(key, 0.0, 1.0, duration, easing)
    }

    /// Sample a keyed transition that starts at `initial` on first mount and moves to `target`.
    #[must_use]
    pub(crate) fn transition_with_initial(
        &self,
        key: impl Into<String>,
        initial: f32,
        target: f32,
        duration: Duration,
        easing: Easing,
    ) -> f32 {
        let key = key.into();
        let mut state = self.state.borrow_mut();
        state.seen_transitions.insert(key.clone());
        let now = state.now;
        let reduced = state.reduce_motion;

        if reduced || duration.is_zero() {
            state.transitions.insert(
                key,
                ScalarTransition {
                    from: target,
                    reversing_adjusted_start: target,
                    target,
                    started_at: now,
                    duration,
                    reversing_factor: 1.0,
                    easing,
                    value: target,
                },
            );
            return target;
        }

        let entry = state
            .transitions
            .entry(key)
            .or_insert_with(|| ScalarTransition {
                from: initial,
                reversing_adjusted_start: initial,
                target,
                started_at: now,
                duration,
                reversing_factor: 1.0,
                easing,
                value: initial,
            });

        let elapsed = now.saturating_duration_since(entry.started_at);
        let finished = entry.duration.is_zero() || elapsed >= entry.duration;
        let raw_t = if finished {
            1.0
        } else {
            (elapsed.as_secs_f32() / entry.duration.as_secs_f32()).clamp(0.0, 1.0)
        };
        let eased = entry.easing.sample(raw_t);
        let current = entry.from + (entry.target - entry.from) * eased;

        if (entry.target - target).abs() > 1e-4 {
            let reversing = !finished && (target - entry.reversing_adjusted_start).abs() < 1e-4;
            let reversing_factor = if reversing {
                (eased * entry.reversing_factor + (1.0 - entry.reversing_factor))
                    .abs()
                    .clamp(0.0, 1.0)
            } else {
                1.0
            };
            let next_duration = duration.mul_f64(f64::from(reversing_factor));
            entry.reversing_adjusted_start = if reversing { entry.target } else { current };
            entry.from = current;
            entry.target = target;
            entry.started_at = now;
            entry.duration = next_duration;
            entry.reversing_factor = reversing_factor;
            entry.easing = easing;
            entry.value = current;
            if !next_duration.is_zero() {
                state.needs_frame = true;
            }
            return current;
        }

        let value = if finished { entry.target } else { current };
        entry.value = value;
        if !finished {
            state.needs_frame = true;
        }
        value
    }

    /// Sample a keyed physical spring toward `target`, preserving velocity across retargets.
    #[must_use]
    pub(crate) fn spring(&self, key: impl Into<String>, target: f32, policy: SpringPolicy) -> f32 {
        let key = key.into();
        let mut state = self.state.borrow_mut();
        state.seen_springs.insert(key.clone());
        let now = state.now;
        let reduced = state.reduce_motion;

        let entry = state.springs.entry(key).or_insert_with(|| ScalarSpring {
            state: SpringState {
                position: target,
                velocity: 0.0,
            },
            target,
            updated_at: now,
        });

        let at_rest =
            (entry.state.position - target).abs() < 1e-6 && entry.state.velocity.abs() < 1e-6;
        if at_rest {
            entry.target = target;
            entry.updated_at = now;
            return target;
        }

        if reduced || policy.response.is_zero() {
            entry.state = SpringState {
                position: target,
                velocity: 0.0,
            };
            entry.target = target;
            entry.updated_at = now;
            return target;
        }

        let dt = now
            .saturating_duration_since(entry.updated_at)
            .as_secs_f32();
        let (stepped, settled) = policy.step(entry.state, entry.target, dt);
        entry.updated_at = now;
        entry.target = target;
        if settled && (stepped.position - target).abs() <= policy.epsilon {
            entry.state = SpringState {
                position: target,
                velocity: 0.0,
            };
            target
        } else {
            entry.state = stepped;
            state.needs_frame = true;
            stepped.position
        }
    }

    /// Reconcile active modals and return progress for active keys plus retained closing modals.
    pub(crate) fn reconcile_modals(
        &self,
        active: &[(
            String,
            DesktopNode,
            DesktopDirection,
            Duration,
            Easing,
            Duration,
            Easing,
        )],
    ) -> (BTreeMap<String, f32>, Vec<RetainedModal>) {
        let mut state = self.state.borrow_mut();
        let now = state.now;
        let reduced = state.reduce_motion;
        let mut active_keys = BTreeSet::new();
        let mut active_progress = BTreeMap::new();
        let mut needs_frame = false;

        let initial_mount = !state.has_rendered_frame;
        for (key, node, direction, enter_dur, enter_ease, exit_dur, exit_ease) in active {
            active_keys.insert(key.clone());
            let entry = state.modal_presences.entry(key.clone()).or_insert_with(|| {
                let start = if initial_mount { 1.0 } else { 0.0 };
                PresenceEntry {
                    from: start,
                    target: 1.0,
                    started_at: now,
                    duration: if initial_mount {
                        Duration::ZERO
                    } else {
                        *enter_dur
                    },
                    reversing_factor: 1.0,
                    enter_duration: *enter_dur,
                    exit_duration: *exit_dur,
                    enter_easing: *enter_ease,
                    exit_easing: *exit_ease,
                    active_easing: *enter_ease,
                    progress: start,
                    retained: Some((node.clone(), *direction)),
                }
            });
            entry.enter_duration = *enter_dur;
            entry.exit_duration = *exit_dur;
            entry.enter_easing = *enter_ease;
            entry.exit_easing = *exit_ease;
            entry.retained = Some((node.clone(), *direction));
            let (sample, running) = entry.update(true, now, reduced);
            if running {
                needs_frame = true;
            }
            active_progress.insert(key.clone(), sample.progress);
        }

        let mut exiting = Vec::new();
        let mut finished_keys = Vec::new();
        for (key, entry) in &mut state.modal_presences {
            if active_keys.contains(key) {
                continue;
            }
            if let Some((retained_node, _)) = entry.retained.as_mut() {
                retained_node.detach_actions();
            }
            let (sample, running) = entry.update(false, now, reduced);
            if running {
                needs_frame = true;
            }
            if sample.phase == PresencePhase::Absent {
                finished_keys.push(key.clone());
            } else if let Some((node, direction)) = entry.retained.as_ref() {
                exiting.push(RetainedModal {
                    node: node.clone(),
                    direction: *direction,
                    progress: sample.progress,
                });
            }
        }
        for key in finished_keys {
            state.modal_presences.remove(&key);
        }
        if needs_frame {
            state.needs_frame = true;
        }
        (active_progress, exiting)
    }

    /// Reconcile toast cards in a notification stack and return `(key, node, progress, is_exiting)`.
    pub(crate) fn reconcile_toasts(
        &self,
        stack_id: &str,
        cards: &[DesktopNode],
    ) -> Vec<(String, DesktopNode, f32, bool)> {
        let mut state = self.state.borrow_mut();
        let now = state.now;
        let reduced = state.reduce_motion;
        let prefix = format!("toast:{stack_id}:");
        let enter_dur = Duration::from_millis(400);
        let enter_ease = Easing::CubicBezier(0.25, 0.1, 0.25, 1.0);
        let exit_dur = Duration::from_millis(200);
        let exit_ease = state.tokens.easing_exit;

        let mut active_keys = BTreeSet::new();
        let mut ordered = Vec::with_capacity(cards.len());
        let mut needs_frame = false;

        for card in cards {
            let local_key = card
                .name()
                .map_or_else(|| card.id().to_string(), str::to_owned);
            let full_key = format!("{prefix}{local_key}");
            active_keys.insert(full_key.clone());
            let entry = state
                .toast_presences
                .entry(full_key.clone())
                .or_insert_with(|| PresenceEntry {
                    from: 0.0,
                    target: 1.0,
                    started_at: now,
                    duration: enter_dur,
                    reversing_factor: 1.0,
                    enter_duration: enter_dur,
                    exit_duration: exit_dur,
                    enter_easing: enter_ease,
                    exit_easing: exit_ease,
                    active_easing: enter_ease,
                    progress: 0.0,
                    retained: Some(card.clone()),
                });
            entry.retained = Some(card.clone());
            let (sample, running) = entry.update(true, now, reduced);
            if running {
                needs_frame = true;
            }
            ordered.push((full_key, card.clone(), sample.progress, false));
        }

        let mut finished_keys = Vec::new();
        for (key, entry) in &mut state.toast_presences {
            if !key.starts_with(&prefix) || active_keys.contains(key) {
                continue;
            }
            if let Some(retained) = entry.retained.as_mut() {
                retained.detach_actions();
            }
            let (sample, running) = entry.update(false, now, reduced);
            if running {
                needs_frame = true;
            }
            if sample.phase == PresencePhase::Absent {
                finished_keys.push(key.clone());
            } else if let Some(retained) = entry.retained.as_ref() {
                ordered.push((key.clone(), retained.clone(), sample.progress, true));
            }
        }
        for key in finished_keys {
            state.toast_presences.remove(&key);
        }
        if needs_frame {
            state.needs_frame = true;
        }
        ordered
    }
}
