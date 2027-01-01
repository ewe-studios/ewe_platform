# Task 07 — Pair deployment records and files

The owner assigns the storage worker to `foundation_storage` and [issue #2465](https://github.com/ewe-studios/ewe_platform/issues/2465) in `foundation_db`.
This brief proposes checks for [Story 04](../../stories/04-deploy-to-a-named-host/STORY.md#deployment-storage-isolation) and [the storage plan](../../../../specifications/completed/100-sandbox-hosts-and-deployment/deployment-storage.md).
The owner explicitly approves implementation of the plan in pull request #2475 on 2026-12-15. The owner confirms that both services use the existing personal control-plane key.

## Terms

- A repository stores typed records. A virtual filesystem (VFS) provides access to files.
- A blob is one stored object. An entity tag (ETag) identifies an object version.
- R2 is Cloudflare object storage. AgentRPC is the agent remote procedure call service.

## Ownership and sequence

1. Repair the database wrapper before using it for project streams.
2. Add the backend-neutral `DeploymentStoreProvider` contract in `backends/foundation_storage`.
   Each provider accepts its associated typed `Key` and returns one repository and VFS pair for that verified key.
3. Reuse `foundation_vfs::AsyncVfsFileSystem` and `AsyncVfsFile` operations `read_at_async` and `write_at_async`.
   Check partial writes. Use `foundation_nativeapis` implementations `MemoryFs` for tests and `NativeFs` for configured local roots.
   Extend reusable filesystem capabilities only if the isolation checks require them.
   Keep concrete backends outside the core. The native crate already optionally depends on the database crate.
4. Sandbox and AgentRPC share the verified personal plane key. Each service owns its repository, adapter and manager.
   Each host manager selects staging or streaming and owns order, recovery and cleanup.
   Keep credentials in the existing scoped credential store. Keep discovery free of secrets.

## Approved Rust contract

Use static dispatch. The compiler chooses each implementation from the provider type.
Each service implements both traits with the verified plane key and its own repository.
Each provider instance has one configured role and storage root. Its caller supplies only the verified key.

```rust
use core::future::Future;
use foundation_vfs::AsyncVfsFileSystem;

pub trait DeploymentStore {
    type Key: Eq;
    type Repository;
    type Files: AsyncVfsFileSystem;

    fn key(&self) -> &Self::Key;
    fn repository(&self) -> &Self::Repository;
    fn files(&self) -> &Self::Files;
}

pub trait DeploymentStoreProvider {
    type Key: Eq;
    type Store: DeploymentStore<Key = Self::Key>;
    type Error;

    fn open(&self, key: Self::Key) -> impl Future<Output = Result<Self::Store, Self::Error>>;
}
```

The associated type enforces a common key type. It cannot prove that the two handles belong to the same identity.
The adapter must check both bindings against the requested value before returning either handle.
Keep constructors private to the adapter. Return a typed error on mismatch and release each opened handle.
The manager resolves aliases and verifies authority first. It supplies separate providers for client and control-plane data.
Do not impose thread transfer on every future. Require `Send` at boundaries that move work between threads.

## Database checks for #2465

Line references use revision `cb2efad8a` under `backends/foundation_db/src`.
The wrapper in `storage_provider.rs:791–884` forwards only put, get, delete and existence checks.
Check all six omissions against `core/storage_provider.rs:481–575`.

| Method | Inherited behavior |
| --- | --- |
| `put_blob_stream` | Ignores length and collects the entire upload. |
| `get_blob_stream` | Reads the whole object before returning a chunk. |
| `get_blob_range` | Reads the whole object before slicing. |
| `blob_etag` | Returns no tag. |
| `put_blob_conditionally` | Checks and writes in separate steps. |
| `list_blobs_after` | Returns an unsupported operation error. |

Forward these calls through each enabled `StorageProviderInner` variant. Preserve backend errors and reject unsupported streaming selections.
Native R2 implements all six methods in `native/r2_blobstore.rs:841–936`.
Worker R2 implements multipart upload and the last four methods in `wasm/wasm_storage/r2_wasm.rs:277–416`.
It inherits the whole-object read. A range call also collects its requested range.
Require separate bounded read evidence before selecting Worker R2 for streamed downloads.

### Implementation order

1. **Wrapper only, #2465.** Select the inner `&dyn BlobStore` exhaustively for each enabled variant.
   Forward the six omitted calls once, with unchanged arguments, streams, errors and results.
   Keep the existing whole-object operations. Do not collect, retry or emulate a missing operation in the wrapper.
   Use the existing `test-hooks` feature for a recording backend. Exercise the same forwarding methods as production.
   Accept an injected `R2Store` for the native loopback fixture. The current bucket constructor uses provider settings from the environment.
2. **Backend checks.** Run the direct and wrapped tests below. Treat a default implementation as its documented behavior.
   Exclude adapters without bounded operations from streaming selection. Reject an unsupported selection before consuming input.
   Keep an unsupported listing error distinct from a successful empty listing.
3. **Worker reads, [#2474](https://github.com/ewe-studios/ewe_platform/issues/2474).** Test this capability independently of wrapper dispatch.
   Add a typed body getter to `src/wasm/bindgen/cf/r2.rs`. Current whole and range reads call `array_buffer` at lines 116 and 189 of `r2_wasm.rs`.
   Evaluate `foundation_netio::wasm::client::stream::WasmByteStream` with `wasm-fetch` and its `read_wake_source`.
   The database currently links NetIO only on native targets. Verify the Worker dependency graph before adopting it.
   The reader limits queued chunks and can limit total body size. Neither limit proves a bound on each incoming chunk.
   Enforce configured byte limits before copying host data. Cancel the reader on drop. Preserve asynchronous wakeups.
   The core `JsReadableStreamIterator::with_capacity` also limits slots only. Never spin on its waiting result.
4. **Pairing.** Add the contract and a common isolation suite. Apply the suite to each service adapter before manager integration.
   Select Worker downloads for streaming only after their own proof passes.

### Limits of delegation

| Backend | Overrides at the reviewed revision |
| --- | --- |
| Native R2 | All six methods. Its blob listing gathers and sorts keys before returning them. Test body bounds separately. |
| Worker R2 | Five methods. Multipart upload ignores declared length. Conditional writes check and then write without an atomic guarantee. |
| Memory and file stores (`Memory`, `JsonFile`) | Entity tags, conditional writes and listing. Stream and range defaults still read or collect whole objects. |
| Native D1 | Listing only. |
| `MemoryJson`, `Turso`, `Libsql`, `D1Wasm`, `KVWasm` | None of the six. Delegation alone cannot add bounded body support. |

The host manager must verify length and digest before activation. Do not assume that every backend verifies length.

### Test targets

- In `backends/foundation_db/tests/blob_contract_tests.rs`, keep the five checks for each of `memory_contract`, `file_contract` and `r2_contract`.
  They use concrete backends. The existing `blob_put_streams_without_buffering` checks three pulls after completion and the final object.
  Add `provider_forwards_blob_operations`, `provider_put_progresses_before_end` and `provider_get_progresses_before_end`.
  For native R2, reuse `mock_blob_store` with `R2Store::new_blob_with_base_url`.
  Signal receipt before the mock collects the request. Delay the final response chunk until the caller acknowledges the first chunk.
- In `backends/foundation_db/integration/wasm_cf/tests/wasm_cf.rs`, retain `r2_blob_contract`, `r2_conditional_put_and_etag` and `r2_put_blob_stream_uploads_twenty_mib_in_parts`.
  The multipart fixture counts four completed parts and reads back the whole body. It does not test a stream download.
  Exercise `StorageBackend::R2Wasm` through the wrapper. Test upload progress separately from `worker_r2_read_stays_bounded`.
  Use a stalled body source for the read. Fail on any whole-object or unbounded range conversion.
  Select a configured transfer limit below the test object size. Check every byte and release the reader after cancellation.
  For multipart uploads, check the configured part size and the maximum source chunk separately.

## Acceptance checks

Register public tests in each affected crate's `tests/` tree.
Use the Mac for macOS, Dark Tower for Linux and Windows, and a local Worker fixture for Worker bindings.

- **Wrapper.** Exercise a recording backend through the provider. Fail on any whole-object call.
  Hold the upload tail until the backend receives the first chunk.
  Hold the download tail until the caller consumes the first chunk.
  Use an object larger than the configured bound. Check that outstanding bytes stay within the configured bound during stalls in both directions.
  Check declared length, final digest, midstream errors and cancellation.
  Check exact range, tag, failed precondition and listing prefix, cursor and limit.
  Repeat both directions through native R2. Test Worker multipart upload and bounded Worker reads separately.
- **Isolation.** Run the same checks on every service adapter.
  Save distinct replies and files under guest `web` and path `projects/web/config.toml`.
  Compare Alice and Bob in account A on plane `dev`, Alice in account B and Alice on plane `prod`.
  Change one pair. Verify all other records and files remain unchanged.
  Check separate client and control-plane stores and separate service stores.
  Inject a matching repository and a different identity’s filesystem. Repeat with the identities reversed.
  Expect a typed error, no returned handles and no record or file changes.
- **Rejection.** Reject missing, ambiguous, mismatched and obsolete identities before data access.
  Require the current account, normalized owner email and plane name in token and Access modes.
  Resolve only verified current aliases. Test zero old path probes, credential access and outgoing commands on rejection.
  Remove legacy-only readers, writers, migration code, fallback paths and successful adoption fixtures. Leave user data unchanged.
  [Feature 05 removal inventory](../../../../specifications/completed/100-sandbox-hosts-and-deployment/features/05-cloud-hosts/plan.md#remove-obsolete-cloudflare-identity-paths)
  Reject traversal and caller-selected roots. Force either half to fail opening.
  Return no pair and never try a default or different store.
- **Restart.** Recreate both managers independently. Resolve the saved alias to the same verified identity.
  Revoke one binding and retry after restart. Expect no access through cached handles.
  For valid bindings, verify each side recovers only its own records and files. Preserve distinct guest identifiers within one plane.
  At deployment, reject an interrupted or corrupt transfer before activation. Verify the host manager's cleanup.

## Wrapper evidence

The four new provider cases reproduce the missing tag, eager upload, whole download and unsupported listing before the repair.
All 19 native cases pass on Apple Silicon macOS after the repair.
The additional `provider_r2_moves_both_prefixes_before_their_tails` test passes on the same Mac.
It holds back the final byte in each direction until the receiving side acknowledges the first bytes.
The recording backend checks one-byte progress and early drop. A loopback R2 fixture checks all six forwarded operations.
[Verification details](../../../../specifications/completed/100-sandbox-hosts-and-deployment/progress.md#database-wrapper-implementation-for-2465)

## Contract evidence

The [core traits](../../../../backends/foundation_storage/src/lib.rs) use only the asynchronous filesystem trait.
The [contract tests](../../../../backends/foundation_storage/tests/mod.rs) exercise a service adapter with an in-memory filesystem.
The two tests pass on Apple Silicon macOS. The test adapter checks current authorization and both handle bindings.
Each production adapter still needs its own isolation and persistent restart checks.

## Native Sandbox adapter

The [native manager](../../../../backends/foundation_sandbox/src/project_deploy/storage.rs) implements the shared provider contract.
Configure the client and control plane separately after the caller verifies the complete personal host identity.
Keep project inputs and credential storage at their existing roots.
Call `initialize` only for authorized provisioning. Call `open` to resume a verified registration.

The [adapter checks](../../../../backends/foundation_sandbox/tests/project_deploy/storage.rs) use five scopes on one physical root.
They change one deployment named `web` and its file `projects/web/config.toml`.
They then recreate each manager and verify the five independent results.
The rejection checks exchange, remove and revoke each half. They also check foreign keys and unsafe paths.
For #2462, the collision test keeps the saved digest and marker length unchanged.
It changes each identity field, role, project and half name independently in both stores.
Both opening and provisioning must reject every mismatch. Neither operation may change the marker.
These tests exercise the Rust storage interface. The [personal host guide](../../../../backends/foundation_sandbox/docs/guides/cloudflare/how-to-run-a-cloudflare-sandbox.md) covers the separate command workflow.

## Worker integration checks for #2474

The shared branch combines the Worker reader with the authentication versions from #2317.
Nine nested lockfiles need the same `web-sys` dependency for `foundation_db`.
The Mac checks 17 manifests with `cargo metadata --locked --format-version 1 --manifest-path <manifest>`.
All pass. Each lockfile change adds one dependency entry and keeps every package version.

## Personal Worker verification on 15 December

The sandbox and agent services each open a repository and a filesystem under the verified key.
All 131 local Cloudflare tests pass on the Mac. Nine check the sandbox storage provider.
Five agent storage tests and both local Worker fixtures pass. Live provider checks remain open.
Dark Tower tests the native code at `e71e2848d`. Linux passes 20 database tests, two storage tests and 23 sandbox tests.
Windows passes both shared storage tests. Repeated compilations on both systems confirm cache hits.

## Worker read verification on 16 December 2026

The [Worker tests](../../../../backends/foundation_db/integration/wasm_cf/tests/wasm_cf.rs) measure bytes that the source emits before the consumer accepts them.
Both direct and wrapped reads use six chunks of 16 bytes each.
At most 32 bytes remain outstanding at the peak. At most 16 bytes remain outstanding after each read.
The source receives no more requests while the consumer waits.
A separate test rejects the next read after the first chunk. Both paths report one backend error and end the stream.
All 15 local Workerd tests pass on Apple Silicon with the repository template.

## Production integration ownership on 16 December 2026

The [storage closure worker](../../../../.agentbench/sandbox-agent-closure/workers/storage_closure.md) owns the remaining integration and checks.
Trace each supported service from its entry point to the selected records and files.
Verify the native control plane and actual agent file operations separately.
Preserve current keys, storage paths and restart policy.
Check the transfer bound and cleanup through paired stores with a project larger than the configured limit.
Record each service path and its evidence before closure. A provider test alone cannot establish production use.
The standard Workerd runner also passes all 15 read and storage checks after a rebuild.

## Native host migration

The owner approves the [native host migration](../../../../specifications/completed/100-sandbox-hosts-and-deployment/deployment-storage.md#native-host-migration-on-16-december-2026).
Replace all native sandbox manager paths that select state and cache independently.
Test the upgrade with existing data. Require one explicit confirmation before binding existing directories.
Keep the personal Cloudflare store and encrypted agent archives separate.
[Issue #2517](https://github.com/ewe-studios/ewe_platform/issues/2517) tracks the path-only storage defect.

### Native upgrade checks

Use the [operator guide](../../../../backends/foundation_sandbox/docs/guides/local/how-to-migrate-native-storage.md) to confirm existing storage.
The test host uses separate registry, state and cache directories.
The [provider checks](../../../../backends/foundation_sandbox/tests/native_storage/mod.rs) exercise the saved identity and both directory bindings.
The [command checks](../../../../backends/foundation_sandbox/tests/cli/storage.rs) exercise the operator interface.
Reject foreign or stale approvals before changing the binding.
Check a second startup against the same registry. Verify that previous files and records survive.
Exercise the same provider through native image selection and workload recovery.

### Migrate all enrolled native hosts

The owner approves the [enrollment migration](../../../../specifications/completed/100-sandbox-hosts-and-deployment/deployment-storage.md#preserve-enrolled-clients-during-native-migration).
Verify the registry-only, enrollment-only, matching and distinct identity cases.
Keep the existing authenticated client working after the upgrade.

### Personal Agent session recovery on 16 December 2026

The [personal Agent restart check](../../../../backends/foundation_sandbox/docs/guides/cloudflare/how-to-provision-a-personal-cloudflare-worker.md#verify-an-agent-session-after-a-restart) uses the current control plane key.
The owner recovers the original session after pairing and restart. A foreign binding fails at the original object.
The production Agent opens the file store. Only adapter checks exercise its file operations.
The Sandbox Worker uses its own paired file store for workload parts.

## Transfer evidence review on 16 December 2026

- [Issue 2589](https://github.com/ewe-studios/ewe_platform/issues/2589) tracks the full download through the database wrapper and native R2.
  The original cancellation case stops after one byte. Keep it separate from full digest verification.
  A server that waits for acknowledgments proves progress. Measure reader demand independently before drawing conclusions about buffering.
- [Issue 2590](https://github.com/ewe-studios/ewe_platform/issues/2590) tracks Worker transfer and cleanup checks.
  A rejected upload must leave no active workload or reusable partial file.
  Verify that a later valid upload can use the same name.

The Agent service opens its own repository and filesystem pair.
The restart fixture covers the repository. The file checks use the adapter directly.
The service does not expose a deployment file command.

### Database download checks on 16 December 2026

All 22 [blob contract tests](../../../../backends/foundation_db/tests/blob_contract_tests.rs) pass on macOS with the native R2 feature.
Each new case reads one mebibyte in 16 windows. Both verify every byte and the final digest.
The wrapper reads from an ungated source. During consumer stalls the source counter stays at the last window.
The largest observed difference between bytes requested and bytes consumed is 64 kibibytes.
The native R2 test server waits for each acknowledgment. This verifies progress across every window.
The native transport has no public ingress counter. This test cannot establish its independent buffering limit.

## Rejected Worker uploads on 16 December 2026

The [local Worker check](../../../../backends/foundation_sandbox/docs/guides/cloudflare/how-to-run-a-cloudflare-sandbox.md#check-a-rejected-upload) accepts a 64 kibibyte part on macOS.
Oversized, corrupt and short uploads return one error and no receipt. The same name accepts a valid retry.
Dark Tower passes all 13 workload tests, including the paired storage tests for [issue 2590](https://github.com/ewe-studios/ewe_platform/issues/2590).
The first part reaches storage before the source supplies the next part.
The service removes rejected parts and receipts. A disconnected transfer cannot activate before or after expiry.

### Independent native R2 read measurement

[Issue 2589](https://github.com/ewe-studios/ewe_platform/issues/2589) adds a separate source counter to the [contract tests](../../../../backends/foundation_db/tests/blob_contract_tests.rs).
The native store accepts a network client. The existing constructor still builds the default client.
The test connection makes the complete response available immediately. It counts each byte read before the caller acknowledges a chunk.
The client requests 4,096 bytes per batch. One parser fill allows 8,192 more bytes.
The reader stays within 12,288 outstanding body bytes. Reads stop during consumer stalls.
The test checks each byte and the final digest of one mebibyte.
The limit covers application reads in this configuration. It excludes operating system socket buffers.

Windows Server 2022 on Dark Tower passes all 23 cases on commit `6d6b4671c`.
The compiler cache reports 202 Rust hits and zero errors. The run removes its temporary files.

## Host records on 16 December 2026

The owner approves both records in the verified storage for the selected host.
The [receipt history](../../../../specifications/completed/100-sandbox-hosts-and-deployment/features/04-project-deployment/plan.md#permanent-receipt-history-for-issue-2578) prevents a second activation.
The [provisioning record](../../../../specifications/completed/100-sandbox-hosts-and-deployment/features/05-cloud-hosts/plan.md#resume-provisioning-for-one-host) tracks confirmed steps across restarts.
Keep an incomplete deployment separate from the last verified result. Do not store provider secrets in these records.
