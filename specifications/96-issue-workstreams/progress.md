# Specification 96 progress

This specification closes high-severity issues that belong to the spec 92
closure. It adds no new feature.

## Set 2: wasm, Hypertext Transfer Protocol (HTTP) and valtron

Branch `fix/ws-wasm`.

| Issue | State | Commit | Evidence |
|---|---|---|---|
| #699 | fixed | `573db0c90`, `c94e8a25c` | The process suite passes 20 tests. The old import fails with E0432. Removing the child owner's drop cleanup fails both drop tests. |
| #1084 | fixed | `7ab6612aa` (fix), `6cffcfc6f` (test) | The test proves that a query token reaches only the enabled query field. Red on the old line, green 4 passed. |
| #1199 | fixed | `9d9f70482`, `4365225c0`, `65859b139` | Red: one lookup poll took 995.5 ms and warned at 1,000,400 microseconds. Green: the lookup parks; 20 of 20 group runs pass. |

Follow-up findings from this set, now fixed:

| Issue | State | Commit | Evidence |
|---|---|---|---|
| #1390 | fixed | `0c2d44bcb` | The request URL trace names the path and the query keys. Red printed the secret; green `2 passed`. |
| #1391 | fixed | `22b37f2ef` | Two runs on one host: a signal cancels both. Red failed at its 10 s deadline; green passes in 0.11 s. |
| #1392 | fixed | `b824f36da` | The request task pulls its child without waiting. Red waited 20.0 s; green takes 0.00 s and the longest send poll is 1.37 ms. |

After #1392 the 35-test provider fault-injection group passed 20 of 20 runs
with no slow-poll warning (11.87 s to 13.23 s).

One environment finding is filed as #1399 (low): the `foundation_tasks`
`discovery` test's child `cargo run` fails with "1 nightly option were parsed"
under the machine cargo configuration. The other 20 process tests pass.

## Next

- #1399 (low): make the discovery test independent of the ambient cargo
  configuration.
- The branch is pushed. No pull request was opened, as the coordinator asked
  for a report instead.
