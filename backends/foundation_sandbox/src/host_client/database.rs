//! Store host records, routes and credentials in the application's SQL database.

use std::sync::Arc;

use async_trait::async_trait;
use foundation_context::Ctx;
use foundation_db::core::do_sql::DoSql;
use foundation_db::core::storage_provider::{DataValue, SqlRow};
use serde::de::DeserializeOwned;
use serde::Serialize;

use crate::shared::ids::{SandboxId, SlaveName};
use crate::shared::limits::SandboxLimits;
use crate::shared::Secret;

use super::{
    HostCredentialStore, HostCredentials, HostEndpoint, HostIdentity, HostName, HostRegistry,
    NamedHostError, RegisteredHost, SandboxRoute,
};

/// Store named hosts and sandbox routes in the caller's SQL database.
///
/// Share this registry between the requests of one application. The database
/// enforces the name and route constraints even when several callers race.
#[derive(Clone)]
pub struct DatabaseHostRegistry {
    sql: Arc<dyn DoSql>,
}

impl DatabaseHostRegistry {
    /// Open the host tables in the supplied database.
    ///
    /// # Errors
    /// Returns a registry failure when the tables cannot be created.
    pub async fn open(sql: Arc<dyn DoSql>) -> Result<Self, NamedHostError> {
        sql.execute(
            "CREATE TABLE IF NOT EXISTS sandbox_hosts (
                name TEXT NOT NULL,
                digest TEXT NOT NULL,
                signed_in TEXT NOT NULL,
                document TEXT NOT NULL,
                PRIMARY KEY (name, digest, signed_in)
            )",
            &[],
        )
        .await
        .map_err(|_| NamedHostError::RegistryFailure)?;
        sql.execute(
            "CREATE TABLE IF NOT EXISTS sandbox_host_routes (
                host TEXT NOT NULL,
                identity TEXT NOT NULL,
                name TEXT NOT NULL,
                document TEXT NOT NULL,
                PRIMARY KEY (host, identity, name)
            )",
            &[],
        )
        .await
        .map_err(|_| NamedHostError::RegistryFailure)?;
        Ok(Self { sql })
    }

    /// Open the host tables on the current Durable Object's SQLite database.
    ///
    /// # Errors
    /// Returns a registry failure when the tables cannot be created.
    #[cfg(all(target_family = "wasm", feature = "host-registry-do-sql"))]
    pub async fn from_durable_object(sql: worker::SqlStorage) -> Result<Self, NamedHostError> {
        Self::open(Arc::new(foundation_db::core::do_sql::WorkerDoSql::new(sql))).await
    }

    async fn rows(&self, sql: &str, params: &[DataValue]) -> Result<Vec<SqlRow>, NamedHostError> {
        self.sql
            .query(sql, params)
            .await
            .map_err(|_| NamedHostError::RegistryFailure)
    }

    async fn stored_hosts(
        &self,
        sql: &str,
        params: &[DataValue],
    ) -> Result<Vec<RegisteredHost>, NamedHostError> {
        self.rows(sql, params)
            .await?
            .iter()
            .map(deserialize)
            .collect()
    }
}

