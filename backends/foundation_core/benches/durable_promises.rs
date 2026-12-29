// Benchmarks build simulated clocks and test signers on purpose.
#![allow(clippy::disallowed_methods)]
#![cfg(all(
    not(target_arch = "wasm32"),
    feature = "valtron",
    feature = "test-clock"
))]

//! Criterion benchmarks for intent-scoped promise naming, compact identifiers,
//! and in-memory durable promise store cycles.

use core::fmt::Write as _;
use core::time::Duration;
use criterion::{black_box, criterion_group, criterion_main, BatchSize, BenchmarkId, Criterion};
use foundation_compact::crypto::{
    ActorPublicKey, ActorSigner, Blake3Hasher, RequestSignature, SignatureVerifier, SigningError,
};
use foundation_context::{Clock, Ctx};
use foundation_core::durable::promises::shared::{
    CompactId, CreateTaskRequest, IntentKey, LockTaskRequest, MemoryPromiseStore, NameLimits,
    NameSegment, PromiseConfig, PromiseDocument, PromiseId, PromiseName, PromisePayload,
    PromiseStore, SettleTaskRequest, SignedRequest, TaskStatus,
};
use foundation_core::valtron::{block_on_future_scoped, SimulatedClock};
use std::collections::BTreeMap;
use std::sync::Arc;

struct BenchIntentKey {
    tenant: &'static str,
    order_id: u64,
    step: &'static str,
}

impl IntentKey for BenchIntentKey {
    fn write_intent_bytes(&self, out: &mut Vec<u8>) {
        out.extend_from_slice(self.tenant.as_bytes());
        out.push(0);
        out.extend_from_slice(&self.order_id.to_be_bytes());
        out.push(0);
        out.extend_from_slice(self.step.as_bytes());
    }
}

struct BenchSigner {
    public_key: ActorPublicKey,
}

impl BenchSigner {
    fn from_name(name: &str) -> Self {
        let key_bytes = Blake3Hasher::hash_bytes(name.as_bytes()).to_vec();
        Self {
            public_key: ActorPublicKey::new(key_bytes),
        }
    }
}

impl ActorSigner for BenchSigner {
    fn public_key(&self) -> &ActorPublicKey {
        &self.public_key
    }

    fn sign(&self, payload: &[u8]) -> Result<RequestSignature, SigningError> {
        let mut combined = Vec::with_capacity(self.public_key.as_bytes().len() + payload.len());
        combined.extend_from_slice(self.public_key.as_bytes());
        combined.extend_from_slice(payload);
        Ok(RequestSignature::new(
            Blake3Hasher::hash_bytes(&combined).to_vec(),
        ))
    }
}

struct BenchVerifier;

impl SignatureVerifier for BenchVerifier {
    fn verify(
        &self,
        public_key: &ActorPublicKey,
        payload: &[u8],
        signature: &RequestSignature,
    ) -> Result<(), SigningError> {
        let mut combined = Vec::with_capacity(public_key.as_bytes().len() + payload.len());
        combined.extend_from_slice(public_key.as_bytes());
        combined.extend_from_slice(payload);
        let expected = Blake3Hasher::hash_bytes(&combined);
        if signature.as_bytes() == expected.as_slice() {
            Ok(())
        } else {
            Err(SigningError::InvalidSignature)
        }
    }
}

fn build_name_at_depth(depth: usize) -> String {
    let mut name = String::from("order-root");
    for idx in 0..depth {
        if idx == 0 {
            name.push('.');
        } else {
            name.push_str("::");
        }
        let _ = write!(name, "step_{idx:02}");
    }
    name
}

fn bench_promise_name_parse(c: &mut Criterion) {
    let limits = NameLimits::in_memory_default();
    let mut group = c.benchmark_group("promise_name_parse");

    for depth in [0usize, 1, 4, 16, 32] {
        let raw = build_name_at_depth(depth);
        group.bench_with_input(BenchmarkId::new("depth", depth), &raw, |b, input| {
            b.iter(|| {
                let parsed = PromiseName::parse(black_box(input.as_str()), limits)
                    .expect("valid benchmark promise name");
                black_box(parsed)
            });
        });
    }

    group.finish();
}

