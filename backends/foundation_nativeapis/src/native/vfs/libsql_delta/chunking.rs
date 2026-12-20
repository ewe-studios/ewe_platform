//! Store file contents in ordered `vfs_chunks` rows.

use foundation_context::Ctx;
use libsql_backend::Connection;

use super::types::{libsql_err, range_error};
use crate::shared::vfs::error::{VfsError, VfsResult};

fn check_chunk_size(chunk_size: usize) -> VfsResult<()> {
    if chunk_size == 0 {
        return Err(VfsError::Backend {
            message: "Chunk size must be positive".into(),
        }
        .into());
    }
    Ok(())
}

/// Read the requested range. Missing rows and short chunks represent zero bytes.
pub async fn read_chunk_range_async(
    conn: &Connection,
    ino: i64,
    file_size: u64,
    chunk_size: usize,
    buf: &mut [u8],
    offset: u64,
) -> VfsResult<usize> {
    if offset >= file_size || buf.is_empty() {
        return Ok(0);
    }

    check_chunk_size(chunk_size)?;
    let width = chunk_size as u64;
    let end = offset.saturating_add(buf.len() as u64).min(file_size);
    let read_len = usize::try_from(end - offset).map_err(range_error)?;
    let first = i64::try_from(offset / width).map_err(range_error)?;
    let last = i64::try_from((end - 1) / width).map_err(range_error)?;
    let mut rows = conn
        .query(
            "SELECT chunk_idx, data FROM vfs_chunks WHERE ino = ? AND chunk_idx BETWEEN ? AND ? ORDER BY chunk_idx",
            (ino, first, last),
        )
        .await
        .map_err(libsql_err)?;

    buf[..read_len].fill(0);
    while let Some(row) = rows.next().await.map_err(libsql_err)? {
        let index = u64::try_from(row.get::<i64>(0).map_err(libsql_err)?).map_err(range_error)?;
        let data = row.get::<Vec<u8>>(1).map_err(libsql_err)?;
        let start = index * width;
        let skip = usize::try_from(offset.saturating_sub(start)).map_err(range_error)?;
        let dest = usize::try_from(start.saturating_sub(offset)).map_err(range_error)?;
        if let Some(bytes) = data.get(skip..) {
            let count = (read_len - dest).min(bytes.len()).min(chunk_size - skip);
            buf[dest..dest + count].copy_from_slice(&bytes[..count]);
        }
    }
    Ok(read_len)
}

