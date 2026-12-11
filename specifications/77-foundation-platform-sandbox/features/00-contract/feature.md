---
feature: "Contract"
status: "pending"
priority: "high"
model: "sonnet"
phase: "MVP"
depends_on: []
crates: ["foundation_sandbox"]
---

# Feature 00: The contract (domain types and the two RPC services)

_Written in ASD-STE100 Simplified Technical English (STE). Code and identifiers stay as they
are._

**Abbreviations in this file.** application programming interface (API); remote procedure
call (RPC); JavaScript Object Notation (JSON); Unix domain socket (UDS); process identifier
(PID); WebAssembly (wasm); behaviour-driven development (BDD); continuous integration (CI);
AeroSpace and Defence Industries Association of Europe (ASD), the owner of the STE standard
ASD-STE100.

## 1. Goal

Create `backends/foundation_sandbox` with everything that the other features agree
on: the domain types, the error type, the limits, the two RPC service definitions, and the
traits that drivers, side effects and the control plane implement. No behaviour that needs
an operating system. The crate compiles for native targets and for
`wasm32-unknown-unknown`.

After this feature, features 01, 02, 03 and 04 start in parallel.

## 2. Story

- **S1**: "A control plane and a slave agree on the messages of each call, on every
  transport."
- **S2**: "A caller describes the sandbox that it wants, and gets an error that names the
  wrong field before anything starts."
- **S3**: "An error that starts in the slave or in a driver reaches a remote caller as the
  same typed error."
- **S4**: "A message is larger than the limit, or a sequence number is not the next one."
- **S5**: "Library code asks for its side effects and none were given."

| # | Use case | Actor | Trigger | Result |
|---|---|---|---|---|
| U1 | Encode and decode a call | any peer | an RPC | The same message on both sides. |
| U2 | Validate a spec | control plane | `SandboxSpec::validate(caps)` | `Ok`, or the first failed rule. |
| U3 | Carry an error | any server | a `SandboxError` | A Connect error with a code and a detail; the client gets the same variant back. |
| U4 | Read the side effects | library code | `SandboxHost::from_ctx(ctx)` | The bundle, or `HostNotConfigured`. |
| U5 | Check a sequence | slave, control plane | `Sequence::accept(n)` | `Apply`, `Duplicate` or `Gap`. |

## 3. Bounded context

**Inside this feature:** value types and interfaces. Nothing here starts, connects, reads a
clock or touches a file.

**Outside:** the slave behaviour (feature 01); the control-plane behaviour (feature 02);
the drivers (05, 07, 09, 10); `foundation_connectrpc` (the RPC engine, used as it is).

| Entity | Meaning | Owner (the one writer) |
|---|---|---|
| `SandboxSpec` | What the caller wants. A value. | `shared::spec` |
| `SandboxLimits` | Every size and time limit. | `shared::limits` |
| `Command`, `ExitStatus`, `ExecEvent` | One program run and its results. | `shared::command` |
| `SandboxError`, `SandboxErrorWire` | Every failure, and its form on the wire. | `shared::error` |
| `SlaveService`, `SandboxService` | The two RPC interfaces and their messages. | `shared::rpc` |
| `Sequence` | A counter that accepts only the next number. | `shared::sequence` |
| `SandboxId`, `ExecId`, `UploadId`, `DriverId` | Identifiers. | `shared::ids` |
| `Capabilities`, `HostReport` | What a driver can do here. | each driver (defined here) |
| `SandboxDriver`, `SubstrateHandle`, `SlaveEndpoint` | The driver interface. | defined here; implemented in 05, 07, 09, 10, 11, 16 |
| `SandboxProvider` | The control-plane interface. | defined here; implemented in 02 and 06 |
| `SandboxHost` | The control-plane side-effect bundle. | defined here; built only by boundaries. `SlaveHost` (the slave bundle) is feature 01 |

| Verb | Kind | Trigger | Effect |
|---|---|---|---|
| validate | entity | a spec and capabilities | Returns the first failed rule; changes nothing. |
| to wire / from wire | entity | an error | Converts between `SandboxError` and a Connect error. |
| accept | entity | a sequence number | Advances the counter, or reports a duplicate or a gap. |
| from_ctx | entity | a `Ctx` | Returns a bundle or `HostNotConfigured`. |

**Words.** *Substrate*: the isolation technology of one sandbox. *Endpoint*: how to reach
the slave of a substrate. *Session*: one running `Exec` call. *Upload*: one file write in
progress. *Chunk*: a piece of bytes of at most `chunk_bytes`.

## 4. Rules

### 4.1 Law worksheet

```
Entity: Message (every request and response type)
Conserved value:         decode(encode(m)) = m
Bound:                   encoded size <= max_message_bytes; a data field <= chunk_bytes
Inverse pairs:           encode / decode
Idempotent verbs:        none
Ordering pairs:          none
Monotone values:         none
Freeze points:           field names and JSON shapes of version v1
Links to other entities: a scoped SandboxService message = sandbox_id + the SlaveService message

Entity: SandboxSpec
Conserved value:         none
Bound:                   vcpus >= 1; memory_mib >= 64; every limit > 0
Inverse pairs:           none
Idempotent verbs:        validate
Ordering pairs:          the rules run in the fixed order of section 6.3
Monotone values:         none
Freeze points:           a spec does not change after create takes it
Links to other entities: rootfs kind, network mode and mounts must be in Capabilities

Entity: SandboxError
Conserved value:         from_wire(to_wire(e)) = e for every variant
Bound:                   every text field <= max_error_message
Inverse pairs:           to_wire / from_wire
Idempotent verbs:        none
Ordering pairs:          none
Monotone values:         none
Freeze points:           variant names and the code of each variant
Links to other entities: each variant has exactly one Connect code

Entity: Sequence
Conserved value:         next = count of accepted numbers
Bound:                   next <= u64::MAX
Inverse pairs:           none
Idempotent verbs:        accept(n) for n < next (reports Duplicate, changes nothing)
Ordering pairs:          accept(n) enables accept(n + 1)
Monotone values:         next
Freeze points:           none
Links to other entities: ExecInput.seq and FileWriteChunk.offset are checked by it
```

### 4.2 Invariants

| # | Invariant |
|---|---|
| I1 | Every message type round-trips through its JSON codec with no change. |
| I2 | Bytes in a message are base64 text in JSON, and decode to the same bytes. |
| I3 | Every call of both services is unary or server-streaming. No call needs a streamed request. |
| I4 | `validate` returns the first failed rule in the order of section 6.3 and changes nothing. |
| I5 | Every `SandboxError` variant maps to one Connect code and back to the same variant with the same fields. |
| I6 | `Sequence::accept(n)`: `n == next` gives `Apply` and adds 1; `n < next` gives `Duplicate` and changes nothing; `n > next` gives `Gap` and changes nothing. |
| I7 | A missing side-effect bundle gives `HostNotConfigured`. Nothing falls back to the real system. |
| I8 | Every limit has a default from `SandboxLimits::default()`, and no code path holds a limit as a `const`. |
| I9 | Two `Ctx` values with the same seed give the same sequence of `SandboxId`, `ExecId` and `UploadId`. |
| I10 | The crate compiles for `wasm32-unknown-unknown` with `--no-default-features`. |

