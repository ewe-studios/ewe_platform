//! Shared document store implementations.

pub mod d1r2_document_store;
pub mod memory_document_store;
pub mod sql_document_store;

pub use d1r2_document_store::D1R2DocumentStore;
pub use memory_document_store::MemoryDocumentStore;
pub use sql_document_store::SqlDocumentStore;
