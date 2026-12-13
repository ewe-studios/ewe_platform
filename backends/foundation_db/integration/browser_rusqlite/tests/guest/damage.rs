//! Damage only the database in the isolated second site.

use foundation_db::{StorageError, StorageResult};
use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_futures::{
    js_sys::{Reflect, Uint8Array},
    JsFuture,
};
use web_sys::{
    File, FileSystemDirectoryHandle, FileSystemFileHandle, FileSystemWritableFileStream,
};

use super::{failure, open, require, QueryStore};

async fn read(handle: &FileSystemFileHandle) -> Result<Vec<u8>, JsValue> {
    let file: File = JsFuture::from(handle.get_file()).await?.dyn_into()?;
    Ok(Uint8Array::new(&JsFuture::from(file.array_buffer()).await?).to_vec())
}

async fn damage() -> Result<(FileSystemFileHandle, Vec<u8>), JsValue> {
    let window = web_sys::window().ok_or("Missing window.")?;
    let root: FileSystemDirectoryHandle =
        JsFuture::from(window.navigator().storage().get_directory())
            .await?
            .dyn_into()?;
    let folders = root.values();
    let entry = JsFuture::from(folders.next()?).await?;
    let pool: FileSystemDirectoryHandle = Reflect::get(&entry, &"value".into())?.dyn_into()?;
    if !pool.name().starts_with(".foundation-db-") {
        return Err("This site does not contain the private test pool.".into());
    }
    let opaque: FileSystemDirectoryHandle = JsFuture::from(pool.get_directory_handle(".opaque"))
        .await?
        .dyn_into()?;
    let files = opaque.values();
    let magic = b"SQLite format 3\0";
    loop {
        let entry = JsFuture::from(files.next()?).await?;
        if Reflect::get(&entry, &"done".into())?.as_bool() == Some(true) {
            return Err("The fixture database has no SQLite header.".into());
        }
        let handle: FileSystemFileHandle = Reflect::get(&entry, &"value".into())?.dyn_into()?;
        let mut bytes = read(&handle).await?;
        if let Some(offset) = bytes
            .windows(magic.len())
            .position(|window| window == magic)
        {
            // Keep the private pool metadata intact. Damage the SQLite header.
            bytes[offset] = b'X';
            let stream: FileSystemWritableFileStream =
                JsFuture::from(handle.create_writable()).await?.dyn_into()?;
            JsFuture::from(stream.write_with_u8_array(&bytes)?).await?;
            JsFuture::from(stream.close()).await?;
            return Ok((handle, bytes));
        }
    }
}

pub(super) async fn verify() -> StorageResult<()> {
    let db = open().await?;
    db.execute_batch(
        "CREATE TABLE damaged (id INTEGER PRIMARY KEY); INSERT INTO damaged VALUES (1)",
    )
    .await?;
    db.close().await?;
    let (handle, expected) = damage()
        .await
        .map_err(|err| failure(&format!("Damage the fixture file: {err:?}")))?;
    for _ in 0..2 {
        let result = open().await;
        require(
            matches!(&result, Err(StorageError::Backend(reason)) if reason.contains("not a database")),
            &format!("The damaged database did not report its format error: {result:?}"),
        )?;
        let after = read(&handle)
            .await
            .map_err(|err| failure(&format!("Read the damaged file: {err:?}")))?;
        require(
            after == expected,
            "The failed open changes or replaces the damaged database.",
        )?;
    }
    Ok(())
}