### 4.3 Must have

- The module tree `shared/`, `native/`, `cloudflare/`, `cli/` (the last three empty except
  for their `mod.rs` and target gates).
- Both service traits with the `#[service]` macro.
- `ContainerControl`, `ContainerHandle` and `ContainerOps` with their types (section 6.13).
- Every `SandboxError` variant of requirements section 6.2.

### 4.4 Must do

- Document each limit default with its source.
- Give each message field a doc comment that says its unit and its bound.

### 4.5 Must not

- Must not read a clock, a random source, a file, a socket or an environment variable.
- Must not put a driver or slave behaviour in this feature.
- Must not add a call that streams its request.

## 5. Acceptance scenarios

```gherkin
Feature: Contract

  Scenario: A message survives a round trip
    Given one value of each request and response type, with data fields of 0, 1 and 65536 bytes
    When each is encoded to JSON and decoded
    Then the decoded value equals the first value

  Scenario: A spec with a wrong root kind is refused
    Given capabilities with rootfs_squashfs false
    When a spec with RootFs::SquashfsImage is validated
    Then the result is UnsupportedRootFs

  Scenario: The first failed rule wins
    Given a spec with vcpus 0 and a relative workdir
    When it is validated
    Then the result is InvalidSpec { field: "vcpus" }

  Scenario: An error keeps its type across RPC
    Given the error SlaveError { code: NotFound, errno: Some(2), message: "no such file" }
    When it is converted to a Connect error and back
    Then the result equals the first error
    And the Connect code is NotFound

  Scenario: An unknown remote error is still an error
    Given a Connect error with code Internal and no detail
    When it is converted to a SandboxError
    Then the result is Rpc { code: Internal, message }

  Scenario: The next sequence number is applied
    Given a new Sequence
    When accept(0) then accept(1) are called
    Then both return Apply and next is 2

  Scenario: A repeated sequence number has no second effect
    Given a Sequence with next 2
    When accept(1) is called
    Then it returns Duplicate and next is 2

  Scenario: A gap is refused
    Given a Sequence with next 2
    When accept(3) is called
    Then it returns Gap and next is 2

  Scenario: No side-effect bundle, no fall-back
    Given a Ctx with no SandboxHost
    When SandboxHost::from_ctx is called
    Then the result is HostNotConfigured

  Scenario: A socket path that is too long is refused
    When check_socket_path is called with a path of 104 bytes
    Then the result is SocketPathTooLong
```

## 6. Technical breakdown

### 6.1 Crate

`backends/foundation_sandbox`, version `0.0.1`, workspace edition, lints and
licence.

| Cargo feature | Adds | Default |
|---|---|---|
| `slave` | The slave engine (feature 01). Native only. | off |
| `control` | `SandboxManager` (feature 02). | on |
| `firecracker` | The Firecracker driver (features 04, 05). Linux only. | on |
| `libkrun` | The libkrun driver (feature 09). Linux and macOS. | off |
| `docker` | The Docker driver (feature 10). | off |
| `cloudflare` | The Cloudflare part (feature 07): `shared/cloudflare/` on every target, plus the `worker` adapters on wasm32. | off |
| `cli` | The command structures (feature 06). Native only. | off |
| `testing` | The simulation helpers as a public module (feature 02). | off |

Dependencies of this feature: `foundation_context`, `foundation_core`, `foundation_compact`
(`default-features = false`), `foundation_auth` (`default-features = false`, for `Secret` and
`extract_bearer_token`), `foundation_errstacks`, `foundation_connectrpc`,
`foundation_macros`, `serde`, `serde_json`, `base64`, `derive_more`, `futures`, `tracing`.
Dev-dependency: `proptest`.

```
src/
  lib.rs
  shared/mod.rs
  shared/spec.rs        SandboxSpec, RootFs, RootMode, NetworkMode, HostMount, KernelSource, validate
  shared/limits.rs      SandboxLimits
  shared/command.rs     Command, StdinMode, ExitStatus, ExecEvent, ExecOutput
  shared/error.rs       SandboxError, SandboxResult, SandboxErrorWire, the code table
  shared/ids.rs         SandboxId, ExecId, UploadId, DriverId, check_socket_path
  shared/sequence.rs    Sequence
  shared/rpc/mod.rs     the two #[service] traits
  shared/rpc/messages.rs  every request and response type
  shared/driver.rs      SandboxDriver, Substrate, SubstrateHandle, SlaveEndpoint, Capabilities, HostReport, CreateProgress
  shared/control.rs     SandboxProvider, SandboxHandle (the handle type), SandboxInfo, SandboxState, ExitReport
  shared/container.rs    ContainerControl, ContainerHandle, ContainerSpec, ContainerInfo, port types
  shared/host.rs        SandboxHost, SlaveHost and their traits
  shared/platform.rs    Platform (the trait), PlatformKind (the as_* helpers live in their part)
  shared/cloudflare/mod.rs  #[cfg(feature = "cloudflare")] the traits, CloudflareHost, CloudflareConfig (feature 07)
  shared/cloudflare/platform.rs  #[cfg(feature = "cloudflare")] CloudflarePlatform
  native/mod.rs         #[cfg(not(target_family = "wasm"))]
  native/platform.rs    NativePlatform (features 05 and 09), DockerPlatform (feature 10)
  cloudflare/mod.rs     #[cfg(all(target_family = "wasm", feature = "cloudflare"))] WorkerContainer, WorkerStorage, WorkerAlarm, CloudflareHost::from_state
  cli/mod.rs            #[cfg(all(not(target_family = "wasm"), feature = "cli"))]
```

### 6.2 Domain types

Requirements section 6.1 has the `SandboxSpec` field table. The types that it names:

