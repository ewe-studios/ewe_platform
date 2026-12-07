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

## Spec 83 acceptance audit

The combined pull request lands features 04, 05, 06, and 08.
Record the acceptance results separately from the merge.
[Combined feature merge](https://github.com/ewe-studios/ewe_platform/pull/1009)

| Feature | State | Evidence and remaining checks |
| --- | --- | --- |
| 00 Worker readiness | Partial | Tasks T1 through T6 have build and local mock evidence. Spec 92 records live Workers AI and OpenRouter results from a separate sandbox demo. Deploy and verify both named examples, `cf-agent-loop` and `cf-cloud-provider`. |
| 04 Native host and deterministic simulation | Covered in the recorded sweep | The macOS sweep records 168 default agent tests, 173 GGUF tests, and four tests in the isolated simulation workspace. The current `TestWorld` uses the production registry. Its test compares two traces for each of 32 fixed seeds. Keep the native socket proof and the simulation case on the renamed package's next full run. |
| 05 Worker host and web client | Partial | The Miniflare test covers Worker access, instance storage and turns. The agent migration test also covers a restart. The web client tests cover payload validation and identity stores. The configured runner uses Node. Check a complete turn from a headless browser against the local Worker and keep the browser result. |
| 06 Cloudflare host | Partial | Source tests cover the deployment plan, the container handle, the fetch transport, and the capability refusal. A real sandbox container that calls an external model does not prove a model server inside the container. Check Connect and gRPC-Web streaming on the deployed thin Worker, the Worker-to-native call, and a complete GGUF turn inside a Cloudflare container started by the platform deployer. |
| 08 Key protection | Partial | The key-store, migration, rotation, and archive tests cover their library paths. Spec 92 records successful WebCrypto, Vault Transit, and AWS and Google Cloud KMS checks. A native agent starts with the legacy keys, the migration removes those keys, and the same host then fails to start. The archive tests use injected sealers. Verify the configured native key source, existing certificate trust, and rollover with a host restart. |

[Real registry and single-thread simulation](https://github.com/ewe-studios/ewe_platform/issues/908)
[Simulation workspace isolation](https://github.com/ewe-studios/ewe_platform/issues/1048)
[Container model host gaps](https://github.com/ewe-studios/ewe_platform/issues/1276)
[Encrypted archive format](https://github.com/ewe-studios/ewe_platform/issues/1051)
[Worker archive sealer](https://github.com/ewe-studios/ewe_platform/issues/1386)
[Native key startup after migration](https://github.com/ewe-studios/ewe_platform/issues/1585)
[Native signing key overlap](https://github.com/ewe-studios/ewe_platform/issues/1589)
[Hosted Vault Transit check](https://github.com/ewe-studios/ewe_platform/actions/runs/47812567426/job/146606495143)

### Next checks

The agent runtime worker owns these checks after features 08 and 09 and the native key repair.

1. Run the feature 05 web client in a headless browser against the local Worker.
   Check an authenticated turn and consumption of the streamed response.
2. Run the feature 06 live Worker path with Connect and gRPC-Web.
   Check the remote agent path and start the native GGUF server in a Cloudflare container.
   Record the service response, model path, and cleanup for the deployed target.
3. Deploy both feature 00 examples to a test account.
   Check Workers AI in `cf-agent-loop` and live OpenRouter in `cf-cloud-provider`.
   Keep the recorded local mock tests and remove the test deployments after verification.
