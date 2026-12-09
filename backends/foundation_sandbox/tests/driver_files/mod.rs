//! A private storage root for native driver simulation.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use foundation_nativeapis::native::vfs::NativeFs;

static NEXT_ROOT: AtomicU64 = AtomicU64::new(0);

pub(crate) struct DriverFiles {
    root: PathBuf,
}

impl DriverFiles {
    pub(crate) fn new() -> Self {
        let nonce = NEXT_ROOT.fetch_add(1, Ordering::Relaxed);
        let root = std::env::temp_dir().join(format!("ewe-driver-{}-{nonce}", std::process::id()));
        std::fs::create_dir(&root).expect("the driver storage root");
        Self { root }
    }

    pub(crate) fn native(&self) -> NativeFs {
        NativeFs::new(&self.root).expect("the rooted driver filesystem")
    }

    #[cfg(any(feature = "libkrun", all(target_os = "linux", feature = "firecracker")))]
    pub(crate) fn root(&self) -> &Path {
        &self.root
    }

    fn path(&self, path: impl AsRef<Path>) -> PathBuf {
        let path = path.as_ref();
        self.root.join(path.strip_prefix("/").unwrap_or(path))
    }

    pub(crate) fn insert_file(&self, path: impl AsRef<Path>, bytes: impl AsRef<[u8]>) {
        let path = self.path(path);
        std::fs::create_dir_all(path.parent().expect("the file parent"))
            .expect("the fixture file directory");
        std::fs::write(path, bytes).expect("the fixture file");
    }

    #[cfg(any(feature = "libkrun", all(target_os = "linux", feature = "firecracker")))]
    pub(crate) fn file(&self, path: &Path) -> Option<Vec<u8>> {
        std::fs::read(self.path(path)).ok()
    }

    pub(crate) fn insert_dir(&self, path: impl AsRef<Path>) {
        std::fs::create_dir_all(self.path(path)).expect("the fixture directory");
    }

    pub(crate) fn has_dir(&self, path: &Path) -> bool {
        self.path(path).is_dir()
    }

    #[cfg(any(feature = "libkrun", all(target_os = "linux", feature = "firecracker")))]
    pub(crate) fn has_file(&self, path: &Path) -> bool {
        self.path(path).is_file()
    }

    #[cfg(all(target_os = "linux", feature = "firecracker"))]
    pub(crate) fn set_modified(&self, path: &str, when: std::time::SystemTime) {
        std::fs::File::open(self.path(path))
            .expect("the fixture directory")
            .set_modified(when)
            .expect("the fixture modification time");
    }
}

impl Drop for DriverFiles {
    fn drop(&mut self) {
        if let Err(error) = std::fs::remove_dir_all(&self.root) {
            eprintln!("cannot remove fixture {}: {error}", self.root.display());
        }
    }
}