```rust
pub enum RootFs {
    Directory(PathBuf),          // a directory on the control plane's host
    Ext4Image(PathBuf),          // a raw ext4 image file on the control plane's host
    SquashfsImage(PathBuf),
    ContainerImage(String),      // a name that the driver understands (Docker tag, Cloudflare image)
    Image(ImageRef),             // a sandbox image of feature 12
}
pub enum RootMode { Overlay, ReadOnly }          // feature 12 adds Writable
pub enum NetworkMode { None, Host }
pub struct HostMount { pub host_path: PathBuf, pub guest_path: String, pub read_only: bool }
pub enum KernelSource { Default, Path(PathBuf) }

pub struct Command {
    pub argv: Vec<String>,                 // argv[0] is the program; no shell
    pub env: Vec<(String, String)>,        // added over the sandbox env; a later key wins
    pub cwd: Option<String>,               // None = the sandbox workdir
    pub stdin: StdinMode,                  // Null | Piped | Bytes(Vec<u8>)
    pub timeout: Option<Duration>,
}
pub struct ExitStatus { pub code: Option<i32>, pub signal: Option<i32> }   // exactly one is Some
pub enum ExecEvent { Stdout(Vec<u8>), Stderr(Vec<u8>), Exit(ExitStatus) }
pub struct ExecOutput {
    pub stdout: Vec<u8>, pub stderr: Vec<u8>, pub status: ExitStatus,
    pub stdout_truncated: bool, pub stderr_truncated: bool,
}
```

A path in `RootFs` and `HostMount` is a path on the machine where the control plane runs.
A remote caller of `SandboxService` names paths of that machine.

Identifiers: `SandboxId` is 12 lower-case hex characters, `ExecId` and `UploadId` are 16.
Each has `fn generate(ctx: &Ctx) -> Self` that reads `ctx.rng()`, and a `FromStr` that
accepts only that shape. `DriverId` is an enum: `Firecracker`, `Libkrun`, `Docker`,
`CloudflareContainer`, with the display strings `firecracker`, `libkrun`, `docker`,
`cloudflare-container`.

### 6.3 `SandboxSpec::validate`

`validate(&self, caps: &Capabilities) -> SandboxResult<()>` checks, in this order, and
returns at the first failure:

1. `vcpus >= 1` (`InvalidSpec { field: "vcpus" }`); `memory_mib >= 64`
   (`InvalidSpec { field: "memory_mib" }`).
2. `workdir` and each `HostMount.guest_path` are absolute and have no `..` part
   (`InvalidSpec`).
3. Each `env` key is not empty and has no `=` or zero byte (`InvalidSpec { field: "env" }`).
4. Each `dns` entry parses as an IP address (`InvalidSpec { field: "dns" }`).
5. The `rootfs` kind is in `caps` (`UnsupportedRootFs`). `RootFs::Image` never reaches
   `validate`: the control plane turns it into `Ext4Image` first (feature 12).
6. `root_mode` is in `caps.root_modes` (`InvalidSpec { field: "root_mode" }`).
7. `network == None` needs `caps.network_none`; `network == Host` needs
   `caps.network_host` (`UnsupportedNetwork`).
8. `mounts` not empty needs `caps.host_mounts` (`UnsupportedMount`).
9. Each limit is more than zero; `chunk_bytes <= max_message_bytes / 2`
   (`InvalidSpec { field: "limits" }`).

```rust
pub struct Capabilities {
    pub rootfs_directory: bool,
    pub rootfs_ext4: bool,
    pub rootfs_squashfs: bool,
    pub rootfs_container_image: bool,
    pub root_modes: Vec<RootMode>,
    pub host_mounts: bool,
    pub network_none: bool,          // false only where the link to the slave needs a container network (feature 10, Docker Desktop)
    pub network_host: bool,
    pub max_vcpus: u8,
}
```

### 6.4 `SlaveService`

```rust
#[service(package = "ewe.sandbox.slave.v1", codecs(json))]
pub trait SlaveService {
    async fn info(&self, ctx: RpcCtx, req: Request<InfoRequest>) -> ConnectResult<Response<SlaveInfo>>;
    async fn prepare(&self, ctx: RpcCtx, req: Request<PrepareRequest>) -> ConnectResult<Response<PrepareResponse>>;
    async fn exec(&self, ctx: RpcCtx, req: Request<ExecRequest>)
        -> ConnectResult<impl Stream<Item = ConnectResult<ExecEventMsg>>>;
    async fn exec_input(&self, ctx: RpcCtx, req: Request<ExecInputRequest>) -> ConnectResult<Response<ExecInputResponse>>;
    async fn exec_signal(&self, ctx: RpcCtx, req: Request<ExecSignalRequest>) -> ConnectResult<Response<Empty>>;
    async fn file_write_begin(&self, ctx: RpcCtx, req: Request<FileWriteBeginRequest>) -> ConnectResult<Response<FileWriteBeginResponse>>;
    async fn file_write_chunk(&self, ctx: RpcCtx, req: Request<FileWriteChunkRequest>) -> ConnectResult<Response<FileWriteChunkResponse>>;
    async fn file_write_commit(&self, ctx: RpcCtx, req: Request<FileWriteCommitRequest>) -> ConnectResult<Response<FileWriteCommitResponse>>;
    async fn file_write_abort(&self, ctx: RpcCtx, req: Request<FileWriteAbortRequest>) -> ConnectResult<Response<Empty>>;
    async fn file_read(&self, ctx: RpcCtx, req: Request<FileReadRequest>)
        -> ConnectResult<impl Stream<Item = ConnectResult<FileChunk>>>;
    async fn shutdown(&self, ctx: RpcCtx, req: Request<ShutdownRequest>) -> ConnectResult<Response<Empty>>;
}
```

The macro form is the one of `backends/foundation_connectrpc/examples/code_first_streaming/main.rs`.

Messages (all `Clone + Debug + PartialEq + Serialize + Deserialize`; `Vec<u8>` fields use a
base64 `serde` helper):

