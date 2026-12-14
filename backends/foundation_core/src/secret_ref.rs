//! A reference to a model provider key shared by the service and its launcher.

use serde::de::{value::MapAccessDeserializer, MapAccess, Visitor};
use serde::{Deserialize, Deserializer};

/// The name and source of a model provider key.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum SecretRef {
    /// A Worker secret or a native host secret.
    WorkerSecret {
        /// The binding name.
        name: String,
    },
    /// A Secrets Store binding.
    SecretsStore {
        /// The binding name.
        binding: String,
    },
}

impl SecretRef {
    /// The name used by the host to look up the key.
    #[must_use]
    pub fn binding(&self) -> &str {
        match self {
            Self::WorkerSecret { name } => name,
            Self::SecretsStore { binding } => binding,
        }
    }

    /// The error for an invalid reference. It omits the supplied value.
    pub const INVALID: &str = "api_key_secret requires an object with kind worker_secret and name, or kind secrets_store and binding; use a valid binding identifier";

    /// Check the binding identifier.
    #[must_use]
    pub fn is_valid(&self) -> bool {
        let mut bytes = self.binding().bytes();
        bytes
            .next()
            .is_some_and(|byte| byte.is_ascii_alphabetic() || byte == b'_')
            && bytes.all(|byte| byte.is_ascii_alphanumeric() || byte == b'_')
    }
}

impl<'de> Deserialize<'de> for SecretRef {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        #[derive(Deserialize)]
        #[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
        enum Reference {
            WorkerSecret { name: String },
            SecretsStore { binding: String },
        }
        struct Object;

        impl<'de> Visitor<'de> for Object {
            type Value = Reference;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("a model secret reference object")
            }

            fn visit_map<M: MapAccess<'de>>(self, map: M) -> Result<Reference, M::Error> {
                Reference::deserialize(MapAccessDeserializer::new(map))
            }
        }

        let reference = deserializer
            .deserialize_map(Object)
            .map_err(|_| serde::de::Error::custom(Self::INVALID))?;
        let value = match reference {
            Reference::WorkerSecret { name } => Self::WorkerSecret { name },
            Reference::SecretsStore { binding } => Self::SecretsStore { binding },
        };
        if !value.is_valid() {
            return Err(serde::de::Error::custom(Self::INVALID));
        }
        Ok(value)
    }
}
