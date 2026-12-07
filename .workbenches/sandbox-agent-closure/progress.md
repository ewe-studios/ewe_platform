# Closure progress

The secure client, agent host separation, and Firecracker example have separate worker assignments.
The next verification task covers the current Cloudflare stream failure.

| Check | Observation |
| --- | --- |
| Sandbox proof | The December 7 native sandbox job passes. The Cloudflare product stream test times out. [Run](https://github.com/ewe-studios/ewe_platform/actions/runs/47773457576) |
| Cloudflare failure | Seven product tests pass. The raw stream test fails at the client deadline. [Issue 1559](https://github.com/ewe-studios/ewe_platform/issues/1559) |
| Live key management | The December 6 workflow skips the live test step. Real-account verification remains open for this run. [Run](https://github.com/ewe-studios/ewe_platform/actions/runs/47647385909) |
| Firecracker networking | The guest networking issue remains open. [Issue 1095](https://github.com/ewe-studios/ewe_platform/issues/1095) |
| Container model host | The container model host depends on the serving command and service supervision. [Issue 1276](https://github.com/ewe-studios/ewe_platform/issues/1276) |

## Feature 14. Secure native client

The client verifies the server certificate and requires HTTP/2 protocol negotiation.
The call tries another resolved address after a refused connection within the original connection deadline.
The default test suite passes 279 tests before the Internet Protocol version 6 (IPv6) repair.
It includes cleartext calls and cancellation.

```sh
cargo test -p foundation_connectrpc --profile uat --features testing
```

The focused secure client suite passes all 16 tests on the final source.
It covers certificate trust, server identity, protocol negotiation, and IPv6.

```sh
cargo test -p foundation_connectrpc --profile uat --features testing,h2-tls --test h2_tls_tests
```

The full default and secure suite reruns on the final source are pending.
