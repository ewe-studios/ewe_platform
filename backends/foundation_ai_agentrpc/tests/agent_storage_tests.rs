//! Check the personal agent service against a persistent Durable Object database.

use std::path::Path;
use std::sync::Arc;

use foundation_ai_agentrpc::core::registry::ScopePolicy;
use foundation_ai_agentrpc::host::storage::{
    AgentStore, AgentStoreError, AgentStoreProvider, DeploymentStore, DeploymentStoreProvider,
};
use foundation_context::Ctx;
use foundation_db::{
    native::TursoStorage, DataValue, DoSql, DoSqlStore, KeyValueStore, SqliteDoSql,
};
use foundation_nativeapis::shared::vfs::{AsyncVfsDirectory, AsyncVfsFileSystem};
use foundation_sandbox::shared::personal_host::PersonalHostKey;
use futures_lite::future::block_on;

fn key(account: char, owner: &str, plane: &str) -> PersonalHostKey {
    PersonalHostKey::new(&account.to_string().repeat(32), owner, plane).unwrap()
}

fn principal(key: &PersonalHostKey) -> String {
    format!("ewe-ph-{}", &key.digest()[..56])
}

async fn fresh_database() -> Arc<dyn DoSql> {
    let database = TursoStorage::open(":memory:", Ctx::host()).await.unwrap();
    Arc::new(SqliteDoSql::new(database))
}

async fn database(root: &Path, key: &PersonalHostKey) -> Arc<dyn DoSql> {
    let path = root.join(principal(key));
    let db = TursoStorage::open(path.to_str().unwrap(), Ctx::host())
        .await
        .unwrap();
    Arc::new(SqliteDoSql::new(db))
}

fn provider(db: Arc<dyn DoSql>, key: &PersonalHostKey) -> AgentStoreProvider {
    AgentStoreProvider::new(Ctx::host(), key.clone(), &principal(key), db).unwrap()
}

async fn seed_instance(db: &dyn DoSql, key: &PersonalHostKey) {
    db.execute(
        "CREATE TABLE agent_instances (
             scope TEXT NOT NULL, name TEXT NOT NULL, model TEXT NOT NULL,
             session_id TEXT NOT NULL, system_prompt TEXT, max_tokens INTEGER,
             temperature REAL, created_ms INTEGER NOT NULL, turns INTEGER NOT NULL,
             text_delivery TEXT NOT NULL DEFAULT 'delta', PRIMARY KEY (scope, name))",
        &[],
    )
    .await
    .unwrap();
    let scope = ScopePolicy::PerOwner.scope_for_subject(&principal(key));
    db.execute(
        "INSERT INTO agent_instances (scope, name, model, session_id, created_ms, turns)
         VALUES (?, 'builder', 'fake', 'build', 123, 5)",
        &[DataValue::Text(scope.as_key().into())],
    )
    .await
    .unwrap();
}

async fn save(pair: &AgentStore, text: &str) {
    pair.repository()
        .set("memory:web", text.to_owned())
        .await
        .unwrap();
    pair.files()
        .write_file_async("/projects/web/config.toml".into(), text.as_bytes().to_vec())
        .await
        .unwrap();
}

async fn verify(pair: &AgentStore, text: &str) {
    assert_eq!(
        pair.repository()
            .get::<String>("memory:web")
            .await
            .unwrap()
            .as_deref(),
        Some(text)
    );
    assert_eq!(
        pair.files()
            .read_file_async("/projects/web/config.toml".into())
            .await
            .unwrap(),
        text.as_bytes()
    );
}

// WHY: Each personal Worker owns its database even when instance names match.
// WHAT: Close all connections. Check both halves after updating one plane.
#[test]
fn restart_keeps_existing_session_keys_and_isolates_files() {
    block_on(async {
        let root = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).unwrap();
        let keys = [
            key('a', "alice@example.test", "dev"),
            key('a', "bob@example.test", "dev"),
            key('b', "alice@example.test", "dev"),
            key('a', "alice@example.test", "prod"),
        ];
        for (i, key) in keys.iter().enumerate() {
            let db = database(root.path(), key).await;
            let existing = DoSqlStore::new(db.clone(), "agent_rpc");
            existing.init_schema().await.unwrap();
            seed_instance(db.as_ref(), key).await;
            existing.set("memory:build", i).await.unwrap();
            let manager = provider(db, key);
            let pair = manager.initialize().await.unwrap();
            assert_eq!(pair.key(), key);
            pair.files()
                .mkdir_all_async("/projects/web".into())
                .await
                .unwrap();
            assert!(pair
                .files()
                .create_async("/../foreign".into(), 0o600)
                .await
                .is_err());
            save(&pair, &i.to_string()).await;
        }
        {
            let manager = provider(database(root.path(), &keys[0]).await, &keys[0]);
            save(&manager.open(keys[0].clone()).await.unwrap(), "updated").await;
        }
        for (i, key) in keys.iter().enumerate() {
            let manager = provider(database(root.path(), key).await, key);
            let pair = manager.initialize().await.unwrap();
            let expected = if i == 0 {
                "updated".to_owned()
            } else {
                i.to_string()
            };
            verify(&pair, &expected).await;
            assert_eq!(
                pair.repository()
                    .get::<usize>("memory:build")
                    .await
                    .unwrap(),
                Some(i)
            );
            let dir = pair
                .files()
                .open_directory_async("/projects/web".into())
                .await
                .unwrap();
            assert_eq!(dir.list_async().await.unwrap().len(), 1);
        }
    });
}

