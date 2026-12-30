//! Acceptance scenarios for `PromiseDocument::Cas` wire round-trips over
//! Connect Remote Procedure Call (`ConnectRPC`) and plain Hypertext Transfer Protocol (HTTP) JSON.

use super::valtron;
use crate::infra::{ActorRole, InProcessDriver, PlainHttpJsonDriver, PromiseTransportDriver};
use core::future::Future;
use core::ops::{Deref, DerefMut};
use ewe_specs::{scenario, specification, AsyncFixture};
use foundation_compact::crypto::Blake3Hasher;
use foundation_core::durable::promises::shared::{
    CasDigest, CasDocumentRef, CreatePromiseRequest, Promise, PromiseConfig, PromiseDocument,
    PromisePayload, UpdateDocumentRequest,
};
use foundation_durables::promises::core::codec::{decode_document, encode_document};
use foundation_durables::promises::proto::v1;
use foundation_durables::promises::{PromiseServerConfig, PromiseServerError};
use std::collections::BTreeMap;

fn sample_cas_ref(
    manifest_seed: &[u8],
    content_seed: &[u8],
    total_bytes: u64,
    chunk_count: u32,
    namespace: Option<&str>,
) -> CasDocumentRef {
    let mut attributes = BTreeMap::new();
    attributes.insert(String::from("origin"), String::from("story15"));
    CasDocumentRef {
        manifest_digest: CasDigest::from_bytes(Blake3Hasher::hash_bytes(manifest_seed)),
        content_digest: CasDigest::from_bytes(Blake3Hasher::hash_bytes(content_seed)),
        total_bytes,
        chunk_count,
        content_type: String::from("application/octet-stream"),
        namespace: namespace.map(str::to_owned),
        attributes,
    }
}

/// DSL fixture driving `ConnectRPC` and HTTP/JSON `PromiseDocument::Cas` scenarios.
#[derive(Default)]
pub struct CasDocumentsServerDsl {
    connect_driver: InProcessDriver,
    http_driver: PlainHttpJsonDriver,
    connect_created: Option<Promise>,
    connect_fetched: Option<Promise>,
    connect_updated: Option<Promise>,
    http_created_status: Option<u16>,
    http_fetched_doc: Option<PromiseDocument>,
    http_updated_doc: Option<PromiseDocument>,
    expected_initial: Option<CasDocumentRef>,
    expected_updated: Option<CasDocumentRef>,
}

/// Async fixture wrapper for `ewe_specs`.
pub struct CasDocumentsServerFixture {
    dsl: CasDocumentsServerDsl,
}

impl AsyncFixture for CasDocumentsServerFixture {
    type ProtocolDriver = CasDocumentsServerDsl;

    fn setup() -> impl Future<Output = Self> {
        core::future::ready(Self {
            dsl: CasDocumentsServerDsl::default(),
        })
    }

    fn protocol_driver(&mut self) -> &mut Self::ProtocolDriver {
        &mut self.dsl
    }

    fn shutdown(self) -> impl Future<Output = ()> {
        core::future::ready(())
    }
}

/// Executable specification for `PromiseDocument::Cas` over `ConnectRPC` and HTTP/JSON.
pub struct CasDocumentsServerSpec<'a> {
    dsl: &'a mut CasDocumentsServerDsl,
}

impl Deref for CasDocumentsServerSpec<'_> {
    type Target = CasDocumentsServerDsl;

    fn deref(&self) -> &Self::Target {
        self.dsl
    }
}

impl DerefMut for CasDocumentsServerSpec<'_> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        self.dsl
    }
}

impl CasDocumentsServerDsl {
    fn given_promise_servers(&mut self) {
        self.http_driver
            .reconfigure(PromiseConfig::default(), PromiseServerConfig::default());
    }