```rust
pub struct InfoRequest {}
pub struct SlaveInfo {
    pub slave_version: String,
    pub arch: String,                 // "x86_64" | "aarch64"
    pub kernel: String,               // uname release
    pub is_pid1: bool,
    pub prepared: bool,
    pub can_control: bool,            // true when the slave also serves SandboxService (feature 11)
}

pub struct PrepareRequest {
    pub root: RootSetup,
    pub workdir: String,
    pub env: Vec<(String, String)>,
    pub mounts: Vec<GuestMount>,      // { tag, guest_path, read_only }
    pub dns: Vec<String>,             // empty = do not touch /etc/resolv.conf
    pub limits: SlaveLimits,
}
pub struct RootSetup { pub source: RootSource, pub mode: RootMode }
pub enum RootSource {
    BlockDevice { device: String, fstype: FsType },   // FsType: Ext4 | Squashfs
    VirtioFs { tag: String },
    Plain,                                            // use the slave's own root as it is
}
pub struct SlaveLimits {
    pub chunk_bytes: u32,
    pub max_exec_sessions: u32,
    pub output_drain_timeout_ms: u32,
    pub upload_idle_timeout_ms: u32,
    pub input_queue_bytes: u32,       // chunk_bytes * 4
    pub input_pipe_bytes: u32,        // standard-input pipe capacity; default 64 KiB, zero keeps the system size
    pub max_message_bytes: u32,       // the largest request that the server reads
    pub event_queue_len: u32,         // events held for one Exec stream before the pumps wait; default 4
}
pub struct PrepareResponse { pub root_mode: RootMode }

pub struct ExecRequest {
    pub exec_id: String,              // chosen by the caller; ExecId shape
    pub argv: Vec<String>,
    pub env: Vec<(String, String)>,
    pub cwd: Option<String>,
    pub stdin: bool,                  // false = /dev/null
}
pub struct ExecEventMsg { pub seq: u64, pub event: ExecEventKind }
pub enum ExecEventKind {
    Started { pid: u32 },             // always seq 0
    Stdout { data: Vec<u8> },
    Stderr { data: Vec<u8> },
    Exit { code: Option<i32>, signal: Option<i32> },   // always last
}
pub struct ExecInputRequest { pub exec_id: String, pub seq: u64, pub data: Vec<u8>, pub eof: bool }
pub struct ExecInputResponse { pub next_seq: u64 }
pub struct ExecSignalRequest { pub exec_id: String, pub signal: i32 }

pub struct FileWriteBeginRequest { pub path: String, pub mode: u32 }
pub struct FileWriteBeginResponse { pub upload_id: String }
pub struct FileWriteChunkRequest { pub upload_id: String, pub offset: u64, pub data: Vec<u8> }
pub struct FileWriteChunkResponse { pub next_offset: u64 }
pub struct FileWriteCommitRequest { pub upload_id: String, pub size: u64 }
pub struct FileWriteCommitResponse { pub size: u64 }
pub struct FileWriteAbortRequest { pub upload_id: String }
pub struct FileReadRequest { pub path: String }
pub struct FileChunk { pub offset: u64, pub data: Vec<u8>, pub eof: bool }

pub struct ShutdownRequest { pub grace_ms: u32 }
pub struct Empty {}
```

Feature 01 defines what each call does. This feature defines only the shapes.

### 6.5 `SandboxService`

```rust
#[service(package = "ewe.sandbox.control.v1", codecs(json))]
pub trait SandboxService {
    async fn probe(&self, ctx: RpcCtx, req: Request<Empty>) -> ConnectResult<Response<ProbeResponse>>;
    async fn create(&self, ctx: RpcCtx, req: Request<CreateRequest>)
        -> ConnectResult<impl Stream<Item = ConnectResult<CreateEvent>>>;
    async fn get(&self, ctx: RpcCtx, req: Request<SandboxRef>) -> ConnectResult<Response<SandboxInfo>>;
    async fn list(&self, ctx: RpcCtx, req: Request<Empty>) -> ConnectResult<Response<ListResponse>>;
    async fn stop(&self, ctx: RpcCtx, req: Request<SandboxRef>) -> ConnectResult<Response<ExitReport>>;
    async fn kill(&self, ctx: RpcCtx, req: Request<SandboxRef>) -> ConnectResult<Response<ExitReport>>;
    async fn exec(&self, ctx: RpcCtx, req: Request<Scoped<ExecRequest>>)
        -> ConnectResult<impl Stream<Item = ConnectResult<ExecEventMsg>>>;
    async fn exec_input(&self, ctx: RpcCtx, req: Request<Scoped<ExecInputRequest>>) -> ConnectResult<Response<ExecInputResponse>>;
    async fn exec_signal(&self, ctx: RpcCtx, req: Request<Scoped<ExecSignalRequest>>) -> ConnectResult<Response<Empty>>;
    async fn file_write_begin(&self, ctx: RpcCtx, req: Request<Scoped<FileWriteBeginRequest>>) -> ConnectResult<Response<FileWriteBeginResponse>>;
    async fn file_write_chunk(&self, ctx: RpcCtx, req: Request<Scoped<FileWriteChunkRequest>>) -> ConnectResult<Response<FileWriteChunkResponse>>;
    async fn file_write_commit(&self, ctx: RpcCtx, req: Request<Scoped<FileWriteCommitRequest>>) -> ConnectResult<Response<FileWriteCommitResponse>>;
    async fn file_write_abort(&self, ctx: RpcCtx, req: Request<Scoped<FileWriteAbortRequest>>) -> ConnectResult<Response<Empty>>;
    async fn file_read(&self, ctx: RpcCtx, req: Request<Scoped<FileReadRequest>>)
        -> ConnectResult<impl Stream<Item = ConnectResult<FileChunk>>>;
}

pub struct Scoped<T> { pub sandbox_id: String, #[serde(flatten)] pub inner: T }
pub struct SandboxRef { pub sandbox_id: String }
pub struct CreateRequest { pub spec: SandboxSpec }
pub enum CreateEvent { Progress(CreateProgress), Created(SandboxInfo) }   // Created is last
pub struct ProbeResponse { pub reports: Vec<HostReport> }
pub struct ListResponse { pub sandboxes: Vec<SandboxInfo> }
pub struct SandboxInfo {
    pub id: String, pub driver: DriverId, pub state: SandboxState,
    pub created_unix_ms: u64, pub slave: Option<SlaveInfo>,
}
pub enum SandboxState { Creating, Ready, Stopping, Stopped, Failed }
pub struct ExitReport { pub substrate_exit_code: Option<i32>, pub killed: bool }
pub enum CreateProgress { Preparing, SubstrateStarted, SubstrateConfigured, Booting, SlaveConnected, SlaveReady }
```

`SandboxSpec` and its parts derive `Serialize` and `Deserialize`. `Duration` fields
serialize as integer milliseconds.

### 6.6 Errors on the wire

```rust
/// The JSON body of the Connect error detail. Type name: "ewe.sandbox.v1.SandboxError".
pub struct SandboxErrorWire { pub variant: String, pub fields: serde_json::Value }

impl SandboxError {
    pub fn to_connect(&self, max_message: usize) -> ConnectError;     // code from the table + one detail
    pub fn from_connect(err: &ConnectError) -> SandboxError;          // no detail => Rpc { code, message }
}
```

| Variant | Connect code |
|---|---|
| `InvalidSpec`, `UnsupportedRootFs`, `UnsupportedNetwork`, `UnsupportedMount`, `SocketPathTooLong` | `InvalidArgument` |
| `NotFound`, `SlaveError` with code `NotFound` | `NotFound` |
| `SandboxStopped`, `HostNotConfigured`, `NoDriver`, `DriverUnavailable`, `BinaryNotFound`, `LibraryNotFound`, `LibraryTooOld`, `NotSigned`, `UnsupportedCapability`, `PlatformMismatch` | `FailedPrecondition` |
| `BootTimeout`, `ExecTimeout` | `DeadlineExceeded` |
| `TooManySessions`, `InputQueueFull` | `ResourceExhausted` |
| `SequenceGap` | `OutOfRange` |
| `StreamLost` | `Aborted` |
| `Unauthorized` | `Unauthenticated` |
| `SlaveError` with code `PermissionDenied` | `PermissionDenied` |
| `SubstrateExited`, `SubstrateApi`, `SlaveHandshake`, other `SlaveError`, `Io`, artifact and image variants | `Internal` |
| `Rpc { code, .. }` | that code |

