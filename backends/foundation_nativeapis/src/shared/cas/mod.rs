//! Cross-platform Content-Addressable Storage (CAS) adapters over shared VFS object stores.

#[cfg(feature = "vfs-object")]
pub mod object_store;

#[cfg(feature = "vfs-object")]
pub use object_store::ObjectStoreCasBackend;
