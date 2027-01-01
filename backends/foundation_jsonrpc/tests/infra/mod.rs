//! Shared test infrastructure for `foundation_jsonrpc` acceptance tests.

use foundation_jsonrpc::{
    JsonRpcCodecError, JsonRpcDialect, JsonRpcMessage, JsonRpcPayload,
};

/// Protocol driver for JSON-RPC 2.0 single and batch payload operations.
pub struct JsonRpcBatchDriver {
    dialect: JsonRpcDialect,
    max_batch_size: usize,
    last_decoded: Option<Result<JsonRpcPayload, JsonRpcCodecError>>,
    last_encoded: Option<Result<Vec<u8>, JsonRpcCodecError>>,
}

impl JsonRpcBatchDriver {
    /// Creates a new driver with explicit dialect and batch limit.
    #[must_use]
    pub fn new(dialect: JsonRpcDialect, max_batch_size: usize) -> Self {
        Self {
            dialect,
            max_batch_size,
            last_decoded: None,
            last_encoded: None,
        }
    }

    /// Decodes wire JSON bytes as a single message or batch payload.
    pub fn decode_payload(&mut self, bytes: &[u8]) {
        self.last_decoded = Some(JsonRpcPayload::from_json_slice_payload(
            bytes,
            self.dialect,
            self.max_batch_size,
        ));
    }

    /// Encodes a payload into JSON bytes.
    pub fn encode_payload(&mut self, payload: &JsonRpcPayload) {
        self.last_encoded = Some(payload.to_json_vec_payload());
    }

    /// Returns the last decoded result.
    #[must_use]
    pub fn last_decoded(&self) -> Option<&Result<JsonRpcPayload, JsonRpcCodecError>> {
        self.last_decoded.as_ref()
    }

    /// Returns the last encoded result.
    #[must_use]
    pub fn last_encoded(&self) -> Option<&Result<Vec<u8>, JsonRpcCodecError>> {
        self.last_encoded.as_ref()
    }

    /// Decodes a single message using the legacy single-message API.
    pub fn decode_single_legacy(&self, bytes: &[u8]) -> Result<JsonRpcMessage, JsonRpcCodecError> {
        JsonRpcMessage::from_json_slice_with_dialect(bytes, self.dialect)
    }
}
