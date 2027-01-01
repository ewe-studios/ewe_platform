//! Command Line Interface (CLI) entry point for `foundation_keychain`.
//!
//! Starts the valtron pool, opens the database, applies the schema,
//! and serves the Bitwarden Application Programming Interface (API).
//! Reads `LISTEN_ADDR` (default `0.0.0.0:8080`) and `KEYCHAIN_DB`
//! (default `/data/keychain.db`).

/// Run the native `foundation_keychain` server process.
///
/// # Panics
///
/// Panics if the database cannot open, the schema fails to apply,
/// or the listen address cannot bind.
#[cfg(not(target_family = "wasm"))]
pub fn run_main() {
    use std::sync::Arc;

    use foundation_core::valtron::{block_on_future, initialize_pool, BlockingFutureExt};
    use foundation_db::core::storage_provider::QueryStore;
    use foundation_db::{StorageBackend, StorageProvider};
    use foundation_http::native::server::{HttpServer, ServerConfig};
    use foundation_http::ShutdownSignal;

    use crate::core::store::apply_schema;
    use crate::server::native::KeychainServer;
    use crate::KeychainContext;

    if std::env::args()
        .nth(1)
        .is_some_and(|arg| arg == "--help" || arg == "-h")
    {
        println!("Usage: ewe_keychain");
        println!();
        println!("Serve the Bitwarden-compatible vault API.");
        println!("Environment variables:");
        println!("  LISTEN_ADDR  Address to bind (default: 0.0.0.0:8080)");
        println!("  KEYCHAIN_DB  Database path or URL (default: /data/keychain.db)");
        return;
    }

    // Start the valtron multi-worker pool for the process lifetime.
    let _pool = initialize_pool(0x5eed, None);

    let db_url = std::env::var("KEYCHAIN_DB").unwrap_or_else(|_| "/data/keychain.db".to_string());
    let addr = std::env::var("LISTEN_ADDR").unwrap_or_else(|_| "0.0.0.0:8080".to_string());

    let ctx = foundation_core::env::host();
    let provider = BlockingFutureExt::block({
        let url = db_url.clone();
        let backend_ctx = ctx.clone();
        async move {
            StorageProvider::new(StorageBackend::Turso {
                url,
                ctx: backend_ctx.into(),
            })
            .await
        }
    })
    .expect("open keychain database");
    let db: Arc<dyn QueryStore> = Arc::new(provider);

    let schema_db = Arc::clone(&db);
    block_on_future(async move { apply_schema(schema_db.as_ref()).await })
        .expect("apply keychain schema");

    let app = KeychainServer::new(KeychainContext::new(db, ctx)).http_app();
    let listener = std::net::TcpListener::bind(&addr).expect("bind listen address");
    let shutdown = Arc::new(ShutdownSignal::new());
    let server = HttpServer::with_config(app, &addr, ServerConfig::defaults());

    println!("foundation_keychain serving the Bitwarden API on {addr} (db: {db_url})");
    server.serve_with_listener(&listener, &shutdown);
}

/// No-op entry point on WebAssembly (WASM) targets.
#[cfg(target_family = "wasm")]
pub fn run_main() {}
