# Learnings

## Verify the distinct owner boundary

A successful second create cannot prove that the first create succeeded.
The fixture checks both responses and reads both Durable Object identifiers from the instance index.
The model stub observes the actual prompt histories on the local Worker.
History for the second owner contains its own marker and no marker from the first owner.
[Issue #987](https://github.com/ewe-studios/ewe_platform/issues/987)

## Feature 00 T7 Worker ingress

Distinguish an HTTP response from the Worker from a provider error in its event stream.
The example gate returns HTTP 401 for an unauthorized request.
The error response from the outer path carried no gate marker.
Read only the first 256 error bytes and record the known markers.
Keep both example rows open until the authorized ingress returns the expected stream.

## Feature 06 model transport and registrar

The request-scoped Workerd Fetch control reached the native model server.
The previous generated agent client hung before its first outbound request.
A diagnostic executor poll produced an outbound request but did not deliver the model event.
The repair keeps the Fetch response and the protocol reader within the calling request.
It preserves bounded body flow, terminal status and ownership of the transport on drop.

The Worker model list contains typed provider names, model identifiers and secret references.
The older remote agent helper reads a deployment URL and optional bearer secret.
Its public Worker entry does not select or call the helper.
Evidence for direct remote transport does not establish public owner isolation.

The current manifest selects one native listener and one security policy.
The local registrar test uses the supported private TCP loopback policy.
The deployed model demo also declares a loopback service rather than a public container listener.

The request cancellation test returns the typed canceled status after the first frame.
The next Fetch succeeds on the same host.
All 28 ConnectRPC WebAssembly integration cases pass in both Workerd and Chromium.
The optional strict WebAssembly profile has a separate lint repair.
[ConnectRPC WebAssembly lint issue #1832](https://github.com/ewe-studios/ewe_platform/issues/1832)

## Feature 06 Workers AI protocols

A local Workers AI fixture can hold the second server-sent event until the client receives the first text event.
The test checks that both protocol clients receive text before the provider sends the remainder.
The hosted proof uses the real Workers AI binding.
It verifies public streaming and terminal handling through each protocol. Provider event timing comes from the local REST check.

### Feature 00 hosted Worker fixture

The initial 404 comes before the deployment route is ready.
The authorized route later returns the test gate's marked HTTP 401.
The generated WebAssembly (Wasm) default export is a Worker entry-point class.
The test subclasses that class and calls its instance method with the platform context.
The trusted curl client verifies the transport certificate.
The local Python client used an incomplete trust store and failed before the application request.

The deployed mock returned HTTP 404 when the example used the mock
`workers.dev` route. The test uses a named HTTP service binding instead.
The temporary fixture sends only the configured model request through that
binding. The provider response still runs through the example's client and
parser.
[Cloudflare HTTP service bindings](https://developers.cloudflare.com/workers/runtime-apis/bindings/service-bindings/http/)

### Verify typed model frames in the container

The model reply in the test must include the required provider fields before the agent can decode its text.
The fixture uses the complete server-sent event response and validates the agent's typed terminal frame.
The test runs the registrar as container process 1, so an extra init supervisor does not mask shutdown behavior.

### Feature 06 model image build environment

The pinned llama.cpp source is `5b1ba66b59ef0e53d614ef525e6c1541855d3ca2`.
The Dark Tower build used newer runtime libraries than the pinned continuous integration image.
The executable failed on missing GNU C and OpenSSL versions.
Building from the same source inside the pinned image resolved the mismatch.
The final executable digest is `815c23db6349e1ce08d8ca40c2789a06533f8dbd7699467825411f6e084bc1a9`.
The model file digest is `ed5fa30c487b282ec156c29062f1222e5c20875a944ac98289dbd242e947f747`.
The model-enabled agent digest is `5954b0cebf911ee0caa383158d0f12d496d27460f33955be0237fc4463f40f0d`.
The agent artifact comes from the verified AMD64 job in workflow run 47992915759.

### Cloudflare container protocol and image updates

Build the native agent inside a system with compatible runtime libraries.
A Dark Tower build required GNU C Library 2.44. The product image supplied version 2.39.
Building inside the product base fixed the loader error.

A healthy placement can belong to a previous image.
Check the container application image and the instance image before using a successful request as release evidence.
The deployed container port forwarded HTTP/1.1. The original authenticated agent accepted only HTTP/2.
Testing inside the container over HTTP/2 alone could not reveal this mismatch.

For a scheduler-backed application, submit a rollout with the target image and instance size.
Wait for completion and match the application's reported image to the requested digest.
The test verified this process with two distinct binaries and the same application identifier.

### Allow authenticated HTTP/1.1 container ingress

Cloudflare ContainerHandle::fetch uses HTTP/1.1 to call the native process. Both protocol routes share the same authentication interceptor.