`SlaveError.code` is `SlaveErrorCode`: `BadRequest`, `NotFound`, `PermissionDenied`,
`SpawnFailed`, `RootSetupFailed`, `MountFailed`, `Io`, `AlreadyExists`, `NotPrepared`,
`Internal`. Text fields are cut to `max_error_message` in `to_connect`.

### 6.7 `Sequence`

```rust
#[derive(Debug, Default)]
pub struct Sequence { next: u64 }
pub enum SequenceCheck { Apply, Duplicate, Gap }
impl Sequence {
    pub fn next(&self) -> u64;
    /// For a counter that grows by 1 (ExecInput.seq).
    pub fn accept(&mut self, n: u64) -> SequenceCheck;
    /// For a byte offset (FileWriteChunk.offset): `len` is added on Apply.
    pub fn accept_span(&mut self, offset: u64, len: u64) -> SequenceCheck;
}
```

`accept_span(offset, len)`: `offset == next` gives `Apply` and `next += len`;
`offset + len <= next` gives `Duplicate`; every other case gives `Gap` (this includes a
chunk that overlaps the end).

### 6.8 Driver interface

```rust
pub trait SandboxDriver: Send + Sync + 'static {
    fn id(&self) -> DriverId;
    /// Checks the host. Starts nothing. Ends in rpc_timeout or sooner.
    fn probe(&self, ctx: Ctx) -> BoxFuture<'static, HostReport>;
    /// Starts one substrate. Emits progress, then one result.
    /// `deadline`: the launch must give its result before this time, or fail with
    /// `BootTimeout`. The control plane owns the deadline and uses the same one for the
    /// readiness wait and `Prepare`.
    fn launch(&self, ctx: Ctx, id: SandboxId, spec: SandboxSpec,
              deadline: foundation_compact::Instant) -> LaunchStream;
    /// Finds the substrate of a stored record again, after the control plane restarted.
    /// `Ok(None)`: the substrate does not exist any more. A driver whose substrates die
    /// with the control plane's process returns `Ok(None)` and removes what is left of
    /// that sandbox on the host.
    fn attach(&self, ctx: Ctx, record: &StoredRecord) -> BoxFuture<'_, SandboxResult<Option<Substrate>>>;
    /// The container control of this driver, when it can run a container with no sandbox.
    /// The default is `None` for a microVM driver. `SandboxManager::containers` returns the
    /// control of the first driver in its order that has one.
    fn containers(&self) -> Option<Arc<dyn ContainerControl>> { None }
}

/// What a control plane keeps about one sandbox outside its memory.
pub struct StoredRecord {
    pub id: SandboxId, pub driver: DriverId, pub spec: SandboxSpec,
    pub state: SandboxState, pub created_unix_ms: u64,
    pub endpoint: Option<SlaveEndpoint>,     // None while the state is Creating and the driver did not answer yet
}
pub type LaunchStream =
    Box<dyn StreamIterator<D = SandboxResult<Substrate>, P = CreateProgress> + Send + 'static>;

/// A started substrate. The slave in it may not answer yet.
pub struct Substrate {
    pub endpoint: SlaveEndpoint,
    pub root: RootSetup,                  // what the control plane sends in Prepare
    pub mounts: Vec<GuestMount>,
    pub handle: Box<dyn SubstrateHandle>,
}
pub enum SlaveEndpoint {
    Unix { path: PathBuf },
    FirecrackerVsock { uds: PathBuf, port: u32 },
    Tcp { host: String, port: u16 },
    CloudflarePort { port: u16 },
}
pub trait SubstrateHandle: Send + Sync + 'static {
    /// Completes when the substrate stops by itself.
    fn exited(&self) -> BoxFuture<'_, SubstrateExit>;
    /// Asks for an exit and waits up to `grace`; then forces it.
    fn terminate(&self, grace: Duration) -> BoxFuture<'_, SandboxResult<SubstrateExit>>;
    fn kill(&self) -> BoxFuture<'_, SandboxResult<SubstrateExit>>;
    /// The last bytes of the substrate logs, for error messages.
    fn log_tail(&self, max: usize) -> BoxFuture<'_, Vec<u8>>;
    /// Removes every host resource. Safe to call two times.
    fn cleanup(&self) -> BoxFuture<'_, SandboxResult<()>>;
    /// The container under this substrate, when the substrate is a container.
    /// The default is `None` for a microVM or a process.
    fn container(&self) -> Option<ContainerHandle> { None }
    /// The error for a substrate that stopped during a start. The default is
    /// `SubstrateExited { code, log_tail }`. A driver whose exit codes have a meaning
    /// (libkrun, feature 09) gives a more exact error.
    fn exit_error(&self, exit: &SubstrateExit, log_tail: Vec<u8>) -> SandboxError {
        SandboxError::SubstrateExited { code: exit.code, log_tail }
    }
}
pub struct SubstrateExit { pub code: Option<i32>, pub signal: Option<i32>, pub forced: bool }
pub struct HostReport { pub driver: DriverId, pub usable: bool, pub checks: Vec<HostCheck>, pub capabilities: Capabilities }
pub struct HostCheck { pub name: String, pub ok: bool, pub message: String }
```

The readiness wait (call `Info` until it answers) and `Prepare` are in the control plane
(feature 02), not in a driver. A driver only starts and stops.

### 6.9 Side-effect bundles

