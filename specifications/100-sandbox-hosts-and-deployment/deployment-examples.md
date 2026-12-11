# How a host evaluates a Sandboxfile

These are proposed examples. The directives, base names, and web endpoints are illustrative.

## Portable Python service

```dockerfile
FROM ewe/python:3.12
ADD server.py /app/server.py
CMD ["python3", "/app/server.py"]
EXPOSE 8080
```

The base catalog declares supported architectures and artifact formats.
For an existing sandbox, check its actual runtime and installed base before choosing a program bundle.
For a new sandbox, select a supported image format and base variant.
Dark Tower and a Cloudflare container host can use this recipe when both support its requirements.

## Boot a disk with a custom kernel

```dockerfile
FROM ewe/python:3.12
KERNELFILE ./Kernelfile
ADD server.py /app/server.py
CMD ["python3", "/app/server.py"]
EXPOSE 8080
```

The kernel directive adds an explicit requirement for guest boot with a caller-supplied kernel.
A virtual machine driver validates the architecture and kernel format.
A plain container driver rejects this request before upload.
A prebuilt disk and kernel retain the originating recipe and digests.

## Deploy a Rust Worker with the Ewe toolchain

```dockerfile
FROM ewe/Cloudflare:0.2.5
ADD Cargo.toml ./Cargo.toml
ADD Cargo.lock ./Cargo.lock
ADD src ./src
```

This example assumes a self-contained Rust Worker crate. Add any required workspace files for a workspace crate.
The version selects the supported foundation_deployment_cloudflare crate version. The native path prepares the Worker modules and publishes through the Rust deployer.

## Deploy a Worker with Wrangler

```dockerfile
FROM Cloudflare/wrangler:<wrangler-version>
ADD wrangler.toml ./wrangler.toml
ADD src ./src
```

The FROM selector pins the Wrangler build tool. The project configuration selects the main module and compatibility date.
The same recipe handles a JavaScript entry point that imports a compiled WebAssembly module under src.
The build adapter must preserve named modules and their types for publication.
The adapter checks module formats, the entry point, and required bindings against the registered deployment.
The Worker can import the WebAssembly module from its entry module. Worker-only targets have no native process execution contract.
The project deployment task provisions the control plane and its Durable Objects.
Provisioning a new Worker workload must preserve the control plane and its other sandboxes.

## What exists today

The current parser returns ordered Sandboxfile steps. A completed guest build exports guest.ext4, guest.json, and guest.sha256.
The proposed planner derives target requirements from those steps, base catalog metadata, and the requested operation.
It describes the workload before the build. The resulting artifact record identifies the actual bytes after the build.
A prebuilt artifact supplies that record alongside its originating recipe. The user writes one Sandboxfile.

## Library boundary

```text
async deploy(host_name, sandbox_name, project):
    host = await registry.resolve(host_name)
    client = await transports.connect(host, credentials)
    requirements = compiler.describe(project.sandboxfile, project.requested_operation)
    plan = await client.plan(sandbox_name, requirements)
    artifact = await builder.build_or_verify(project, plan.target)
    return await client.apply(plan, artifact.manifest, artifact.stream())

async control_plane.plan(caller, sandbox_name, requirements):
    authorize(caller, sandbox_name, requirements.operation)
    existing = await sandboxes.lookup(sandbox_name)
    candidates = drivers.for_request(existing, requirements.requested_driver)
    for driver in candidates:
        result = await driver.evaluate(requirements, existing, policy)
        if result.supported:
            return plan_for(caller, sandbox_name, requirements, result)
    return unsupported(reasons_from_each_driver)
```

Evaluation checks the enabled driver, host configuration, runtime availability, target formats, architecture, and existing sandbox identity.
A required existing sandbox pins the driver. A new sandbox may use the host's configured driver preference.
For cloud hosts, check the registered deployment's bindings and supported operations.
Distinguish denied access, unavailable capacity, and an unsupported requirement.
At apply time, recheck authorization and availability. Verify incoming bytes against the manifest before activation.
The reported service endpoint must be usable from the requesting client.

## External acceptance

Deploy a Python service from a separate client. Request its identity at the returned endpoint.
Keep the disk and kernel on the client for the second deployment. Follow the [remote delivery plan](features/04-project-deployment/plan.md).
Use a distinct identity for a second deployment from a prebuilt disk and explicit kernel.
Check each response and the second guest's actual kernel version. A web response alone cannot identify the booted kernel.
