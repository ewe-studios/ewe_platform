//! Run the SQLite storage contract inside a real browser.

#![cfg(target_arch = "wasm32")]

mod damage;
mod replay;

use std::time::Duration;

use foundation_db::{
    DataValue, FromDataValue, QueryStore, RusqliteConfig, RusqliteStore, SqlRow, StorageError,
    StorageResult,
};
use futures_lite::StreamExt;
use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::{js_sys::Promise, JsFuture};
use web_sys::Element;

const ABOVE_SAFE_INTEGER: i64 = i64::MAX;
const BELOW_SAFE_INTEGER: i64 = i64::MIN;
const BINARY: &[u8] = &[0, 128, 255];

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
            "/tabs/memory" => memory().await,
            "/tabs/corrupt" => damage::verify().await,
            "/tabs/check" => check_origin().await,
            "/tabs/owner" => owner(&receipt).await,
            "/tabs/follower" => follower(&receipt).await,
            "/write" => write().await,
            "/reopen" => reopen().await,
            "/tabs/init" => create_shared_table().await,
            "/tabs/hold" => hold_shared_cursor(&receipt, Duration::from_secs(30)).await,
            "/tabs/idle" => hold_shared_cursor(&receipt, Duration::from_secs(2)).await,
            "/tabs/timeout" => verify_lock_timeout().await,
            "/tabs/first" => advance_shared_value(2, 4).await,
            "/tabs/second" => advance_shared_value(4, 6).await,
            "/tabs/recover" => recover_shared_value().await,
            _ => Err(failure("Unknown SQLite contract route.")),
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
    let db = open().await?;
    db.execute_batch(
        "CREATE TABLE typed_values (
           id INTEGER PRIMARY KEY, amount INTEGER NOT NULL, payload BLOB,
           label TEXT NOT NULL, fraction REAL NOT NULL, absent TEXT
         );
         CREATE TABLE rollback_receipts (id INTEGER PRIMARY KEY)",
    )
    .await?;
    for (id, amount) in [(1, ABOVE_SAFE_INTEGER), (2, BELOW_SAFE_INTEGER)] {
        let count = db
            .execute(
                "INSERT INTO typed_values VALUES (?, ?, ?, ?, ?, ?)",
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
        require(count == 1, "SQLite returned the wrong write count.")?;
    }
    verify_values(&db).await?;
    verify_stream_failure(&db).await?;

    let mut early = db
        .query("SELECT id FROM typed_values ORDER BY id", &[])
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
    require(result.is_err(), "SQLite accepted a duplicate primary key.")?;
    verify_rollback(&db).await?;
    db.close().await
}

