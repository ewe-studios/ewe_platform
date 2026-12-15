# Task 07 — Pair deployment records and files

The owner assigns the storage worker to `foundation_storage` and [issue #2465](https://github.com/ewe-studios/ewe_platform/issues/2465) in `foundation_db`.
This brief proposes checks for [Story 04](../../stories/04-deploy-to-a-named-host/STORY.md#deployment-storage-isolation) and [the storage plan](../../../../specifications/100-sandbox-hosts-and-deployment/deployment-storage.md).
Implementation needs explicit owner approval. Exact Rust signatures and the agent service key remain open.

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
4. Sandbox and AgentRPC each own their verified keys, repositories, adapters and managers.
   Each host manager selects staging or streaming and owns order, recovery and cleanup.
   Keep credentials in the existing scoped credential store. Keep discovery free of secrets.

## Database checks for #2465

Line references use revision `79da028b1` under `backends/foundation_db/src`.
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

## Proposed acceptance checks

Extend `backends/foundation_db/tests/blob_contract_tests.rs`. Counting all chunks after completion cannot detect eager collection.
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
- **Rejection.** Reject missing, ambiguous, mismatched and obsolete identities before data access.
  Require the current account, normalized owner email and plane name in token and Access modes.
  Resolve only verified current aliases. Test zero old path probes, credential access and outgoing commands on rejection.
  Remove legacy-only readers, writers, migration code, fallback paths and successful adoption fixtures. Leave user data unchanged.
  [Feature 05 removal inventory](../../../../specifications/100-sandbox-hosts-and-deployment/features/05-cloud-hosts/plan.md#remove-obsolete-cloudflare-identity-paths)
  Reject traversal and caller-selected roots. Force either half to fail opening.
  Return no pair and never try a default or different store.
- **Restart.** Recreate both managers independently. Resolve the saved alias to the same verified identity.
  Verify each side recovers only its own records and files. Preserve distinct guest identifiers within one plane.
  At deployment, reject an interrupted or corrupt transfer before activation. Verify the host manager's cleanup.
