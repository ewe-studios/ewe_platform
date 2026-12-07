# Feature 07. Chat with two remote services

The owner approves the Cloud Run demonstration.
The demonstration uses the secure client from feature 14 and the model service from feature 08.

## Outcome

The operator starts a native client on a local machine.
The client lists two independent Cloud Run services and receives one streamed model answer from each.
Each remote deployment owns its model credentials. The local client holds its service credentials.

## Service roles

```mermaid
sequenceDiagram
    participant C as Local client
    participant A as Cloud Run service A
    participant B as Cloud Run service B
    participant M as OpenRouter
    C->>A: Send an authenticated turn
    A->>M: Request the model response
    M-->>A: Stream the first answer
    A-->>C: Return the first answer
    C->>B: Send an authenticated turn
    B->>M: Request the model response
    M-->>B: Stream the second answer
    B-->>C: Return the second answer
```

Each service authenticates its own caller and streams the answer from its model host.

Feature 07 names the remote deployments slaves. Feature 08 assigns model turns to the agent service.
The model service handles chat inside the remote deployment. The sandbox slave handles guest commands and files.

## Worker brief

1. Verify the secure client through the normal local client entry point.
2. Verify that the service listener accepts the cleartext HTTP/2 connection from Cloud Run.
3. Configure both services with separate endpoints and service credentials.
4. Keep the provider credential in the remote secret store.
5. Provide deploy, test, and destroy commands in the example directory.
6. Run the local client against both services. Verify the provider and a streamed answer from each.
7. Send a request without a service credential. Verify the typed authentication error.
8. Remove the resources that the test creates. Verify that both services and the uploaded test image are gone.

HTTP/2 means Hypertext Transfer Protocol version 2.
The [original feature](../../../../../specifications/92-sandbox-and-agent-rpc-closure/features/07-gcp-cloudrun-demo/feature.md) defines the service limits, image, commands, and output.
Record the two service addresses and the test results. Exclude credential values.