pub(super) enum Edit<'a> {
    Replace(&'a [u8]),
    Write { offset: u64, data: &'a [u8] },
    Truncate(u64),
}

/// Commit the chunk changes and metadata together. Roll back both on error.
pub(super) async fn edit_file(
    conn: &Connection,
    ino: i64,
    chunk_size: usize,
    edit: Edit<'_>,
    ctx: &Ctx,
) -> VfsResult<()> {
    check_chunk_size(chunk_size)?;
    let transaction = conn.transaction().await.map_err(libsql_err)?;
    match apply_edit(&transaction, ino, chunk_size, edit, ctx).await {
        Ok(()) => transaction.commit().await.map_err(libsql_err)?,
        Err(error) => {
            transaction.rollback().await.map_err(libsql_err)?;
            return Err(error);
        }
    }
    Ok(())
}

async fn apply_edit(
    conn: &Connection,
    ino: i64,
    chunk_size: usize,
    edit: Edit<'_>,
    ctx: &Ctx,
) -> VfsResult<()> {
    let (size, checksum) = match edit {
        Edit::Replace(data) => {
            let size = i64::try_from(data.len()).map_err(range_error)?;
            conn.execute("DELETE FROM vfs_chunks WHERE ino = ?", [ino])
                .await
                .map_err(libsql_err)?;
            for (index, bytes) in data.chunks(chunk_size).enumerate() {
                store_chunk(
                    conn,
                    ino,
                    i64::try_from(index).map_err(range_error)?,
                    bytes.to_vec(),
                )
                .await?;
            }
            (size, blake3::hash(data))
        }
        Edit::Write { offset, data } => {
            let size = write_range(conn, ino, offset, data, chunk_size).await?;
            (size, hash_chunks(conn, ino, size, chunk_size).await?)
        }
        Edit::Truncate(length) => {
            let size = i64::try_from(length).map_err(range_error)?;
            let width = i64::try_from(chunk_size).map_err(range_error)?;
            let (index, remainder) = (size / width, size % width);
            conn.execute(
                "DELETE FROM vfs_chunks WHERE ino = ? AND chunk_idx >= ?",
                (ino, index + i64::from(remainder != 0)),
            )
            .await
            .map_err(libsql_err)?;
            if remainder != 0 {
                conn.execute(
                    "UPDATE vfs_chunks SET data = SUBSTR(data, 1, ?) WHERE ino = ? AND chunk_idx = ?",
                    (remainder, ino, index),
                ).await.map_err(libsql_err)?;
            }
            (size, hash_chunks(conn, ino, size, chunk_size).await?)
        }
    };
    let updated_at = foundation_compact::time::unix_millis(ctx.clock().wall_now());
    conn.execute(
        "UPDATE vfs_dentry SET size = ?, checksum = ?, updated_at = ? WHERE ino = ?",
        (size, checksum.as_bytes().to_vec(), updated_at, ino),
    )
    .await
    .map_err(libsql_err)?;
    Ok(())
}

// Each statement uses three parameters, independent of the file size.
async fn store_chunk(conn: &Connection, ino: i64, index: i64, data: Vec<u8>) -> VfsResult<()> {
    conn.execute(
        "INSERT OR REPLACE INTO vfs_chunks (ino, chunk_idx, data) VALUES (?, ?, ?)",
        (ino, index, data),
    )
    .await
    .map_err(libsql_err)?;
    Ok(())
}

async fn write_range(
    conn: &Connection,
    ino: i64,
    mut offset: u64,
    mut data: &[u8],
    chunk_size: usize,
) -> VfsResult<i64> {
    let end = offset
        .checked_add(data.len() as u64)
        .ok_or_else(|| VfsError::Backend {
            message: "File write exceeds the address range".into(),
        })?;
    let end = i64::try_from(end).map_err(range_error)?;
    let row = conn
        .query("SELECT size FROM vfs_dentry WHERE ino = ?", [ino])
        .await
        .map_err(libsql_err)?
        .next()
        .await
        .map_err(libsql_err)?
        .ok_or_else(|| VfsError::NotFound {
            path: format!("ino={ino}"),
        })?;
    let current = row.get::<i64>(0).map_err(libsql_err)?;
    let size = end.max(current);
    let width = chunk_size as u64;
    while !data.is_empty() {
        let index = i64::try_from(offset / width).map_err(range_error)?;
        let start = usize::try_from(offset % width).map_err(range_error)?;
        let count = data.len().min(chunk_size - start);
        let mut chunk = Vec::new();
        if count != chunk_size {
            let mut rows = conn
                .query(
                    "SELECT data FROM vfs_chunks WHERE ino = ? AND chunk_idx = ?",
                    (ino, index),
                )
                .await
                .map_err(libsql_err)?;
            if let Some(row) = rows.next().await.map_err(libsql_err)? {
                chunk = row.get::<Vec<u8>>(0).map_err(libsql_err)?;
            }
        }
        chunk.resize(chunk.len().max(start + count), 0);
        chunk[start..start + count].copy_from_slice(&data[..count]);
        store_chunk(conn, ino, index, chunk).await?;
        data = &data[count..];
        offset += count as u64;
    }
    Ok(size)
}

/// Hash one chunk at a time, including zero bytes in sparse regions.
async fn hash_chunks(
    conn: &Connection,
    ino: i64,
    size: i64,
    chunk_size: usize,
) -> VfsResult<blake3::Hash> {
    let size = u64::try_from(size).map_err(range_error)?;
    let mut hasher = blake3::Hasher::new();
    let mut buf = vec![0; chunk_size];
    let mut offset = 0;
    while offset < size {
        let count = read_chunk_range_async(conn, ino, size, chunk_size, &mut buf, offset).await?;
        hasher.update(&buf[..count]);
        offset += count as u64;
    }
    Ok(hasher.finalize())
}
