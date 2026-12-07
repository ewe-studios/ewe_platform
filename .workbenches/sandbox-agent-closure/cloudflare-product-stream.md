# Cloudflare product stream proof

The product proof must create a sandbox and run a command through the Connect wire format.
Connect is the remote procedure call protocol that carries each message in a frame.
A frame contains a header and the message bytes.
The final frame must mark the end of the stream.

[Issue 1559](https://github.com/ewe-studios/ewe_platform/issues/1559) records a timeout in the raw stream reader.

1. Run the exact product stream test against a fresh Worker with the pinned container and runtime.
2. Determine which operation and network stage time out.
3. Check the server result and duration before changing a deadline.
4. Fix the cause and keep the wire format checks active.
5. Repeat the exact test and the hosted product suite. Check the logs for skipped tests.

The Worker completes container creation in its owning Durable Object before it sends headers.
A Durable Object is a Worker component that owns one sandbox and its state.
The earlier hosted proof measures a cold create at 23.8 seconds.
The raw client uses a default limit of five seconds.
Use the configured Worker boot limit for Create and the configured call limit for Exec.
[Earlier verification](https://github.com/ewe-studios/ewe_platform/pull/1144)
