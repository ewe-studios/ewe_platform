# How to register a Linux host with a bearer token

Use this path when you manage the server certificate and bearer token.
Use matching preview operators and a running Docker Engine on the Linux host.
The server certificate must match the host's Hypertext Transfer Protocol Secure (HTTPS) origin.

## Linux host terminal

Store your server certificate, key, and token in a private directory.
Keep the key and token files readable only by the service account.

```sh
ewe_sandbox serve --listen tcp:192.0.2.24:7071 --driver-order docker \
  --tls-cert "$HOME/config/ewe_sandbox/tls/server.pem" \
  --tls-key "$HOME/config/ewe_sandbox/tls/server-key.pem" \
  --token-file "$HOME/config/ewe_sandbox/tls/token"
```

Replace the example listen address. Keep the service terminal open.
Transfer the public certificate authority (CA) certificate and caller token through your protected administration channel.
Keep the private key on the Linux host.

## Mac terminal

```sh
ewe_sandbox hosts add https bearer-host --endpoint https://192.0.2.24:7071 \
  --ca-file "$HOME/config/ewe_sandbox/trust/ca.pem" \
  --token-file "$HOME/config/ewe_sandbox/trust/token"
ewe_sandbox create --host bearer-host --name bearer-demo --driver docker --image alpine:3.22
ewe_sandbox exec --host bearer-host --name bearer-demo -- /bin/echo 'bearer guest'
ewe_sandbox stop --host bearer-host --name bearer-demo --require-clean
ewe_sandbox list --host bearer-host
```

The guest prints `bearer guest`. The stopped sandbox is absent from the list.
The saved registration works in a new terminal.
Press Ctrl-C on the Linux host when the disposable listener has no live sandboxes.

## Observed result

A fresh Mac registration started and stopped a named Docker sandbox on Dark Tower.
The guest printed `dark-tower-explicit-bearer`. The final sandbox list was empty.
The [Spec 100 progress record](../../../../../specifications/completed/100-sandbox-hosts-and-deployment/progress.md) records this run.

See the [acceptance record](../README.md#named-linux-hosts) for untrusted certificate and wrong-token checks.
