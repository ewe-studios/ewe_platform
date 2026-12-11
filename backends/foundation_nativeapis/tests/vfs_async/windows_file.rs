use std::io::SeekFrom;

use foundation_core::valtron::valtron_test;
use foundation_nativeapis::native::vfs::NativeFs;
use foundation_nativeapis::shared::vfs::{
    AsyncSeekableVfsFile, AsyncVfsFile, AsyncVfsFileSystem, OpenMode,
};

#[valtron_test]
async fn positional_io_does_not_change_the_virtual_cursor() {
    let directory = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join(format!(".native-windows-vfs-{}", std::process::id()));
    std::fs::create_dir(&directory).expect("create native VFS fixture");
    let fs = NativeFs::new(&directory).expect("open native VFS");
    let private = fs
        .create_async("/private".into(), 0o600)
        .await
        .expect("create private file");
    assert_eq!(
        private.metadata_async().await.unwrap().permissions & 0o777,
        0o600
    );
    assert_eq!(
        private.write_at_async(b"123456".to_vec(), 0).await.unwrap(),
        6
    );
    assert_eq!(private.write_at_async(b"AB".to_vec(), 2).await.unwrap(), 2);
    assert_eq!(private.read_at_async(6, 0).await.unwrap(), b"12AB56");
    assert_eq!(private.read_at_async(4, 4).await.unwrap(), b"56");
    drop(private);

    let mut cursor = fs
        .open_seekable_async("/private".into(), OpenMode::ReadWrite)
        .await
        .expect("reopen a private file");
    assert_eq!(cursor.seek_async(SeekFrom::Start(1)).await.unwrap(), 1);
    assert_eq!(cursor.read_at_async(1, 5).await.unwrap(), b"6");
    assert_eq!(cursor.write_at_async(b"Z".to_vec(), 4).await.unwrap(), 1);
    assert_eq!(cursor.position_async(), 1);
    assert_eq!(cursor.seek_async(SeekFrom::Current(1)).await.unwrap(), 2);
    assert_eq!(cursor.read_async(3).await.unwrap(), b"ABZ");
    drop(cursor);
    std::fs::remove_dir_all(directory).expect("remove native VFS fixture");
}
