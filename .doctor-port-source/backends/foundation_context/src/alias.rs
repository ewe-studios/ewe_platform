//! Run-scoped alias values.

use crate::Ctx;
use derive_more::Display;
use foundation_compact::rng::Rng;

/// A value that is unique in one context.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Display)]
pub struct ContextualAlias {
    value: String,
}

impl ContextualAlias {
    /// Private. `Ctx::alias` and `Ctx::unique` supply the parts.
    fn new(key: &str, id: u64, random: u64) -> Self {
        Self {
            value: format!("{key}-{id:02}-{random:016x}"),
        }
    }

    /// The alias text.
    #[must_use]
    pub fn value(&self) -> &str {
        &self.value
    }

    /// An email address for this alias at `domain`.
    #[must_use]
    pub fn email(&self, domain: &str) -> String {
        format!("{}@{domain}", self.value)
    }

    /// The correct secret for this alias.
    #[must_use]
    pub fn secret(&self) -> String {
        format!("{}-secret", self.value)
    }

    /// An incorrect secret for this alias.
    #[must_use]
    pub fn wrong_secret(&self) -> String {
        format!("{}-wrong", self.value)
    }
}

/// The private state for one alias key. The user never names this type.
#[derive(Clone, Debug, Default)]
pub(crate) struct AliasScope {
    /// The stable alias for this key.
    alias: Option<ContextualAlias>,
    /// The counter for fresh values.
    next: u64,
}

impl Ctx {
    /// The stable alias for `key`. It creates the alias on the first call.
    ///
    /// # Panics
    /// Panics when the context has no RNG.
    #[must_use]
    pub fn alias(&self, key: &str) -> ContextualAlias {
        let rng = self.rng();
        let mut aliases = self.0.aliases.lock().expect("Ctx alias map poisoned");
        let scope = aliases.entry(key.to_owned()).or_default();
        if let Some(alias) = &scope.alias {
            return alias.clone();
        }
        let id = scope.next;
        scope.next = scope.next.wrapping_add(1);
        let random = {
            let mut guard = rng.lock().expect("alias RNG lock poisoned");
            guard.next_u64()
        };
        let alias = ContextualAlias::new(key, id, random);
        scope.alias = Some(alias.clone());
        alias
    }

    /// A new alias for `key` on every call.
    ///
    /// # Panics
    /// Panics when the context has no RNG.
    #[must_use]
    pub fn unique(&self, key: &str) -> ContextualAlias {
        let rng = self.rng();
        let mut aliases = self.0.aliases.lock().expect("Ctx alias map poisoned");
        let scope = aliases.entry(key.to_owned()).or_default();
        let id = scope.next;
        scope.next = scope.next.wrapping_add(1);
        let random = {
            let mut guard = rng.lock().expect("alias RNG lock poisoned");
            guard.next_u64()
        };
        ContextualAlias::new(key, id, random)
    }
}
