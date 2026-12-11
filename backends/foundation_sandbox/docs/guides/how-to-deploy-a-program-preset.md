# Deploy a Python service as a catalog preset

This guide uses a preview operator and a version 5 catalog.
The public 0.0.9 catalog contains guest images and kernels.
The preview adds a program recipe to an existing release catalog.

## Define the preset

The release builder puts the following row in the preset manifest for
64-bit Intel or AMD Linux hosts with Docker.
The image digest identifies the exact Python container image.
The host checks the program recipe against its own installed catalog.

```json
{
  "base": "ewe/http-identity:1.0.0",
  "arch": "x86_64",
  "artifacts": {
    "docker": {
      "image": {
        "location": "docker.io/library/python@sha256:5b5fe805d367f8f5a359ded6ab2652b7f9a206453ee6ee789c0045ba6ec15016",
        "sha256": "5b5fe805d367f8f5a359ded6ab2652b7f9a206453ee6ee789c0045ba6ec15016"
      }
    }
  },
  "program": {
    "file": "server.py",
    "command": ["/usr/local/bin/python3", "server.py", "service-preset", "8090"],
    "port": 8090
  }
}
```

Both the client and host install the complete catalog with its checksum and release archives.

```sh
ewe_sandbox install --driver docker --release-catalog ./dist/sandbox-release-catalog.json
```

## Deploy the service

Use the example's [server.py](../../../../examples/firecracker-sandbox-demo/server.py) in the project directory.
The program serves its configured name at `/identity`.
Start a local Docker control plane in one terminal.

```sh
ewe_sandbox serve --driver docker
```

Run these commands in the project directory from another terminal.

```sh
ewe_sandbox deploy --host local --name service-preset --preset http_identity
ewe_sandbox deploy fetch --host local --name service-preset /identity
```

The response is `service-preset`.

## Select the same preset from a Sandboxfile

Save this line in the project's `Sandboxfile`.

```dockerfile
FROM ewe/http-identity:1.0.0
```

Deploy the project again, check its response, and remove the sandbox.

```sh
ewe_sandbox deploy --host local --name service-preset .
ewe_sandbox deploy fetch --host local --name service-preset /identity
ewe_sandbox stop --host local --name service-preset --require-clean
```
