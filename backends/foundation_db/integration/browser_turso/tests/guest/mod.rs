//! Run the Turso storage contract inside a real browser.

#![cfg(target_arch = "wasm32")]

use std::time::Duration;

use foundation_db::{
    wasm::browser_turso::{BrowserTursoConfig, BrowserTursoStore},
    DataValue, FromDataValue, QueryStore, SqlRow, StorageError, StorageResult,
};
use futures_lite::StreamExt;
use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::{js_sys::Promise, JsFuture};
use web_sys::Element;

const ABOVE_SAFE_INTEGER: i64 = i64::MAX;
const BELOW_SAFE_INTEGER: i64 = i64::MIN;
const BINARY: &[u8] = &[0, 128, 255];
const LEGACY_VIEW: &str = r#"{"selected":"local-image","position":0,"theme":"dark"}"#;

#[wasm_bindgen(start)]
fn start() -> Result<(), JsValue> {
    let window = web_sys::window().ok_or("The browser window is missing.")?;
    let path = window.location().pathname()?;
    let receipt = window
        .document()
        .and_then(|document| document.get_element_by_id("receipt"))
        .ok_or("The browser receipt is missing.")?;
    wasm_bindgen_futures::spawn_local(async move {
        let result = match path.as_str() {
            "/write" => write().await,
            "/reopen" => reopen().await,
            "/tabs/init" => create_shared_table().await,
            "/tabs/hold" => hold_shared_cursor(&receipt, Duration::from_secs(30)).await,
            "/tabs/idle" => hold_shared_cursor(&receipt, Duration::from_secs(2)).await,
            "/tabs/timeout" => verify_lock_timeout().await,
            "/tabs/first" => advance_shared_value(2, 4).await,
            "/tabs/second" => advance_shared_value(4, 6).await,
            "/tabs/recover" => recover_shared_value().await,
            _ => Err(failure("Unknown Turso contract route.")),
        };
        let message = match result {
            Ok(()) => "passed".to_owned(),
            Err(error) => format!("failed: {error}"),
        };
        receipt.set_text_content(Some(&message));
    });
    Ok(())
}

async fn write() -> StorageResult<()> {
    require(
        BrowserTursoStore::connect(":memory:", "/turso/main.es.js")
            .await
            .is_err(),
        "The store accepted a memory database.",
    )?;
    require(
        matches!(
            BrowserTursoStore::connect("unavailable.sqlite3", "/turso/missing.js").await,
            Err(StorageError::Connection(_))
        ),
        "The store opened a connection without the Turso module.",
    )?;
    let db = open().await?;
    verify_legacy(&db).await?;
    db.execute_batch(
        "CREATE TABLE browser_turso_contract (
           id INTEGER PRIMARY KEY, amount INTEGER NOT NULL, payload BLOB,
           label TEXT NOT NULL, fraction REAL NOT NULL, absent TEXT
         );
         CREATE TABLE rollback_receipts (id INTEGER PRIMARY KEY)",
    )
    .await?;
    for (id, amount) in [(1, ABOVE_SAFE_INTEGER), (2, BELOW_SAFE_INTEGER)] {
        let count = db
            .execute(
                "INSERT INTO browser_turso_contract VALUES (?, ?, ?, ?, ?, ?)",
                &[
                    DataValue::Integer(id),
                    DataValue::Integer(amount),
                    DataValue::Blob(BINARY.to_vec()),
                    DataValue::Text("café".into()),
                    DataValue::Real(3.0),
                    DataValue::Null,
                ],
            )
            .await?;
        require(count == 1, "Turso returned the wrong write count.")?;
    }
    verify_values(&db).await?;
    verify_stream_failure(&db).await?;

    let mut early = db
        .query("SELECT id FROM browser_turso_contract ORDER BY id", &[])
        .await?;
    require(
        early.next().await.transpose()?.is_some(),
        "The stream did not yield the first row.",
    )?;
    drop(early);
    db.execute("INSERT INTO rollback_receipts VALUES (3)", &[])
        .await?;

    let insert = "INSERT INTO rollback_receipts VALUES (?)".to_owned();
    let result = db
        .execute_batch_statements(&[
            (insert.clone(), vec![DataValue::Integer(4)]),
            (insert, vec![DataValue::Integer(3)]),
        ])
        .await;
    require(result.is_err(), "Turso accepted a duplicate primary key.")?;
    verify_rollback(&db).await?;
    db.close().await
}