async fn reopen() -> StorageResult<()> {
    let db = open().await?;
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

fn action(receipt: &Element) -> StorageResult<Promise> {
    let button = receipt
        .owner_document()
        .and_then(|document| document.get_element_by_id("check-expiry"))
        .ok_or_else(|| failure("The cursor fixture control is missing."))?;
    let click = Promise::new(&mut |resolve, reject| {
        let callback = Closure::once_into_js(move || {
            let result = resolve.call0(&JsValue::UNDEFINED);
            assert!(result.is_ok(), "Resolve the browser fixture action.");
        });
        let options = web_sys::AddEventListenerOptions::new();
        options.set_once(true);
        if let Err(error) = button.add_event_listener_with_callback_and_add_event_listener_options(
            "click",
            callback.unchecked_ref(),
            &options,
        ) {
            let result = reject.call1(&JsValue::UNDEFINED, &error);
            assert!(result.is_ok(), "Reject the browser fixture action.");
        }
    });
    Ok(click)
}

async fn hold_shared_cursor(receipt: &Element, lease: Duration) -> StorageResult<()> {
    let click = action(receipt)?;
    let db = open_with(config().with_idle_timeout(lease)).await?;
    let mut rows = db
        .query("SELECT value FROM shared ORDER BY id", &[])
        .await?;
    require(
        rows.next().await.transpose()?.is_some(),
        "SQLite could not hold the first row of a shared cursor.",
    )?;
    receipt.set_text_content(Some("holding"));
    JsFuture::from(click)
        .await
        .map_err(|error| failure(&format!("Wait for the browser fixture action: {error:?}")))?;
    require(
        matches!(
            rows.next().await,
            Some(Err(StorageError::RusqliteCursorExpired))
        ),
        "An expired cursor did not report its error.",
    )?;
    drop(rows);
    db.close().await
}

async fn verify_lock_timeout() -> StorageResult<()> {
    let result = open_with(config().with_lock_timeout(Duration::from_millis(100))).await;
    require(
        matches!(result, Err(StorageError::LockTimeout { .. })),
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

async fn shared_value(db: &RusqliteStore) -> StorageResult<i64> {
    one(db, "SELECT value FROM shared WHERE id = 1", &[])
        .await?
        .get::<i64>(0)
}

async fn open_with(config: RusqliteConfig) -> StorageResult<RusqliteStore> {
    RusqliteStore::open(
        config.with_worker_module("/app/rusqlite.js"),
        foundation_core::env::host(),
    )
    .await
}

fn config() -> RusqliteConfig {
    RusqliteConfig::opfs("contract")
}

async fn open() -> StorageResult<RusqliteStore> {
    open_with(config()).await
}

async fn verify_values(db: &RusqliteStore) -> StorageResult<()> {
    let mut rows = db
        .query(
            "SELECT amount AS value, payload AS value, label, fraction, absent
             FROM typed_values ORDER BY id",
            &[],
        )
        .await?;
    for amount in [ABOVE_SAFE_INTEGER, BELOW_SAFE_INTEGER] {
        let row = rows
            .next()
            .await
            .transpose()?
            .ok_or_else(|| failure("SQLite omitted a stored row."))?;
        require(
            row.column_count() == 5
                && row.get::<i64>(0)? == amount
                && matches!(row.get::<Value>(1)?.0, DataValue::Blob(bytes) if bytes == BINARY)
                && row.get::<String>(2)? == "café"
                && matches!(row.get::<Value>(3)?.0, DataValue::Real(real) if real.to_bits() == 3.0_f64.to_bits())
                && matches!(row.get::<Value>(4)?.0, DataValue::Null),
            "SQLite did not preserve all SQL value types and column positions.",
        )?;
    }
    require(
        rows.next().await.is_none(),
        "SQLite returned extra stored rows.",
    )
}

async fn verify_stream_failure(db: &RusqliteStore) -> StorageResult<()> {
    let mut rows = db
        .query(
            "SELECT CASE id WHEN 1 THEN amount ELSE abs(amount) END
             FROM typed_values ORDER BY id",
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

async fn verify_rollback(db: &RusqliteStore) -> StorageResult<()> {
    let row = one(db, "SELECT COUNT(*), MIN(id) FROM rollback_receipts", &[]).await?;
    require(
        row.get::<i64>(0)? == 1 && row.get::<i64>(1)? == 3,
        "A failed SQLite batch left a partial write.",
    )
}

async fn one(db: &RusqliteStore, sql: &str, params: &[DataValue]) -> StorageResult<SqlRow> {
    let mut rows = db.query(sql, params).await?;
    let row = rows
        .next()
        .await
        .transpose()?
        .ok_or_else(|| failure("SQLite did not return the requested row."))?;
    require(rows.next().await.is_none(), "SQLite returned extra rows.")?;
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

async fn memory() -> StorageResult<()> {
    for invalid in [
        RusqliteConfig::file("test"),
        RusqliteConfig::opfs("../invalid"),
    ] {
        require(
            matches!(
                open_with(invalid).await,
                Err(StorageError::RusqliteConfig(_))
            ),
            "Invalid location succeeded.",
        )?;
    }
    let first = open_with(RusqliteConfig::memory().with_queue_capacity(1)).await?;
    let mut cursor = first.query("SELECT 1 UNION ALL SELECT 2", &[]).await?;
    require(
        cursor.next().await.transpose()?.is_some(),
        "Missing first cursor row.",
    )?;
    require(
        matches!(
            first
                .execute("CREATE TABLE unexpected(id INTEGER)", &[])
                .await,
            Err(StorageError::RusqliteQueueFull)
        ),
        "A second request exceeds the configured admission limit.",
    )?;
    drop(cursor);
    let same = first.clone();
    first
        .execute_batch("CREATE TABLE private(id INTEGER); INSERT INTO private VALUES (42);")
        .await?;
    require(
        one(&same, "SELECT id FROM private", &[])
            .await?
            .get::<i64>(0)?
            == 42,
        "The clone lost its table.",
    )?;
    let other = open_with(RusqliteConfig::memory()).await?;
    require(
        one(&other, "SELECT id FROM private", &[]).await.is_err(),
        "Memory stores share state.",
    )?;
    first.close().await?;
    require(
        same.execute("DELETE FROM private", &[]).await.is_err(),
        "The closed clone still works.",
    )?;
    other.close().await
}

async fn check_origin() -> StorageResult<()> {
    let db = open().await?;
    require(
        one(&db, "SELECT COUNT(*) FROM sqlite_schema", &[])
            .await?
            .get::<i64>(0)?
            == 0,
        "The second site sees the first database.",
    )?;
    db.close().await
}

async fn owner(receipt: &Element) -> StorageResult<()> {
    let db = open().await?;
    db.execute_batch(
        "CREATE TEMP TABLE session_marker (id INTEGER);
         INSERT INTO session_marker VALUES (31);
         CREATE TABLE changes(id INTEGER PRIMARY KEY);
         CREATE TABLE writes(value INTEGER);
         INSERT INTO writes VALUES (0);",
    )
    .await?;
    signal(receipt, "owner").await?;
    let mut cursor = db.query("SELECT 1 UNION ALL SELECT 2", &[]).await?;
    require(
        cursor.next().await.transpose()?.is_some(),
        "The owner cannot hold a cursor.",
    )?;
    let mut write = std::pin::pin!(db.execute("UPDATE writes SET value = value + 1", &[]));
    require(
        futures_lite::future::poll_once(&mut write).await.is_none(),
        "The owner bypasses the active cursor.",
    )?;
    signal(receipt, "waiting").await?;
    drop(cursor);
    require(write.await? == 1, "The owner write fails.")?;
    receipt.set_text_content(Some("committed"));
    std::future::pending::<()>().await;
    db.close().await
}

async fn signal(receipt: &Element, label: &str) -> StorageResult<()> {
    let click = action(receipt)?;
    receipt.set_text_content(Some(label));
    JsFuture::from(click)
        .await
        .map_err(|err| failure(&format!("Click failed {err:?}")))?;
    Ok(())
}

async fn follower(receipt: &Element) -> StorageResult<()> {
    let db = open().await?;
    let old_owner = replay::generation()
        .await
        .map_err(|err| replay::binding_error(&err))?;
    require(
        one(&db, "SELECT id FROM session_marker", &[])
            .await?
            .get::<i64>(0)?
            == 31,
        "The tabs use different connections.",
    )?;
    signal(receipt, "follower").await?;
    let mut write = std::pin::pin!(db.execute("UPDATE writes SET value = value + 1", &[]));
    require(
        futures_lite::future::poll_once(&mut write).await.is_none(),
        "The follower bypasses the active cursor.",
    )?;
    receipt.set_text_content(Some("waiting"));
    require(write.await? == 1, "The follower write fails.")?;
    require(
        one(&db, "SELECT value FROM writes", &[])
            .await?
            .get::<i64>(0)?
            == 2,
        "Concurrent writes lose an update.",
    )?;
    let mut stale = db.query("SELECT 1", &[]).await?;
    let mut rows = db
        .query("INSERT INTO changes VALUES (1), (2) RETURNING id", &[])
        .await?;
    require(
        rows.next().await.transpose()?.is_some(),
        "Missing first result.",
    )?;
    signal(receipt, "holding").await?;
    require(
        matches!(
            rows.next().await,
            Some(Err(StorageError::RusqliteOutcomeUnknown))
        ),
        "The owner loss did not invalidate its cursor.",
    )?;
    drop(rows);
    require(
        matches!(stale.next().await, Some(Err(StorageError::Backend(reason))) if reason.contains("owner changed")),
        "The successor accepts a stale cursor.",
    )?;
    let count: i64 = one(&db, "SELECT COUNT(*) FROM changes", &[])
        .await?
        .get(0)?;
    require(matches!(count, 0 | 2), "A partial transaction remains.")?;
    require(
        one(&db, "SELECT id FROM session_marker", &[])
            .await
            .is_err(),
        "The old owner remains.",
    )?;
    require(
        one(&db, "PRAGMA integrity_check", &[])
            .await?
            .get::<String>(0)?
            == "ok",
        "Integrity check fails.",
    )?;
    replay::verify(&db, &old_owner).await?;
    db.close().await
}