```rust
/// Control plane, native.
#[derive(Clone)]
pub struct SandboxHost {
    pub processes: Arc<dyn ProcessSpawner>,
    pub fs: Arc<dyn HostFs>,
    pub connector: Arc<dyn SlaveConnector>,
    pub config: Arc<HostConfig>,
}
/// Turns an endpoint into an RPC transport.
pub trait SlaveConnector: Send + Sync + 'static {
    fn connect(&self, ctx: &Ctx, endpoint: &SlaveEndpoint, limits: &SandboxLimits)
        -> SandboxResult<Arc<dyn foundation_connectrpc::shared::transport::Transport>>;
}
pub struct HostConfig {
    pub state_dir: PathBuf,              // run directories; short (socket path limit)
    pub cache_dir: PathBuf,
    pub slave_path: Option<PathBuf>,     // agent-slave for the guest architecture
    pub firecracker_path: Option<PathBuf>,
    pub krun_runner_path: Option<PathBuf>,
    pub libkrun_path: Option<PathBuf>,
    pub driver_order: Vec<DriverId>,     // default: firecracker, libkrun, docker
}
pub trait ProcessSpawner: Send + Sync + 'static {
    fn spawn(&self, spec: ProcessSpec) -> SandboxResult<Box<dyn ChildProcess>>;
}
pub struct ProcessSpec {
    pub program: PathBuf, pub args: Vec<String>,
    pub env: Vec<(String, String)>,      // the full environment; nothing is inherited
    pub cwd: PathBuf,
    pub stdout: PathBuf, pub stderr: PathBuf,   // files, opened for append
    pub kill_with_parent: bool,
    /// File descriptors that the child inherits, as (number in the child, descriptor).
    /// Empty except for the libkrun lifeline on macOS (feature 09).
    /// Unix only: `OwnedFd` does not exist on wasm32-unknown-unknown, and no driver
    /// runs a process there. The whole process type set is `#[cfg(unix)]`.
    #[cfg(unix)]
    pub extra_fds: Vec<(i32, std::os::fd::OwnedFd)>,
}
pub trait ChildProcess: Send + Sync + 'static {
    fn pid(&self) -> u32;
    fn signal(&self, signal: i32) -> SandboxResult<()>;
    fn wait(&self) -> BoxFuture<'_, SandboxResult<ProcessExit>>;   // can be awaited more than once
    fn try_wait(&self) -> SandboxResult<Option<ProcessExit>>;
}
pub trait HostFs: Send + Sync + 'static {
    fn create_dir_all(&self, path: &Path, mode: u32) -> SandboxResult<()>;
    fn remove_dir_all(&self, path: &Path) -> SandboxResult<()>;
    fn write(&self, path: &Path, data: &[u8]) -> SandboxResult<()>;
    fn read(&self, path: &Path, max: usize) -> SandboxResult<Vec<u8>>;
    fn tail(&self, path: &Path, max: usize) -> SandboxResult<Vec<u8>>;
    fn exists(&self, path: &Path) -> bool;
}
```

`SlaveHost` (the slave's bundle) is defined in feature 01, in `shared/host.rs`, as a trait
set for processes, mounts and files in the guest. `CloudflareHost` is defined in feature 07.
Each has `from_ctx` that returns `HostNotConfigured` when the entry is missing.

`check_socket_path(path)`: a UDS path has a limit of 104 bytes on macOS and 108 on Linux,
with the end zero byte. The function returns `SocketPathTooLong { path, max: 103 }` when the
path is longer than 103 bytes.

### 6.10 Small shared types

```rust
pub struct GuestMount { pub tag: String, pub guest_path: String, pub read_only: bool }
pub enum FsType { Ext4, Squashfs }
pub enum GuestArch { X86_64, Aarch64 }            // GuestArch::host() gives the host's
pub enum ImageRef { Tag(String), Key(String) }    // used by RootFs::Image; resolved in feature 12
pub struct ProcessExit { pub code: Option<i32>, pub signal: Option<i32> }
pub type BoxFuture<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;
pub type BoxByteStream = Pin<Box<dyn futures::Stream<Item = SandboxResult<Vec<u8>>> + Send>>;
pub type ExecEventStream = Pin<Box<dyn futures::Stream<Item = SandboxResult<ExecEventMsg>> + Send>>;
pub type FileChunkStream = Pin<Box<dyn futures::Stream<Item = SandboxResult<FileChunk>> + Send>>;
/// `impl ByteStream` in a signature means: any `futures::Stream<Item = SandboxResult<Vec<u8>>> + Send + 'static`.

// The redacted secret is spec 86's `foundation_auth::Secret`. Do not define one here.
// Use `Secret::new`, `Secret::expose`, `Secret::ct_eq` and `extract_bearer_token`.