async fn reopen() -> StorageResult<()> {
    let db = open().await?;
    verify_legacy(&db).await?;
    verify_values(&db).await?;
    verify_rollback(&db).await?;
    db.close().await
}

async fn create_shared_table() -> StorageResult<()> {
    let db = open().await?;
    db.execute_batch("CREATE TABLE shared (id INTEGER PRIMARY KEY, value INTEGER NOT NULL);")
        .await?;
    db.execute("INSERT INTO shared VALUES (1, 2), (2, 0)", &[])
        .await?;
    db.close().await
}

async fn hold_shared_cursor(receipt: &Element, lease: Duration) -> StorageResult<()> {
    let button = receipt
        .owner_document()
        .and_then(|document| document.get_element_by_id("check-expiry"))
        .ok_or_else(|| failure("The cursor fixture control is missing."))?;
    let click = Promise::new(&mut |resolve, reject| {
        let callback = Closure::once_into_js(move || {
            let result = resolve.call0(&JsValue::UNDEFINED);
            assert!(result.is_ok(), "Resolve the browser fixture action.");
        });
        if let Err(error) =
            button.add_event_listener_with_callback("click", callback.unchecked_ref())
        {
            let result = reject.call1(&JsValue::UNDEFINED, &error);
            assert!(result.is_ok(), "Reject the browser fixture action.");
        }
    });
    let db = open_with(BrowserTursoConfig::default().cursor_idle_timeout(lease)).await?;
    let mut rows = db
        .query("SELECT value FROM shared ORDER BY id", &[])
        .await?;
    require(
        rows.next().await.transpose()?.is_some(),
        "Turso could not hold the first row of a shared cursor.",
    )?;
    receipt.set_text_content(Some("holding"));
    JsFuture::from(click)
        .await
        .map_err(|error| failure(&format!("Wait for the browser fixture action: {error:?}")))?;
    require(
        matches!(rows.next().await, Some(Err(StorageError::Backend(message))) if message.contains("expired while idle")),
        "An expired cursor did not report its error.",
    )?;
    drop(rows);
    db.close().await
}

async fn verify_lock_timeout() -> StorageResult<()> {
    let result =
        open_with(BrowserTursoConfig::default().lock_timeout(Duration::from_millis(100))).await;
    require(
        matches!(result, Err(StorageError::Connection(message)) if message.contains("Timed out waiting")),
        "A busy tab did not report the database lock timeout.",
    )
}

async fn advance_shared_value(before: i64, after: i64) -> StorageResult<()> {
    let first = open().await?;
    let second = open().await?;
    require(
        shared_value(&first).await? == before,
        "A new tab read the wrong committed value.",
    )?;

    let mut single_row = first
        .query("SELECT value FROM shared WHERE id = 1", &[])
        .await?;
    require(
        single_row.next().await.transpose()?.is_some(),
        "The read returned no row.",
    )?;
    drop(single_row);
    let add = (
        "UPDATE shared SET value = value + 1 WHERE id = 1".to_owned(),
        Vec::new(),
    );
    let duplicate = ("INSERT INTO shared VALUES (1, -1)".to_owned(), Vec::new());
    let bad = [add.clone(), duplicate];
    let good = [add.clone(), add];
    let (rolled_back, committed) = futures_lite::future::zip(
        first.execute_batch_statements(&bad),
        second.execute_batch_statements(&good),
    )
    .await;
    require(
        rolled_back.is_err(),
        "A batch that violated a key constraint succeeded.",
    )?;
    committed?;
    require(
        shared_value(&first).await? == after && shared_value(&second).await? == after,
        "The two stores did not observe the committed transaction after rollback.",
    )?;
    first.close().await?;
    second.close().await
}

async fn recover_shared_value() -> StorageResult<()> {
    let db = open().await?;
    require(
        shared_value(&db).await? == 6,
        "Restart changed committed rows.",
    )?;
    db.execute("UPDATE shared SET value = value + 1 WHERE id = 1", &[])
        .await?;
    require(
        shared_value(&db).await? == 7,
        "Recovery did not release the file for writing.",
    )?;
    db.close().await
}