// WHY: A stale registration or a mismatched object cannot select another plane.
// WHAT: Reject the wrong principal and key before creating tables.
#[test]
fn wrong_principal_or_plane_cannot_open_any_store() {
    block_on(async {
        let alice = key('a', "alice@example.test", "dev");
        let bob = key('a', "bob@example.test", "dev");
        let db = fresh_database().await;
        assert!(matches!(
            AgentStoreProvider::new(Ctx::host(), alice.clone(), &principal(&bob), db.clone()),
            Err(AgentStoreError::WrongPlane)
        ));
        let manager = provider(db.clone(), &alice);
        assert!(matches!(
            manager.open(bob).await,
            Err(AgentStoreError::WrongPlane)
        ));
        assert!(manager.open(alice).await.is_err());
        assert!(db
            .query(
                "SELECT name FROM sqlite_master WHERE name IN ('agent_rpc_kv','agent_files_kv')",
                &[]
            )
            .await
            .unwrap()
            .is_empty());
    });
}

// WHY: An incomplete or exchanged pair must stay unavailable after restart.
// WHAT: Corrupt each half independently and check that initialization never repairs it.
#[test]
fn mismatched_or_missing_bindings_never_replace_stored_data() {
    block_on(async {
        let alice = key('a', "alice@example.test", "dev");
        let bob = key('a', "bob@example.test", "dev");
        for table in ["agent_rpc", "agent_files"] {
            let db = fresh_database().await;
            let pair = provider(db.clone(), &alice).initialize().await.unwrap();
            pair.files()
                .mkdir_all_async("/projects/web".into())
                .await
                .unwrap();
            save(&pair, "original").await;
            let half = DoSqlStore::new(db.clone(), table);
            let original = half
                .get::<(String, PersonalHostKey)>("deployment-binding")
                .await
                .unwrap()
                .unwrap();
            let foreign = (half.kv_table(), bob.clone());
            half.set("deployment-binding", foreign.clone())
                .await
                .unwrap();
            let manager = provider(db.clone(), &alice);
            assert!(matches!(
                manager.open(alice.clone()).await,
                Err(AgentStoreError::InvalidPair)
            ));
            assert!(matches!(
                manager.initialize().await,
                Err(AgentStoreError::InvalidPair)
            ));
            assert_eq!(
                half.get::<(String, PersonalHostKey)>("deployment-binding")
                    .await
                    .unwrap(),
                Some(foreign)
            );
            half.delete("deployment-binding").await.unwrap();
            assert!(matches!(
                manager.initialize().await,
                Err(AgentStoreError::InvalidPair)
            ));
            assert!(!half.exists("deployment-binding").await.unwrap());
            half.set("deployment-binding", original).await.unwrap();
            verify(&manager.open(alice.clone()).await.unwrap(), "original").await;
            db.execute(&format!("DROP TABLE {}", half.kv_table()), &[])
                .await
                .unwrap();
            assert!(manager.initialize().await.is_err());
            assert!(manager.open(alice.clone()).await.is_err());
        }
    });
}

// WHY: Existing records need evidence of the current principal and session.
// WHAT: Reject foreign scopes and orphaned data before creating a file table.
#[test]
fn existing_data_requires_current_session_ownership() {
    block_on(async {
        let alice = key('a', "alice@example.test", "dev");
        let bob = key('a', "bob@example.test", "dev");
        for owner in [&alice, &bob] {
            let db = fresh_database().await;
            let records = DoSqlStore::new(db.clone(), "agent_rpc");
            records.init_schema().await.unwrap();
            seed_instance(db.as_ref(), owner).await;
            let name = if owner == &alice {
                "memory:unknown"
            } else {
                "memory:build"
            };
            records.set(name, 7).await.unwrap();
            let manager = provider(db.clone(), &alice);
            assert!(matches!(
                manager.initialize().await,
                Err(AgentStoreError::InvalidPair)
            ));
            assert!(!records.exists("deployment-binding").await.unwrap());
            assert_eq!(records.get::<i32>(name).await.unwrap(), Some(7));
            assert!(db
                .query(
                    "SELECT name FROM sqlite_master WHERE name = 'agent_files_kv'",
                    &[]
                )
                .await
                .unwrap()
                .is_empty());
        }
    });
}

// WHY: A first request can stop before it saves both bindings.
// WHAT: A restart must not publish the half-created pair.
#[test]
fn interrupted_initialization_never_repairs_missing_bindings() {
    block_on(async {
        let key = key('a', "alice@example.test", "dev");
        let db = fresh_database().await;
        let records = DoSqlStore::new(db.clone(), "agent_rpc");
        records.init_schema().await.unwrap();
        let files = DoSqlStore::new(db.clone(), "agent_files");
        files.init_schema().await.unwrap();
        let manager = provider(db, &key);
        assert!(matches!(
            manager.initialize().await,
            Err(AgentStoreError::InvalidPair)
        ));
        assert!(!records.exists("deployment-binding").await.unwrap());
        assert!(!files.exists("deployment-binding").await.unwrap());
    });
}