    async fn when_client_round_trips_cas_document_over_connectrpc(&mut self) {
        let now = self.connect_driver.harness().now_ms();
        let initial_ref = sample_cas_ref(b"rpc-m1", b"rpc-c1", 65_536, 1, Some("rpc-ns"));
        let updated_ref = sample_cas_ref(b"rpc-m2", b"rpc-c2", 0, 0, None);
        self.expected_initial = Some(initial_ref.clone());
        self.expected_updated = Some(updated_ref.clone());

        let create_req = self.connect_driver.harness().sign(
            ActorRole::Requester,
            CreatePromiseRequest {
                unique_name: String::from("rpc_cas_promise"),
                root_scope: String::from("rpc_cas_promise"),
                parent: None,
                parent_fence: None,
                detached: false,
                action_name: String::from("store_cas"),
                version: Some(String::from("1.0.0")),
                data: PromisePayload::text("rpc-cas"),
                metadata: BTreeMap::new(),
                start_at: None,
                deadline: Some(now + 60_000),
                document: PromiseDocument::Cas(initial_ref),
                quarantine_policy: None,
                ancestry_group_id: None,
                awaiting_trigger: false,
                scope: None,
            },
        );
        let created = self
            .connect_driver
            .create_promise(create_req)
            .await
            .expect("ConnectRPC create_promise with CAS document")
            .into_promise();
        let fetched = self
            .connect_driver
            .get_by_id(created.id)
            .await
            .expect("ConnectRPC get_by_id")
            .expect("promise exists");
        let update_req = self.connect_driver.harness().sign(
            ActorRole::Requester,
            UpdateDocumentRequest {
                promise_id: created.id,
                expected_fence: None,
                expected_document_version: 0,
                document: PromiseDocument::Cas(updated_ref),
            },
        );
        let updated = self
            .connect_driver
            .update_document(update_req)
            .await
            .expect("ConnectRPC update_document with CAS document");

        self.connect_created = Some(created);
        self.connect_fetched = Some(fetched);
        self.connect_updated = Some(updated);
    }

    fn then_connectrpc_preserves_cas_document_and_rejects_short_digests(&self) {
        let initial = self.expected_initial.as_ref().expect("initial cas ref");
        let updated_ref = self.expected_updated.as_ref().expect("updated cas ref");
        assert_eq!(
            self.connect_created.as_ref().map(|p| &p.document),
            Some(&PromiseDocument::Cas(initial.clone()))
        );
        assert_eq!(
            self.connect_fetched.as_ref().map(|p| &p.document),
            Some(&PromiseDocument::Cas(initial.clone()))
        );
        assert_eq!(
            self.connect_updated.as_ref().map(|p| &p.document),
            Some(&PromiseDocument::Cas(updated_ref.clone()))
        );

        let wire = encode_document(&PromiseDocument::Cas(initial.clone()));
        let decoded = decode_document(wire).expect("codec round-trip");
        assert_eq!(decoded, PromiseDocument::Cas(initial.clone()));

        let bad_wire = v1::PromiseDocument {
            kind: Some(v1::promise_document::Kind::from(v1::CasDocumentRef {
                manifest_digest: vec![1, 2, 3],
                content_digest: vec![0; 32],
                total_bytes: 10,
                chunk_count: 1,
                content_type: String::from("application/octet-stream"),
                ..Default::default()
            })),
            ..Default::default()
        };
        let err = decode_document(bad_wire).expect_err("short digest must fail");
        assert!(matches!(err, PromiseServerError::InvalidRequest(_)));
    }