async fn shared_value(db: &BrowserTursoStore) -> StorageResult<i64> {
    one(db, "SELECT value FROM shared WHERE id = 1", &[])
        .await?
        .get::<i64>(0)
}

async fn open_with(config: BrowserTursoConfig) -> StorageResult<BrowserTursoStore> {
    BrowserTursoStore::connect_with_config("ewe-gallery.sqlite3", "/turso/main.es.js", config).await
}

async fn open() -> StorageResult<BrowserTursoStore> {
    BrowserTursoStore::connect("ewe-gallery.sqlite3", "/turso/main.es.js").await
}

async fn verify_legacy(db: &BrowserTursoStore) -> StorageResult<()> {
    let row = one(
        db,
        "SELECT saved.state, image.name
         FROM gallery_view AS saved JOIN gallery_image AS image USING (gallery)
         WHERE saved.gallery = ? ORDER BY image.ordinal",
        &[DataValue::Text("legacy".into())],
    )
    .await?;
    require(
        row.get::<String>(0)? == LEGACY_VIEW && row.get::<String>(1)? == "Private Coast",
        "Turso did not retain the earlier Gallery selection, theme and image.",
    )
}

async fn verify_values(db: &BrowserTursoStore) -> StorageResult<()> {
    let mut rows = db
        .query(
            "SELECT amount AS value, payload AS value, label, fraction, absent
             FROM browser_turso_contract ORDER BY id",
            &[],
        )
        .await?;
    for amount in [ABOVE_SAFE_INTEGER, BELOW_SAFE_INTEGER] {
        let row = rows
            .next()
            .await
            .transpose()?
            .ok_or_else(|| failure("Turso omitted a stored row."))?;
        require(
            row.column_count() == 5
                && row.get::<i64>(0)? == amount
                && matches!(row.get::<Value>(1)?.0, DataValue::Blob(bytes) if bytes == BINARY)
                && row.get::<String>(2)? == "café"
                && matches!(row.get::<Value>(3)?.0, DataValue::Real(real) if real.to_bits() == 3.0_f64.to_bits())
                && matches!(row.get::<Value>(4)?.0, DataValue::Null),
            "Turso did not preserve all SQL value types and column positions.",
        )?;
    }
    require(
        rows.next().await.is_none(),
        "Turso returned extra stored rows.",
    )
}

async fn verify_stream_failure(db: &BrowserTursoStore) -> StorageResult<()> {
    let mut rows = db
        .query(
            "SELECT CASE id WHEN 1 THEN amount ELSE abs(amount) END
             FROM browser_turso_contract ORDER BY id",
            &[],
        )
        .await?;
    let row = rows
        .next()
        .await
        .transpose()?
        .ok_or_else(|| failure("The stream did not yield its first successful row."))?;
    require(
        row.get::<i64>(0)? == ABOVE_SAFE_INTEGER,
        "The stream returned the wrong first row.",
    )?;
    require(
        matches!(rows.next().await, Some(Err(StorageError::Backend(_)))),
        "The stream did not report the error from the second row.",
    )
}

async fn verify_rollback(db: &BrowserTursoStore) -> StorageResult<()> {
    let row = one(db, "SELECT COUNT(*), MIN(id) FROM rollback_receipts", &[]).await?;
    require(
        row.get::<i64>(0)? == 1 && row.get::<i64>(1)? == 3,
        "A failed Turso batch left a partial write.",
    )
}

async fn one(db: &BrowserTursoStore, sql: &str, params: &[DataValue]) -> StorageResult<SqlRow> {
    let mut rows = db.query(sql, params).await?;
    let row = rows
        .next()
        .await
        .transpose()?
        .ok_or_else(|| failure("Turso did not return the requested row."))?;
    require(rows.next().await.is_none(), "Turso returned extra rows.")?;
    Ok(row)
}

struct Value(DataValue);

impl FromDataValue for Value {
    fn from_data_value(value: &DataValue) -> StorageResult<Self> {
        Ok(Self(value.clone()))
    }
}

fn require(condition: bool, message: &str) -> StorageResult<()> {
    if condition {
        Ok(())
    } else {
        Err(failure(message))
    }
}

fn failure(message: &str) -> StorageError {
    StorageError::Generic(message.into())
}
