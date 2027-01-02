//! Proof of Work service — anti-bot rate limiting for auth mutations.
//!
//! HOW: Server generates random challenge + difficulty (leading zero bits).
//! Client hashes `(challenge + nonce)` until hash has enough leading zeros.
//! Server validates by hashing once.

use crate::shared::clock::now_seconds;
use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine};
use foundation_context::Ctx;
use foundation_db::{KeyValueStore, StorageError};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PowChallenge {
    pub difficulty: u32,
    pub challenge: String,
    pub expires_in: u64,
}

#[derive(Debug, Deserialize)]
pub struct PowSolution {
    pub challenge: String,
    pub solution: String,
}

/// Persisted challenge state. Stored in the shared cache (not a process-local
/// map) so the issuing endpoint (`GET /pow`) and the verifying endpoint
/// (`POST /pow`) — which are served by separate handler instances, possibly on
/// separate nodes — see the same challenge. Expiry is embedded in the value and
/// checked lazily on read, mirroring `OAuthState`/`Session`.
#[derive(Debug, Clone, Serialize, Deserialize)]
struct ChallengeEntry {
    difficulty: u32,
    /// Unix timestamp at which the challenge was issued.
    #[serde(default)]
    issued_at: i64,
    /// Unix timestamp after which the challenge is no longer valid.
    expires_at: i64,
    solved: bool,
}

/// Cache key for a `PoW` challenge.
fn challenge_key(challenge: &str) -> String {
    format!("pow:challenge:{challenge}")
}

/// Issues and verifies `PoW` challenges, keeping them in a shared async cache.
pub struct PowService<KV: KeyValueStore> {
    cache: KV,
    difficulty: u32,
    validity_secs: u64,
    solve_validity_secs: u64,
    ctx: Ctx,
}

impl<KV: KeyValueStore> PowService<KV> {
    #[must_use]
    pub fn new(
        cache: KV,
        difficulty: u32,
        challenge_validity_secs: u64,
        solve_validity_secs: u64,
        ctx: Ctx,
    ) -> Self {
        Self {
            cache,
            difficulty,
            validity_secs: challenge_validity_secs,
            solve_validity_secs,
            ctx,
        }
    }

    /// Generate a new `PoW` challenge and persist it in the shared cache.
    ///
    /// # Errors
    ///
    /// Returns [`StorageError`] if the cache write fails.
    pub async fn generate_challenge(&self) -> Result<PowChallenge, StorageError> {
        // The injected entropy source is used before the first await.
        let mut bytes = [0u8; 16];
        self.ctx
            .require_env()
            .map_err(|error| StorageError::Backend(error.to_string()))?
            .entropy()
            .fill(&mut bytes)
            .map_err(|error| StorageError::Backend(error.to_string()))?;
        let challenge = URL_SAFE_NO_PAD.encode(bytes);

        let issued_at = now_seconds(&self.ctx);
        let entry = ChallengeEntry {
            difficulty: self.difficulty,
            issued_at,
            expires_at: issued_at
                .saturating_add(i64::try_from(self.validity_secs).unwrap_or(i64::MAX)),
            solved: false,
        };
        self.cache.set(&challenge_key(&challenge), entry).await?;

        Ok(PowChallenge {
            difficulty: self.difficulty,
            challenge,
            expires_in: self.validity_secs,
        })
    }

    /// Verify a `PoW` solution. Returns true if valid.
    ///
    /// Single-use: a solved challenge is marked solved so it can't be replayed.
    /// Cache errors are logged and treated as a verification failure.
    pub async fn verify_solution(&self, solution: &PowSolution) -> bool {
        let key = challenge_key(&solution.challenge);
        let mut entry: ChallengeEntry = match self.cache.get(&key).await {
            Ok(Some(e)) => e,
            Ok(None) => return false,
            Err(e) => {
                tracing::warn!(error = %e, "PoW: failed to read challenge from cache");
                return false;
            }
        };

        // Lazy expiry check.
        if now_seconds(&self.ctx) >= entry.expires_at {
            // Best-effort eviction: the entry is already unusable.
            if let Err(e) = self.cache.delete(&key).await {
                tracing::warn!(error = %e, "PoW: failed to evict expired challenge");
            }
            return false;
        }

        // Solve window: a solution must arrive within solve_validity_secs of issue.
        if now_seconds(&self.ctx) - entry.issued_at
            > i64::try_from(self.solve_validity_secs).unwrap_or(i64::MAX)
        {
            return false;
        }

        // Already solved — reject replay.
        if entry.solved {
            return false;
        }

        // Hash (challenge + solution) and check leading zero bits.
        let input = format!("{}{}", solution.challenge, solution.solution);
        let hash = Sha256::digest(input.as_bytes());
        let valid = count_leading_zero_bits(&hash) >= entry.difficulty;

        if valid {
            entry.solved = true;
            if let Err(e) = self.cache.set(&key, entry).await {
                tracing::warn!(error = %e, "PoW: failed to store solved challenge in cache");
                return false;
            }
        }
        valid
    }
}

fn count_leading_zero_bits(hash: &[u8]) -> u32 {
    let mut count = 0;
    for &byte in hash {
        if byte == 0 {
            count += 8;
        } else {
            count += byte.leading_zeros();
            break;
        }
    }
    count
}