impl SandboxSpec { pub fn new(rootfs: RootFs) -> Self; }                  // every other field has its default
impl Command { pub fn new<I, S>(argv: I) -> Self where I: IntoIterator<Item = S>, S: Into<String>; }
```

`SandboxLimits` is a struct with one public field for each row of requirements section 6.3
(`Duration` for a time, `usize` for a size or a count), a `Default` implementation with
those values, and one builder method `with_<field>` for each. It also has
`input_retry_timeout` (30 s; feature 02, section 6.6), `max_unpack_entries` (1 000 000)
and `max_unpack_bytes` (16 GiB) (feature 12).

Fields of the `SandboxError` variants:

| Variant | Fields |
|---|---|
| `NoDriver` | `reports: Vec<HostReport>` |
| `DriverUnavailable` | `driver: DriverId, reason: String` |
| `BinaryNotFound`, `LibraryNotFound` | `name: String` |
| `LibraryTooOld` | `symbol: String` |
| `InvalidSpec` | `field: String, reason: String` |
| `UnsupportedCapability` | `capability: String` |
| `PlatformMismatch` | `expected: PlatformKind, actual: PlatformKind` |
| `SocketPathTooLong` | `path: String, max: usize` |
| `SubstrateExited` | `code: Option<i32>, log_tail: Vec<u8>` |
| `SubstrateApi` | `status: u16, message: String` |
| `BootTimeout` | `stage: String, log_tail: Vec<u8>` |
| `NotFound` | `what: String` |
| `SlaveError` | `code: SlaveErrorCode, errno: Option<i32>, message: String` |
| `ArtifactHashMismatch` | `expected: String, actual: String` |
| `ArtifactUnsafePath` | `path: String` |
| `ArtifactTooLarge` | `limit: u64, message: String` |
| `ImageArchMismatch` | `image: String, host: String` |
| `BuildStepFailed` | `line: u32, exit: Option<i32>, signal: Option<i32>` |
| `Rpc` | `code: String, message: String` |
| `Io` | `op: String, message: String` |
| the others | none |

### 6.11 What later features add to these types

Feature 00 defines the types above so that the MVP features agree. Later features extend
them. Each addition is listed here so that an implementer of feature 00 leaves room and an
implementer of a later feature knows where the type lives. Each later feature has the exact
definition and its tests.

| Feature | Addition |
|---|---|
| 03 | `HostFs::rename`, `HostFs::create_file`; `ArtifactLimits`; `HostConfig.artifact_limits` |
| 07 | The Cloudflare `ContainerControl` and `ContainerOps`; the DO-level `ContainerApi` stays a private trait |
| 08 | `CloudflareDeployer`, `DeploymentPlan`, `DeploymentOutcome`, `DeploymentStatus`, `DeployError` |
| 09 | `DriverId::Libkrun` is already here; no new type |
| 10 | `DockerContainerControl` and `DockerContainerOps`; `HostConfig`: nothing; `FileRecordStore` in `native/` |
| 16 | `DriverId::DockerSbx` (display string `docker-sbx`); `HostConfig.sbx_path` |
| 17 | nothing |
| 11 | **Dropped 2026-12-12:** `SandboxSpec.parent`, `SandboxSpec.nested_host`, `DriverId::Nested`, `SlaveEndpoint::Parent`, `Substrate.calls`. Nested sandboxes are not supported. |
| 12 | `RootMode::Writable`; `Command.user`, `ExecRequest.user`; the four `Unpack*` calls in both services and in `ExecFileCalls`; `HostFs::clone_file`, `HostFs::lock_exclusive`; `HostConfig.mkfs_ext4_path`; `ImageLimits` |

`DriverId::Nested`, its variants and the feature 11 additions are dropped (2026-12-12).
The nested-drop change removes them with a version bump of the crate.

### 6.12 `SandboxProvider` and `SandboxHandle`

Requirements section 6 has the trait. `SandboxHandle` is a struct that holds an
`Arc<dyn SandboxOps>`:

```rust
pub trait SandboxOps: Send + Sync + 'static {
    fn info(&self) -> SandboxInfo;
    fn exec(&self, command: Command) -> BoxFuture<'_, SandboxResult<ExecHandle>>;
    fn write_file(&self, path: String, mode: u32, data: BoxByteStream) -> BoxFuture<'_, SandboxResult<u64>>;
    fn read_file(&self, path: String) -> BoxFuture<'_, SandboxResult<FileStream>>;
    fn stop(&self) -> BoxFuture<'_, SandboxResult<ExitReport>>;
    fn kill(&self) -> BoxFuture<'_, SandboxResult<ExitReport>>;
    /// The container under this sandbox, when the substrate is a container.
    fn container(&self) -> Option<ContainerHandle> { None }
    /// The low-level calls of this sandbox (feature 02, section 6.6). `ControlService`
    /// uses them to pass a remote caller's calls through with no change.
    fn calls(&self) -> Arc<dyn ExecFileCalls>;
}
```

Feature 00 defines the opaque handle layer that these signatures need, in
`shared/handles.rs`: `ExecFileCalls` (the trait), `ExecHandle`, `FileStream`, `ExecEvents`,
`ExecStdin` and `CreateStream`. Each is a newtype over a future, a stream or a trait object,
with the constructors that feature 02 and the drivers call. Feature 02 adds their
behaviour; it does not redeclare them. `SandboxHandle::run` is a provided
function on top of `exec` (feature 02). `SandboxHandle::container()` returns
`self.ops.container()`. It is the bridge from the command surface to the container surface.

### 6.13 Container control

A container is the substrate of a sandbox, and it is also a first-class object. A caller can
start a container, talk to it, and stop it without a sandbox. This is the surface that the
agent-rpc Cloudflare host (spec 83 feature 06) uses. The sandbox handle and the container
handle have the same shape: a small object over a trait, with methods that take no `Ctx`.

```rust
/// A container runtime that the platform can drive. Docker and Cloudflare implement it.
pub trait ContainerControl: Send + Sync + 'static {
    /// Starts one container and returns its handle. The handle owns the container until
    /// `destroy`.
    fn start(&self, ctx: Ctx, spec: ContainerSpec) -> BoxFuture<'_, SandboxResult<ContainerHandle>>;
    /// Finds a container that this control started, after a restart. It never starts one.
    fn get(&self, ctx: Ctx, id: &ContainerId) -> BoxFuture<'_, SandboxResult<Option<ContainerHandle>>>;
    /// Lists the containers that this control knows.
    fn list(&self, ctx: Ctx) -> BoxFuture<'_, SandboxResult<Vec<ContainerInfo>>>;
}

/// A cheap handle to one container. `SandboxHandle` has the same shape for commands and files.
#[derive(Clone)]
pub struct ContainerHandle { id: ContainerId, ops: Arc<dyn ContainerOps> }
pub trait ContainerOps: Send + Sync + 'static {
    fn info(&self) -> ContainerInfo;
    fn capabilities(&self) -> ContainerCapabilities;
    /// Sends one HTTP request to a port in the container. The response body streams.
    fn fetch(&self, port: u16, request: PortRequest) -> BoxFuture<'_, SandboxResult<PortResponse>>;
    /// Runs one command. `UnsupportedCapability { capability: "exec" }` when the runtime
    /// cannot run a command. Cloudflare runs commands through the sandbox slave; Docker
    /// uses the Docker Engine.
    fn exec(&self, command: Command) -> BoxFuture<'_, SandboxResult<ExecHandle>>;
    fn signal(&self, signo: i32) -> BoxFuture<'_, SandboxResult<()>>;
    /// Completes when the container exits by itself.
    fn wait(&self) -> BoxFuture<'_, SandboxResult<SubstrateExit>>;
    /// Stops the container with a grace period, then forces it.
    fn stop(&self, grace: Duration) -> BoxFuture<'_, SandboxResult<SubstrateExit>>;
    /// Removes the container and every resource it holds. Safe to call two times.
    fn destroy(&self) -> BoxFuture<'_, SandboxResult<()>>;
    /// The last bytes of the container log, for error messages.
    fn log_tail(&self, max: usize) -> BoxFuture<'_, SandboxResult<Vec<u8>>>;
}
impl ContainerHandle {
    pub fn new(id: ContainerId, ops: Arc<dyn ContainerOps>) -> Self;
    pub fn id(&self) -> &ContainerId;
    pub fn info(&self) -> ContainerInfo;
    pub fn capabilities(&self) -> ContainerCapabilities;
    pub async fn fetch(&self, port: u16, request: PortRequest) -> SandboxResult<PortResponse>;
    pub async fn exec(&self, command: Command) -> SandboxResult<ExecHandle>;
    pub async fn signal(&self, signo: i32) -> SandboxResult<()>;
    pub async fn wait(&self) -> SandboxResult<SubstrateExit>;
    pub async fn stop(&self, grace: Duration) -> SandboxResult<SubstrateExit>;
    pub async fn destroy(&self) -> SandboxResult<()>;
    pub async fn log_tail(&self, max: usize) -> SandboxResult<Vec<u8>>;
}

pub struct ContainerSpec {
    pub image: String,                       // Docker tag, or the image name that the Worker config sets
    pub entrypoint: Vec<String>,             // empty: the image default
    pub env: Vec<(String, String)>,          // no secret is ever put in the image
    pub network: NetworkMode,                // Host enables the container network
    pub resources: ContainerResources,
    pub labels: Vec<(String, String)>,
}
pub struct ContainerResources {
    pub vcpus: Option<u8>,                   // Docker only
    pub memory_mib: Option<u32>,             // Docker only
    pub instance_type: Option<String>,       // Cloudflare only; "lite" is the minimum
}
pub struct ContainerInfo {
    pub id: ContainerId,
    pub driver: DriverId,
    pub image: String,
    pub status: ContainerStatus,
    pub created_unix_ms: u64,
    pub resources: ContainerResources,
}
pub enum ContainerStatus { Starting, Running, Stopped, Failed }
pub struct ContainerCapabilities {
    pub exec: bool,
    pub port_fetch: bool,
    pub signal: bool,
    pub logs: bool,
}
pub struct ContainerId(String);              // 1 to 64 characters: [A-Za-z0-9_.-]
impl ContainerId { pub fn new(value: String) -> SandboxResult<Self>; pub fn as_str(&self) -> &str; }