    async fn when_client_round_trips_cas_document_over_http_json(&mut self) {
        let now = self.http_driver.harness().now_ms();
        let initial_ref = sample_cas_ref(b"http-m1", b"http-c1", 16_384, 1, Some("http-ns"));
        let updated_ref = sample_cas_ref(b"http-m2", b"http-c2", 32_768, 2, Some("http-ns-2"));
        self.expected_initial = Some(initial_ref.clone());
        self.expected_updated = Some(updated_ref.clone());

        let create_req = self.http_driver.harness().sign(
            ActorRole::Requester,
            CreatePromiseRequest {
                unique_name: String::from("http_cas_promise"),
                root_scope: String::from("http_cas_promise"),
                parent: None,
                parent_fence: None,
                detached: false,
                action_name: String::from("store_cas"),
                version: Some(String::from("1.0.0")),
                data: PromisePayload::text("http-cas"),
                metadata: BTreeMap::new(),
                start_at: None,
                deadline: Some(now + 60_000),
                document: PromiseDocument::Cas(initial_ref),
                quarantine_policy: None,
                ancestry_group_id: None,
                awaiting_trigger: false,
                scope: None,
            },
        );
        let create_body = serde_json::to_vec(&create_req).expect("serialize create_promise");
        let create_resp = self
            .http_driver
            .request("POST", "/v1/promises", None, &create_body)
            .await;
        self.http_created_status = Some(create_resp.status);
        let created_json: serde_json::Value =
            serde_json::from_slice(&create_resp.body).expect("parse create response");
        let promise_id_str = created_json["promise"]["id"]
            .as_str()
            .expect("promise id")
            .to_owned();
        let promise_id = promise_id_str.parse().expect("valid uuid");

        let get_resp = self
            .http_driver
            .request("GET", &format!("/v1/promises/{promise_id_str}"), None, b"")
            .await;
        assert_eq!(get_resp.status, 200);
        let fetched_json: serde_json::Value =
            serde_json::from_slice(&get_resp.body).expect("parse get promise response");
        let fetched: Promise =
            serde_json::from_value(fetched_json["promise"].clone()).expect("parse get promise");
        self.http_fetched_doc = Some(fetched.document);

        let update_req = self.http_driver.harness().sign(
            ActorRole::Requester,
            UpdateDocumentRequest {
                promise_id: foundation_core::durable::promises::shared::PromiseId::from_uuid(
                    promise_id,
                ),
                expected_fence: None,
                expected_document_version: 0,
                document: PromiseDocument::Cas(updated_ref),
            },
        );
        let update_body = serde_json::to_vec(&update_req).expect("serialize update_document");
        let update_resp = self
            .http_driver
            .request(
                "PUT",
                &format!("/v1/promises/{promise_id_str}/document"),
                None,
                &update_body,
            )
            .await;
        assert_eq!(update_resp.status, 200);
        let updated_json: serde_json::Value =
            serde_json::from_slice(&update_resp.body).expect("parse updated promise response");
        let updated: Promise =
            serde_json::from_value(updated_json["promise"].clone()).expect("parse updated promise");
        self.http_updated_doc = Some(updated.document);
    }

    fn then_http_json_preserves_cas_document(&self) {
        assert_eq!(self.http_created_status, Some(200));
        assert_eq!(
            self.http_fetched_doc.as_ref(),
            self.expected_initial
                .clone()
                .map(PromiseDocument::Cas)
                .as_ref()
        );
        assert_eq!(
            self.http_updated_doc.as_ref(),
            self.expected_updated
                .clone()
                .map(PromiseDocument::Cas)
                .as_ref()
        );
    }
}

#[specification(tests = cas_documents_server_cases, async_fixture)]
impl<'a> CasDocumentsServerSpec<'a> {
    pub(crate) fn new(fixture: &'a mut CasDocumentsServerFixture) -> Self {
        Self {
            dsl: &mut fixture.dsl,
        }
    }

    #[scenario]
    #[valtron::test]
    pub async fn connectrpc_round_trips_cas_document_and_rejects_invalid_digests(&mut self) {
        self.given_promise_servers();
        self.when_client_round_trips_cas_document_over_connectrpc()
            .await;
        self.then_connectrpc_preserves_cas_document_and_rejects_short_digests();
    }

    #[scenario]
    #[valtron::test]
    pub async fn http_json_round_trips_cas_document_create_get_and_update(&mut self) {
        self.given_promise_servers();
        self.when_client_round_trips_cas_document_over_http_json()
            .await;
        self.then_http_json_preserves_cas_document();
    }
}

cas_documents_server_cases!(cas_documents_server, CasDocumentsServerFixture);
