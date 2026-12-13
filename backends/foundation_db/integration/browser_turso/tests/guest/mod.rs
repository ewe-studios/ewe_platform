//! Run the Turso storage contract inside a real browser.

#![cfg(target_arch = "wasm32")]

use foundation_db::{
    wasm::browser_turso::BrowserTursoStore, DataValue, FromDataValue, QueryStore, SqlRow,
    StorageError, StorageResult,
};
use futures_lite::StreamExt;
use wasm_bindgen::prelude::*;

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
