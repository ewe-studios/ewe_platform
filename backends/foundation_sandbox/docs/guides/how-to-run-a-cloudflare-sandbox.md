# How to run a Cloudflare container sandbox

Use a deployed Worker control plane that offers a Linux container.
Get its real Hypertext Transfer Protocol Secure (HTTPS) endpoint and a private sandbox caller token file.
Use a compatible preview operator for the target subcommand in this guide.

The caller token authorizes sandbox requests. Cloudflare account credentials authorize provisioning.
See [Provision the Worker](../../../../infrastructure/sandbox_worker/README.md#deploy) to set up the service.

## Client terminal

Replace the example endpoint and token file. Use the image name configured by the deployment.

```sh
worker=https://sandbox.example.com
token="$HOME/config/ewe_sandbox/trust/worker-token"
id=$(ewe_sandbox create cloudflare container --connect "$worker" \
  --token-file "$token" --image sandbox)
ewe_sandbox exec --connect "$worker" --token-file "$token" "$id" -- /bin/echo hello
ewe_sandbox stop --connect "$worker" --token-file "$token" "$id"
```

The guest prints `hello`. The stop ends the container sandbox.
Keep the caller token out of command arguments and logs.
If you provisioned a disposable deployment, remove its Worker and container application after the test.

For agent turns, use the [Cloudflare model demo](../../../../examples/cf-sandbox-demo/README.md).
For separate custom workloads, use the [Cloudflare project example](../../../../examples/cf-sandbox-project/README.md).
See the [Cloudflare acceptance record](README.md#cloudflare) for deployment and local test coverage.

## Create progress and disconnects

Create streams progress until the sandbox is ready.
When the Worker receives a disconnect signal, it cancels the pending Create.
If the runtime omits the disconnect signal, the Durable Object idle alarm cleans up a pending container.
`SANDBOX_IDLE_TIMEOUT_SECONDS` sets the idle budget. The default is 600 seconds.
