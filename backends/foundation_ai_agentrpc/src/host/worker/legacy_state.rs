//! Move agent records from the former sandbox object to the agent object.

use futures::{stream, StreamExt};
use serde::{Deserialize, Serialize};
use worker::{Env, Error, Request, Response, SqlStorage, SqlStorageValue, State};

const LEGACY_AGENT_SCOPE_HEADER: &str = "x-ewe-agent-migration-scope";
/// The private endpoint that reads the old agent records.
pub const LEGACY_AGENT_STATE_PATH: &str = "/internal/legacy-agent-state";

const MIGRATION_KEY: &str = "agent_state_migrated";

/// Each list follows the column order that the importer uses.
const TABLES: &[(&str, &[&str])] = &[
    (
        "agent_instances",
        &[
            "scope",
            "name",
            "model",
            "session_id",
            "system_prompt",
            "max_tokens",
            "temperature",
            "created_ms",
            "turns",
            "text_delivery",
        ],
    ),
    (
        "agent_rpc_kv",
        &["key", "value", "created_at", "updated_at"],
    ),
    (
        "documents",
        &[
            "id",
            "collection_key",
            "doc_id",
            "content",
            "metadata",
            "created_at",
            "title",
            "summary",
            "record_type",
            "r2_key",
        ],
    ),
];

#[derive(Serialize, Deserialize)]
enum Frame {
    Row {
        table: usize,
        values: Vec<Option<String>>,
    },
    Done,
}

/// Stream the source rows in a format that preserves SQL nulls and integers.
///
/// # Errors
/// Returns an error when the stored rows cannot be read or encoded.
pub fn export(state: &State, request: &Request) -> worker::Result<Response> {
    let Some(scope) = request.headers().get(LEGACY_AGENT_SCOPE_HEADER)? else {
        return Response::error("the agent migration scope is absent", 403);
    };
    let sql = state.storage().sql();
    if sql
        .exec("PRAGMA table_info(agent_instances)", None)?
        .raw()
        .next()
        .transpose()?
        .is_none()
    {
        return Response::from_stream(stream::iter([encode(&Frame::Done)]));
    }
    let owners = sql.exec(
        "SELECT 1 FROM agent_instances WHERE scope <> ? LIMIT 1",
        Some(vec![scope.clone().into()]),
    )?;
    if owners.raw().next().transpose()?.is_some() {
        return Response::error("the old agent belongs to another owner", 403);
    }
    let mut tables = Vec::new();
    for (table, (name, columns)) in TABLES.iter().enumerate() {
        let mut schema = sql
            .exec(&format!("PRAGMA table_info({name})"), None)?
            .raw()
            .peekable();
        if schema.peek().is_none() {
            continue;
        }
        let present: Vec<_> = schema
            .map(|row| {
                let row = row?;
                match row.get(1) {
                    Some(SqlStorageValue::String(name)) => Ok(name.clone()),
                    _ => Err(Error::RustError("a column has no name".to_string())),
                }
            })
            .collect::<worker::Result<_>>()?;
        let expressions: Vec<_> = columns
            .iter()
            .map(|column| match *column {
                "text_delivery" if !present.iter().any(|name| name == column) => {
                    "'delta'".to_string()
                }
                "temperature" => {
                    "CASE WHEN temperature IS NOT NULL THEN printf('%!.26g', temperature) END"
                        .to_string()
                }
                _ => format!("CAST({column} AS TEXT)"),
            })
            .collect();
        let filter = match *name {
            "agent_instances" => "scope = ?",
            "agent_rpc_kv" => {
                "key IN (SELECT 'memory:' || session_id FROM agent_instances WHERE scope = ?)"
            }
            _ => "collection_key IN (SELECT session_id FROM agent_instances WHERE scope = ?)",
        };
        let cursor = sql.exec(
            &format!(
                "SELECT {} FROM {name} WHERE {filter}",
                expressions.join(", ")
            ),
            Some(vec![scope.clone().into()]),
        )?;
        tables.push((table, cursor.raw()));
    }

    let frames = tables.into_iter().flat_map(|(table, rows)| {
        rows.map(move |row| {
            let values = row?
                .into_iter()
                .map(|value| match value {
                    SqlStorageValue::String(value) => Ok(Some(value)),
                    SqlStorageValue::Null => Ok(None),
                    _ => Err(Error::RustError(
                        "an agent row value is not text".to_string(),
                    )),
                })
                .collect::<worker::Result<_>>()?;
            encode(&Frame::Row { table, values })
        })
    });
    Response::from_stream(stream::iter(
        frames.chain(std::iter::once(encode(&Frame::Done))),
    ))
}

fn encode(frame: &Frame) -> worker::Result<Vec<u8>> {
    let mut bytes = serde_json::to_vec(frame)?;
    bytes.push(b'\n');
    Ok(bytes)
}

/// Import before serving the first call. The marker persists across restarts.
pub(super) async fn import(
    state: &State,
    env: &Env,
    source_binding: &str,
    name: &str,
    scope: &str,
    max_row_bytes: usize,
) -> worker::Result<bool> {
    let storage = state.storage();
    if storage.get::<bool>(MIGRATION_KEY).await?.unwrap_or(false) {
        return Ok(true);
    }
    let headers = worker::Headers::new();
    headers.set(LEGACY_AGENT_SCOPE_HEADER, scope)?;
    let mut init = worker::RequestInit::new();
    init.with_headers(headers);
    let request = Request::new_with_init(
        &format!("https://sandbox.rpc{LEGACY_AGENT_STATE_PATH}"),
        &init,
    )?;
    let mut response = env
        .durable_object(source_binding)?
        .get_by_name(name)?
        .fetch_with_request(request)
        .await?;
    if response.status_code() == 403 {
        return Ok(false);
    }
    if response.status_code() != 200 {
        return Err(Error::RustError(format!(
            "the old agent object answered {}",
            response.status_code()
        )));
    }

    let sql = storage.sql();
    let mut body = response.stream()?;
    let mut line = Vec::new();
    let mut done = false;
    while let Some(chunk) = body.next().await {
        let chunk = chunk?;
        for part in chunk.split_inclusive(|byte| *byte == b'\n') {
            if done || line.len().saturating_add(part.len()) > max_row_bytes {
                return Err(Error::RustError(
                    "an agent migration row is invalid".to_string(),
                ));
            }
            line.extend_from_slice(part);
            if part.ends_with(b"\n") {
                match serde_json::from_slice(&line)? {
                    Frame::Row { table, values } => insert(&sql, table, values)?,
                    Frame::Done => done = true,
                }
                line.clear();
            }
        }
    }
    if !done {
        return Err(Error::RustError(
            "the agent migration stream ended early".to_string(),
        ));
    }
    storage.put(MIGRATION_KEY, true).await?;
    Ok(true)
}

fn insert(sql: &SqlStorage, table: usize, values: Vec<Option<String>>) -> worker::Result<()> {
    let (name, columns) = TABLES
        .get(table)
        .filter(|(_, columns)| columns.len() == values.len())
        .ok_or_else(|| Error::RustError("the agent migration table is invalid".to_string()))?;
    let parameters = vec!["?"; columns.len()].join(", ");
    let values = values
        .into_iter()
        .map(SqlStorageValue::from)
        .collect::<Vec<_>>();
    sql.exec(
        &format!(
            "INSERT OR IGNORE INTO {name} ({}) VALUES ({parameters})",
            columns.join(", ")
        ),
        Some(values),
    )?;
    Ok(())
}
