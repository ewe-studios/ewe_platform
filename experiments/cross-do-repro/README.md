# Two-container Durable Object cross-context reproduction

_Date: 2026-12-02. Host: macOS arm64. Docker through Kiri 27.5.1
(`docker context show` = `kiri`, server `27.5.1`, `linux/aarch64`). Wrangler
4.170.0._

This Worker has one Durable Object class (`ReproDo`) with a container binding
and two bindings to it (`DO_A`, `DO_B`). The entry calls both objects at the
same time. It shows that a container fetch created under one object's request
and polled by a shared executor under the other object's request raises the
cross-Durable-Object error.

## Files

- `wrangler.toml`: one Worker, one Durable Object class, one container, two
  bindings.
- `Dockerfile`: `hashicorp/http-echo:1.0`, which answers every path with `ok`
  on port 8080. The image runs as `linux/amd64` on this arm64 host.
- `src/lib.rs`: the Durable Object and the entry.

## Run

```sh
worker-build --release
npx --yes wrangler@4.170.0 dev --local --port 8850
```

Requests (GET, no headers, no body):

```sh
curl 'http://127.0.0.1:8850/?mode=direct'
curl 'http://127.0.0.1:8850/?mode=pool'
curl 'http://127.0.0.1:8850/?mode=mixed'
```

## Results

| Mode | Result |
|---|---|
| `direct` | `A [200] direct 200; B [200] direct 200` (pass, every run) |
| `pool` | `A [200] pool 200; B [200] pool 200` (pass, every run) |
| `mixed` | fail 5 of 5 runs |

The `mixed` response:

```
A error Error: Cannot perform I/O on behalf of a different Durable Object.
I/O objects (such as streams, request/response bodies, and others) created in
the context of one Durable Object cannot be accessed from a different Durable
Object in the same isolate. This is a limitation of Cloudflare Workers which
allows us to improve overall performance. (I/O type: ReadableStreamSource>);
B [200] pool 200
```

The `wrangler dev` log holds one cross-DO error per `mixed` run, all with
`I/O type: ReadableStreamSource>.

## Modes

- `direct`: `container.get_tcp_port(port).fetch_request(request).await` inside
  the Durable Object's own request.
- `pool`: the same fetch task is sent to one shared valtron pool and the
  object drives the pool itself with `execute(...).into_ready_future().await`.
  The fetch is polled under the request that created it.
- `mixed`: `DO_A` runs `detached`, `DO_B` runs `pool`. `detached` creates the
  container and the TCP fetcher under `DO_A`'s request, sends the fetch future
  to the shared pool with `send`, and awaits a plain oneshot channel. `DO_B`'s
  request drives the shared pool, so the pool polls `DO_A`'s fetch under
  `DO_B`'s request context. The response stream created for `DO_A` is read
  under `DO_B`, and workerd raises the cross-DO error.

## Cause and fix direction

The isolate-wide executor lets one Durable Object's request drive another
object's future. A future that reads a container port, fetcher or response
stream then crosses contexts. This is the class that the sandbox Worker hits
with `ActorCacheInterface` and `TcpPortState`.

Keep every container fetch inside the request that created it. Do not send it
to a pool that another Durable Object's request can drive. A per-object `Ctx`
or pool is not available on wasm today: valtron starts one process-wide pool.