#[async_trait]
impl HostRegistry for DatabaseHostRegistry {
    async fn insert_host(&self, host: RegisteredHost) -> Result<(), NamedHostError> {
        let name = host.registration.name.clone();
        if name.is_local() {
            return Err(NamedHostError::ReservedName);
        }
        let document = serialize(&host)?;
        if let HostEndpoint::CloudflarePersonal { session, url } = &host.registration.endpoint {
            if session.host.name() != name.as_str() {
                return Err(NamedHostError::HostConflict { name });
            }
            let digest = session.host.digest();
            let legacy = self
                .rows(
                    "SELECT document FROM sandbox_hosts WHERE name = ? AND digest = ''",
                    &[text(name.as_str())],
                )
                .await?;
            if !legacy.is_empty() {
                return Err(NamedHostError::HostConflict { name });
            }
            for previous in self
                .stored_hosts(
                    "SELECT document FROM sandbox_hosts WHERE name = ? AND digest = ?",
                    &[text(name.as_str()), text(&digest)],
                )
                .await?
            {
                let HostEndpoint::CloudflarePersonal {
                    session: old,
                    url: old_url,
                } = &previous.registration.endpoint
                else {
                    return Err(NamedHostError::RegistryFailure);
                };
                if old.host != session.host
                    || old.application != session.application
                    || old.audience != session.audience
                    || previous.identity != host.identity
                    || old_url != url
                    || old.signed_in_email == session.signed_in_email
                {
                    return Err(NamedHostError::HostConflict { name });
                }
            }
            let written = self
                .sql
                .execute(
                    "INSERT INTO sandbox_hosts (name, digest, signed_in, document)
                     VALUES (?, ?, ?, ?)
                     ON CONFLICT (name, digest, signed_in) DO NOTHING",
                    &[
                        text(name.as_str()),
                        text(&digest),
                        text(&session.signed_in_email),
                        text(&document),
                    ],
                )
                .await
                .map_err(|_| NamedHostError::RegistryFailure)?;
            return if written == 0 {
                Err(NamedHostError::HostConflict { name })
            } else {
                Ok(())
            };
        }
        if !self
            .rows(
                "SELECT document FROM sandbox_hosts WHERE name = ?",
                &[text(name.as_str())],
            )
            .await?
            .is_empty()
        {
            return Err(NamedHostError::HostConflict { name });
        }
        let written = self
            .sql
            .execute(
                "INSERT INTO sandbox_hosts (name, digest, signed_in, document)
                 VALUES (?, '', '', ?)
                 ON CONFLICT (name, digest, signed_in) DO NOTHING",
                &[text(name.as_str()), text(&document)],
            )
            .await
            .map_err(|_| NamedHostError::RegistryFailure)?;
        if written == 0 {
            return Err(NamedHostError::HostConflict { name });
        }
        Ok(())
    }

    async fn migrate_personal_host(
        &self,
        previous: &RegisteredHost,
        replacement: RegisteredHost,
    ) -> Result<(), NamedHostError> {
        let name = previous.registration.name.clone();
        if replacement.identity != previous.identity || replacement.registration.name != name {
            return Err(NamedHostError::HostIdentityChanged { name });
        }
        let (HostEndpoint::Cloudflare { url: old_url }
        | HostEndpoint::CloudflareAccess { url: old_url }) = &previous.registration.endpoint
        else {
            return Err(NamedHostError::HostConflict { name });
        };
        let HostEndpoint::CloudflarePersonal { session, url } = &replacement.registration.endpoint
        else {
            return Err(NamedHostError::RegistryFailure);
        };
        if old_url != url || session.host.name() != name.as_str() {
            return Err(NamedHostError::HostConflict { name });
        }
        let digest = session.host.digest();
        if !self
            .rows(
                "SELECT document FROM sandbox_hosts WHERE name = ? AND digest = ?",
                &[text(name.as_str()), text(&digest)],
            )
            .await?
            .is_empty()
        {
            return Err(NamedHostError::HostConflict { name });
        }
        let previous_document = serialize(previous)?;
        let replacement_document = serialize(&replacement)?;
        let written = self
            .sql
            .execute(
                "UPDATE sandbox_hosts
                 SET digest = ?, signed_in = ?, document = ?
                 WHERE name = ? AND digest = '' AND document = ?",
                &[
                    text(&digest),
                    text(&session.signed_in_email),
                    text(&replacement_document),
                    text(name.as_str()),
                    text(&previous_document),
                ],
            )
            .await
            .map_err(|_| NamedHostError::RegistryFailure)?;
        if written == 0 {
            return Err(NamedHostError::HostConflict { name });
        }
        Ok(())
    }

    async fn host(&self, name: &HostName) -> Result<RegisteredHost, NamedHostError> {
        let hosts = self
            .stored_hosts(
                "SELECT document FROM sandbox_hosts WHERE name = ?",
                &[text(name.as_str())],
            )
            .await?;
        match hosts.as_slice() {
            [] => Err(NamedHostError::UnknownHost { name: name.clone() }),
            [host] => Ok(host.clone()),
            _ => Err(NamedHostError::AmbiguousHost { name: name.clone() }),
        }
    }

    async fn hosts(&self) -> Result<Vec<RegisteredHost>, NamedHostError> {
        self.stored_hosts("SELECT document FROM sandbox_hosts", &[])
            .await
    }

    async fn routes(&self, name: &SlaveName) -> Result<Vec<SandboxRoute>, NamedHostError> {
        let routes: Vec<SandboxRoute> = self
            .rows(
                "SELECT document FROM sandbox_host_routes WHERE name = ?",
                &[text(name.as_str())],
            )
            .await?
            .iter()
            .map(deserialize)
            .collect::<Result<_, _>>()?;
        Ok(routes
            .into_iter()
            .filter(|route| &route.name == name)
            .collect())
    }

