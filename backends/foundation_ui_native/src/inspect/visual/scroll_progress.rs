//! Four-frame Fowler-Noll-Vo 1a (FNV-1a) scroll progress and early-exit detector.
//!
//! Tracks recent 64-bit FNV-1a hashes of serialized UI trees during scroll loops.
//! Stops early when consecutive frames repeat (end-of-list) or alternate between
//! two states `A, B, A, B` (rubber-band edge bounce).

/// Configuration for [`ScrollProgress`] early-exit detection.
///
/// Every window and repeat limit is configurable (owner rule 8).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ScrollProgressConfig {
    /// Maximum number of recent frame hashes retained in memory. Default: 4.
    pub history_window: usize,
    /// Number of consecutive identical hashes that signal end-of-list. Default: 3.
    pub stable_repeat_count: usize,
    /// Number of alternating `A, B, A, B` hashes that signal edge bounce. Default: 4.
    pub bounce_cycle_len: usize,
}

impl Default for ScrollProgressConfig {
    fn default() -> Self {
        Self {
            history_window: 4,
            stable_repeat_count: 3,
            bounce_cycle_len: 4,
        }
    }
}

impl ScrollProgressConfig {
    /// Create a default 4-frame scroll-progress configuration.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Set the retained frame-hash window size (clamped to at least 2).
    #[must_use]
    pub fn with_history_window(mut self, window: usize) -> Self {
        self.history_window = window.max(2);
        self
    }

    /// Set the identical-hash repeat threshold for end-of-list detection (clamped to at least 2).
    #[must_use]
    pub fn with_stable_repeat_count(mut self, repeats: usize) -> Self {
        self.stable_repeat_count = repeats.max(2);
        self
    }

    /// Set the alternating-sequence length for edge-bounce detection (clamped to at least 4).
    #[must_use]
    pub fn with_bounce_cycle_len(mut self, len: usize) -> Self {
        self.bounce_cycle_len = len.max(4);
        self
    }
}

/// Result reported after recording one tree snapshot into [`ScrollProgress`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ScrollProgressStatus {
    /// The viewport is still changing between scroll steps.
    Advancing,
    /// Consecutive identical tree hashes indicate the list reached its end.
    EndOfList {
        /// The repeated 64-bit FNV-1a snapshot hash.
        repeated_hash: u64,
        /// Number of consecutive captures with that hash.
        repeats: usize,
    },
    /// Alternating `A, B, A, B` hashes indicate a rubber-band edge bounce.
    EdgeBounce {
        /// First alternating 64-bit FNV-1a snapshot hash.
        hash_a: u64,
        /// Second alternating 64-bit FNV-1a snapshot hash.
        hash_b: u64,
    },
}

/// Compute the 64-bit Fowler-Noll-Vo 1a (FNV-1a) hash of `bytes`.
#[must_use]
pub fn fnv1a_64(bytes: &[u8]) -> u64 {
    const OFFSET_BASIS: u64 = 0xcbf2_9ce4_8422_2325;
    const PRIME: u64 = 0x0100_0000_01b3;
    let mut hash = OFFSET_BASIS;
    for &byte in bytes {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(PRIME);
    }
    hash
}

/// Stateful detector that stops scroll loops on end-of-list or edge bounce.
#[derive(Clone, Debug)]
pub struct ScrollProgress {
    config: ScrollProgressConfig,
    recent: Vec<u64>,
    last_status: ScrollProgressStatus,
}

impl ScrollProgress {
    /// Create a scroll progress detector with explicit configuration.
    #[must_use]
    pub fn new(config: ScrollProgressConfig) -> Self {
        let stable_repeat_count = config.stable_repeat_count.max(2);
        let bounce_cycle_len = config.bounce_cycle_len.max(4);
        let cap = config
            .history_window
            .max(stable_repeat_count)
            .max(bounce_cycle_len);
        Self {
            config: ScrollProgressConfig {
                history_window: cap,
                stable_repeat_count,
                bounce_cycle_len,
            },
            recent: Vec::with_capacity(cap),
            last_status: ScrollProgressStatus::Advancing,
        }
    }

    /// Create a scroll progress detector with the default 4-frame configuration.
    #[must_use]
    pub fn with_default_config() -> Self {
        Self::new(ScrollProgressConfig::default())
    }

    /// Return the active configuration.
    #[must_use]
    pub const fn config(&self) -> ScrollProgressConfig {
        self.config
    }

    /// Hash one serialized tree snapshot with FNV-1a and update scroll status.
    pub fn record_snapshot(&mut self, tree_bytes: &[u8]) -> ScrollProgressStatus {
        self.record_hash(fnv1a_64(tree_bytes))
    }

    /// Record one precomputed 64-bit snapshot hash and return the updated status.
    pub fn record_hash(&mut self, hash: u64) -> ScrollProgressStatus {
        if self.recent.len() >= self.config.history_window {
            let overflow = self.recent.len() + 1 - self.config.history_window;
            self.recent.drain(0..overflow);
        }
        self.recent.push(hash);
        self.last_status = self.evaluate();
        self.last_status
    }

    /// Return `true` when the detector signaled end-of-list or edge bounce.
    #[must_use]
    pub fn should_stop(&self) -> bool {
        !matches!(self.last_status, ScrollProgressStatus::Advancing)
    }

    /// Return the most recent [`ScrollProgressStatus`].
    #[must_use]
    pub const fn status(&self) -> ScrollProgressStatus {
        self.last_status
    }

    /// Return the sliding window of recorded 64-bit snapshot hashes.
    #[must_use]
    pub fn recent_hashes(&self) -> &[u64] {
        &self.recent
    }

    /// Clear recorded history for a new scroll sequence.
    pub fn reset(&mut self) {
        self.recent.clear();
        self.last_status = ScrollProgressStatus::Advancing;
    }

    fn evaluate(&self) -> ScrollProgressStatus {
        let len = self.recent.len();
        let repeats = self.config.stable_repeat_count;
        if len >= repeats {
            let tail = &self.recent[len - repeats..];
            let first = tail[0];
            if tail.iter().all(|&h| h == first) {
                return ScrollProgressStatus::EndOfList {
                    repeated_hash: first,
                    repeats,
                };
            }
        }

        let bounce_len = self.config.bounce_cycle_len;
        if len >= bounce_len {
            let tail = &self.recent[len - bounce_len..];
            let hash_a = tail[0];
            let hash_b = tail[1];
            if hash_a != hash_b
                && tail
                    .iter()
                    .enumerate()
                    .all(|(idx, &h)| h == if idx % 2 == 0 { hash_a } else { hash_b })
            {
                return ScrollProgressStatus::EdgeBounce { hash_a, hash_b };
            }
        }

        ScrollProgressStatus::Advancing
    }
}