fn bench_compact_id_and_naming(c: &mut Criterion) {
    let limits = NameLimits::in_memory_default();
    let payload = b"tenant-alpha:order-987654321:charge_card:usd:4200";
    let intent = BenchIntentKey {
        tenant: "tenant-alpha",
        order_id: 987_654_321,
        step: "charge_card",
    };
    let unique_name = "order-987654321.payment::charge_card-abc123";

    let mut group = c.benchmark_group("compact_id_and_naming");

    group.bench_function("compact_id_from_bytes", |b| {
        b.iter(|| {
            black_box(CompactId::from_bytes(
                black_box("1.0.0"),
                black_box(payload),
            ))
        });
    });

    group.bench_function("name_segment_from_label_and_intent", |b| {
        b.iter(|| {
            let segment = NameSegment::from_label_and_intent(
                black_box("charge_card"),
                black_box("1.0.0"),
                &intent,
                limits,
            )
            .expect("valid intent segment");
            black_box(segment)
        });
    });

    group.bench_function("promise_id_from_unique_name", |b| {
        b.iter(|| black_box(PromiseId::from_unique_name(black_box(unique_name))));
    });

    group.finish();
}

fn bench_memory_store_task_cycle(c: &mut Criterion) {
    let clock = Arc::new(SimulatedClock::new(Duration::from_secs(1_700_000_000)));
    let clock_dyn: Arc<dyn Clock> = clock;
    let ctx = Ctx::fixed(clock_dyn);
    let verifier: Arc<dyn SignatureVerifier> = Arc::new(BenchVerifier);
    let requester = BenchSigner::from_name("bench_requester");
    let worker = BenchSigner::from_name("bench_worker");

    let unique_name = "order-bench.charge_card".to_owned();
    let root_name = "order-bench".to_owned();
    let promise_id = PromiseId::from_unique_name(&root_name);
    let deadline = 1_700_000_060_000u64;

    let create_req = SignedRequest::sign(
        &requester,
        CreateTaskRequest {
            unique_name: root_name.clone(),
            root_scope: root_name,
            parent: None,
            parent_fence: None,
            detached: false,
            action_name: "charge_card".to_owned(),
            version: "1.0.0".to_owned(),
            data: PromisePayload::text(unique_name),
            metadata: BTreeMap::new(),
            start_at: None,
            deadline: Some(deadline),
            document: PromiseDocument::None,
            retry_policy: None,
            quarantine_policy: None,
            ancestry_group_id: None,
        },
    )
    .expect("sign create_task");

    let lock_req = SignedRequest::sign(
        &worker,
        LockTaskRequest {
            promise_id,
            lease_duration_ms: 30_000,
        },
    )
    .expect("sign lock_task");

    let settle_req = SignedRequest::sign(
        &worker,
        SettleTaskRequest {
            promise_id,
            fence: 1,
            version: "1.0.0".to_owned(),
            status: TaskStatus::Fulfilled,
            result: Some(PromisePayload::text("ok")),
            retryable: false,
        },
    )
    .expect("sign settle_task");

    c.bench_function("memory_store_create_lock_settle_task_cycle", |b| {
        b.iter_batched(
            || {
                let store =
                    MemoryPromiseStore::new(&ctx, Arc::clone(&verifier), PromiseConfig::default());
                (
                    store,
                    create_req.clone(),
                    lock_req.clone(),
                    settle_req.clone(),
                )
            },
            |(store, create_r, lock_r, settle_r)| {
                let settled = block_on_future_scoped(async move {
                    let created = store.create_task(create_r).await.expect("create_task");
                    let _locked = store.lock_task(lock_r).await.expect("lock_task");
                    let settled = store.settle_task(settle_r).await.expect("settle_task");
                    (created.id(), settled.status)
                });
                black_box(settled)
            },
            BatchSize::SmallInput,
        );
    });
}

criterion_group!(
    benches,
    bench_promise_name_parse,
    bench_compact_id_and_naming,
    bench_memory_store_task_cycle
);
criterion_main!(benches);