    async fn insert_route(&self, route: SandboxRoute) -> Result<(), NamedHostError> {
        if !route.host.is_local() {
            let hosts = self
                .stored_hosts(
                    "SELECT document FROM sandbox_hosts WHERE name = ?",
                    &[text(route.host.as_str())],
                )
                .await?;
            if hosts.is_empty() {
                return Err(NamedHostError::UnknownHost {
                    name: route.host.clone(),
                });
            }
            if !hosts.iter().any(|host| host.identity == route.identity) {
                return Err(NamedHostError::HostIdentityChanged {
                    name: route.host.clone(),
                });
            }
        }
        let document = serialize(&route)?;
        let written = self
            .sql
            .execute(
                "INSERT INTO sandbox_host_routes (host, identity, name, document)
                 VALUES (?, ?, ?, ?)
                 ON CONFLICT (host, identity, name) DO NOTHING",
                &[
                    text(route.host.as_str()),
                    text(&identity_text(&route.identity)),
                    text(route.name.as_str()),
                    text(&document),
                ],
            )
            .await
            .map_err(|_| NamedHostError::RegistryFailure)?;
        if written == 0 {
            return Err(NamedHostError::DuplicateRoute { name: route.name });
        }
        Ok(())
    }

    async fn replace_route(
        &self,
        previous: &SandboxRoute,
        replacement: SandboxRoute,
    ) -> Result<(), NamedHostError> {
        if previous.host != replacement.host
            || previous.name != replacement.name
            || previous.identity != replacement.identity
        {
            return Err(NamedHostError::RegistryFailure);
        }
        let document = serialize(&replacement)?;
        let previous_document = serialize(previous)?;
        let written = self
            .sql
            .execute(
                "UPDATE sandbox_host_routes SET document = ?
                 WHERE host = ? AND identity = ? AND name = ? AND document = ?",
                &[
                    text(&document),
                    text(previous.host.as_str()),
                    text(&identity_text(&previous.identity)),
                    text(previous.name.as_str()),
                    text(&previous_document),
                ],
            )
            .await
            .map_err(|_| NamedHostError::RegistryFailure)?;
        if written == 0 {
            let current = self
                .rows(
                    "SELECT document FROM sandbox_host_routes
                     WHERE host = ? AND identity = ? AND name = ?",
                    &[
                        text(previous.host.as_str()),
                        text(&identity_text(&previous.identity)),
                        text(previous.name.as_str()),
                    ],
                )
                .await?;
            if current.len() == 1 && row_text(&current[0])? == document {
                return Ok(());
            }
            return Err(NamedHostError::RegistryFailure);
        }
        Ok(())
    }

    async fn remove_route(&self, route: &SandboxRoute) -> Result<(), NamedHostError> {
        let document = serialize(route)?;
        self.sql
            .execute(
                "DELETE FROM sandbox_host_routes
                 WHERE host = ? AND identity = ? AND name = ? AND document = ?",
                &[
                    text(route.host.as_str()),
                    text(&identity_text(&route.identity)),
                    text(route.name.as_str()),
                    text(&document),
                ],
            )
            .await
            .map_err(|_| NamedHostError::RegistryFailure)?;
        Ok(())
    }
}

/// Store private host credentials in the caller's SQL database.
pub struct DatabaseHostCredentials {
    sql: Arc<dyn DoSql>,
    maximum_bytes: usize,
}

impl DatabaseHostCredentials {
    /// Open the credential table in the supplied database.
    ///
    /// # Errors
    /// Returns a credential failure when the table cannot be created.
    pub async fn open(sql: Arc<dyn DoSql>, limits: &SandboxLimits) -> Result<Self, NamedHostError> {
        sql.execute(
            "CREATE TABLE IF NOT EXISTS sandbox_host_credentials (
                reference TEXT PRIMARY KEY,
                secret TEXT NOT NULL
            )",
            &[],
        )
        .await
        .map_err(|_| NamedHostError::CredentialFailure)?;
        Ok(Self {
            sql,
            maximum_bytes: limits.max_error_message,
        })
    }

    /// Open the credential table on the current Durable Object's SQLite database.
    ///
    /// # Errors
    /// Returns a credential failure when the table cannot be created.
    #[cfg(all(target_family = "wasm", feature = "host-registry-do-sql"))]
    pub async fn from_durable_object(
        sql: worker::SqlStorage,
        limits: &SandboxLimits,
    ) -> Result<Self, NamedHostError> {
        Self::open(
            Arc::new(foundation_db::core::do_sql::WorkerDoSql::new(sql)),
            limits,
        )
        .await
    }

    fn valid_bytes(&self, value: &Secret) -> bool {
        let bytes = value.expose().as_bytes();
        !bytes.is_empty() && bytes.len() <= self.maximum_bytes
    }
}