pub struct PortRequest { pub method: String, pub path: String, pub headers: Vec<(String, String)>, pub body: Vec<u8> }
pub struct PortResponse { pub status: u16, pub headers: Vec<(String, String)>, pub body: BoxByteStream }
pub enum PortError { NotListening, Other(String) }   // Other text is cut to max_error_message
```

Rules:

- A `ContainerHandle` is the only writer of its container. Two handles for one container
  (after a restart) share the same `ContainerId`; the runtime makes the operations
  idempotent.
- `start` is the only operation that creates a container. `get` never starts one.
- `destroy` is idempotent. After it, every other call fails with `NotFound`.
- `stop` is a graceful stop with a forced end after the grace period. `stop(Duration::ZERO)`
  is the forced form; there is no separate `kill`.
- The response body of `fetch` streams. The request body is one small message, at most
  `max_message_bytes` (a Worker cannot stream a request body).
- `PortError::{NotListening, Other}` is the error of the adapter's private port call.
  `ContainerOps::fetch` maps it to `SandboxError::Rpc { code: Unavailable, message }` and
  keeps the platform's text, cut to `max_error_message`.
- `ContainerSpec.env` is the container environment. It is not the sandbox environment.
  Secrets come from the deployer or the operator, never from the image.
- `ContainerCapabilities` says what the runtime can do. A caller checks it before it calls
  a method that may be absent. An absent method returns
  `UnsupportedCapability { capability }`.
- `SandboxHandle::container()` returns the handle of a container-backed sandbox, or `None` for a
  microVM. `SubstrateHandle::container()` has a default that returns `None`.
- `SandboxManager::containers()` returns the `ContainerControl` of its first driver that
  has one, so a local caller starts a container with no sandbox. A remote caller builds a
  `DoContainerClient` over its transport instead. Feature 07 has both.

## 7. Tests

`backends/foundation_sandbox/tests/contract_*.rs`. Property tests use
`proptest` (latest stable, a dev-dependency of this crate) with a fixed seed in one
`ProptestConfig` per test file. `foundation_core` has no property-test crate; its
dev-dependencies are not transitive, so this crate declares its own.

| Law or scenario | Test | Oracle |
|---|---|---|
| I1, I2, "A message survives a round trip" | `message_roundtrip` (property: generated values of each type) | identity |
| I3 | `no_request_streaming` (the generated service descriptors have only unary and server-streaming kinds) | example |
| I4, "A spec with a wrong root kind is refused", "The first failed rule wins" | `spec_validate` (one case for each rule), `spec_validate_first_rule_wins` | expected outcome |
| I5, "An error keeps its type across RPC" | `error_wire_roundtrip` (property: every variant with generated fields), `error_code_table` (each variant, its code) | identity, example |
| "An unknown remote error is still an error" | `error_without_detail` | expected outcome |
| I6, the three sequence scenarios | `sequence_accept` (property: any series of numbers against a model that is a plain counter), `sequence_span` | stateful model |
| I7, "No side-effect bundle, no fall-back" | `host_not_configured` | expected outcome |
| I8 | `limits_defaults` | example |
| I9 | `ids_are_deterministic` | identity |
| I10 | the verify command below | build |
| "A socket path that is too long is refused" | `socket_path_limit` (103 passes, 104 fails) | bound |
| `Sequence` at its limit | `sequence_at_u64_max` (`accept(u64::MAX)` on a counter at `u64::MAX` gives `Gap`, with no overflow) | bound |
| `ExitStatus` | `exit_status_one_of` (the two constructors `ExitStatus::code(n)` and `ExitStatus::signal(n)` are the only way to make one; exactly one field is `Some`) | example |
| `HostReport` over RPC | `host_report_roundtrip` | identity |
| Container handle, law L11 | `container_handle_roundtrip` (a fake `ContainerOps`: start, fetch, exec, wait, stop, destroy) | identity |
| `UnsupportedCapability`, "An error keeps its type across RPC" | `unsupported_capability` (a handle with `exec: false` gives the error; it keeps its type over RPC) | expected outcome |
| `ContainerId` | `container_id_shape` (1 to 64 characters; a path separator or a space is refused) | bound |
| Port response body | `port_response_streams` (a 10 MiB body arrives in chunks; the fake never holds more than 2 chunks) | bound |

## 8. Verify

```bash
cargo fmt --all --check
cargo clippy -p foundation_sandbox --all-targets --profile uat --no-deps -- -D warnings
cargo test -p foundation_sandbox --profile uat contract
cargo check -p foundation_sandbox --no-default-features --target wasm32-unknown-unknown --profile uat
cargo check -p foundation_sandbox --no-default-features --target x86_64-unknown-linux-musl --profile uat
```

## 9. Done when

- The crate exists, is in `ci/packages.toml`, and builds for native, wasm32 and musl with
  no default feature.
- Each scenario of section 5 and each row of section 7 passes.
- Both service traits exist, and every call is unary or server-streaming.
- No limit is a `const` in a code path.

## 11. Design corrections (2026-11-24, before implementation)

Five places in this file did not match the tree. The feature now says:

1. **Property tests.** `foundation_core` has no property-test crate, and a dev-dependency is
   not transitive. This crate declares `proptest` (latest stable) itself. Its tests use one
   `ProptestConfig` with a fixed seed per file.
2. **`ProcessSpec.extra_fds`.** `std::os::fd::OwnedFd` does not exist on
   `wasm32-unknown-unknown`, and invariant I10 requires that target to build. The process
   type set (`ProcessSpec`, `ChildProcess`, `ProcessExit`) is `#[cfg(unix)]`; the wasm build
   omits it because no driver runs a process there.
3. **`SlaveHost`.** Feature 01 owns it (`shared/host.rs`). Feature 00 defines `SandboxHost`
   only.
4. **Handle types.** Feature 00 defines `ExecFileCalls`, `ExecHandle`, `FileStream`,
   `ExecEvents`, `ExecStdin` and `CreateStream` in `shared/handles.rs`; feature 02 adds
   their behaviour.
5. **`foundation_auth`.** It is a dependency (`default-features = false`) for `Secret` and
   `extract_bearer_token`. The `secret_is_redacted` test left this feature: feature 00 holds
   no secret, and spec 86 tests `Secret` redaction.