#[async_trait]
impl HostCredentials for DatabaseHostCredentials {
    async fn read(&self, reference: &str) -> Result<Secret, NamedHostError> {
        valid_reference(reference)?;
        let rows = self
            .sql
            .query(
                "SELECT secret FROM sandbox_host_credentials WHERE reference = ?",
                &[text(reference)],
            )
            .await
            .map_err(|_| NamedHostError::CredentialFailure)?;
        let row = rows.first().ok_or(NamedHostError::CredentialFailure)?;
        let value: String = row
            .get_by_name("secret")
            .map_err(|_| NamedHostError::CredentialFailure)?;
        if value.is_empty() || value.len() > self.maximum_bytes {
            return Err(NamedHostError::CredentialFailure);
        }
        Ok(Secret::new(value))
    }
}

#[async_trait]
impl HostCredentialStore for DatabaseHostCredentials {
    async fn insert(&self, ctx: &Ctx, value: &Secret) -> Result<String, NamedHostError> {
        if !self.valid_bytes(value) {
            return Err(NamedHostError::CredentialFailure);
        }
        for _ in 0..3 {
            let reference = SandboxId::generate(ctx).to_string();
            let written = self
                .sql
                .execute(
                    "INSERT INTO sandbox_host_credentials (reference, secret)
                     VALUES (?, ?) ON CONFLICT (reference) DO NOTHING",
                    &[text(&reference), text(value.expose())],
                )
                .await
                .map_err(|_| NamedHostError::CredentialFailure)?;
            if written == 1 {
                return Ok(reference);
            }
        }
        Err(NamedHostError::CredentialFailure)
    }

    async fn replace_if_current(
        &self,
        _ctx: &Ctx,
        reference: &str,
        expected: &Secret,
        next: &Secret,
    ) -> Result<(), NamedHostError> {
        valid_reference(reference)?;
        if !self.valid_bytes(next) {
            return Err(NamedHostError::CredentialFailure);
        }
        let written = self
            .sql
            .execute(
                "UPDATE sandbox_host_credentials SET secret = ?
                 WHERE reference = ? AND secret = ?",
                &[
                    text(next.expose()),
                    text(reference),
                    text(expected.expose()),
                ],
            )
            .await
            .map_err(|_| NamedHostError::CredentialFailure)?;
        if written == 1 {
            return Ok(());
        }
        if self.read(reference).await.is_ok() {
            return Err(NamedHostError::CredentialChanged);
        }
        Err(NamedHostError::CredentialFailure)
    }

    async fn remove_if_current(
        &self,
        _ctx: &Ctx,
        reference: &str,
        expected: &Secret,
    ) -> Result<(), NamedHostError> {
        valid_reference(reference)?;
        let written = self
            .sql
            .execute(
                "DELETE FROM sandbox_host_credentials WHERE reference = ? AND secret = ?",
                &[text(reference), text(expected.expose())],
            )
            .await
            .map_err(|_| NamedHostError::CredentialFailure)?;
        if written == 1 {
            return Ok(());
        }
        if self.read(reference).await.is_ok() {
            return Err(NamedHostError::CredentialChanged);
        }
        Err(NamedHostError::CredentialFailure)
    }
}

fn text(value: &str) -> DataValue {
    DataValue::Text(value.to_string())
}

fn serialize<T: Serialize>(value: &T) -> Result<String, NamedHostError> {
    serde_json::to_string(value).map_err(|_| NamedHostError::RegistryFailure)
}

fn deserialize<T: DeserializeOwned>(row: &SqlRow) -> Result<T, NamedHostError> {
    serde_json::from_str(&row_text(row)?).map_err(|_| NamedHostError::RegistryFailure)
}

fn row_text(row: &SqlRow) -> Result<String, NamedHostError> {
    row.get_by_name::<String>("document")
        .map_err(|_| NamedHostError::RegistryFailure)
}

fn identity_text(identity: &HostIdentity) -> String {
    identity.to_string()
}

fn valid_reference(reference: &str) -> Result<(), NamedHostError> {
    reference
        .parse::<SandboxId>()
        .map(|_| ())
        .map_err(|_| NamedHostError::CredentialFailure)
}
