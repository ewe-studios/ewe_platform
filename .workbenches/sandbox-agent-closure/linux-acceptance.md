# Required Linux sandbox acceptance

The owner approved one Linux lane for outstanding spec 77 acceptance cases.
Start with the existing Docker cases. Expand the lane after they pass without skips.

| Feature | Tests and checks | Host preparation |
| --- | --- | --- |
| 10 Docker | `e2e_docker_acceptance`, `e2e_docker_no_network`, `e2e_docker_sidecar`, `e2e_docker_sidecar_main_exit`, `e2e_docker_restore`, `e2e_docker_stop` | Linux Docker daemon, static agent slave, and local `alpine:3.22` and `nginx:alpine`. |
| 03 Guest artifacts | `artifacts::net::alpine_dir_real`, `artifacts::net::ci_rootfs_real` | Download the pinned archives through the production artifact store. Report transport failures. |
| 06 Programs and provider | `serve::cli_exec_leaves_existing_sandbox_running`, real Unix socket control calls, and actual Firecracker deployment provider | Kernel-based Virtual Machine (KVM), pinned Firecracker, static slave, and a Unix socket. |
| 11 Nested sandboxes | `e2e_nested_acceptance`, `e2e_nested_two_children`, `e2e_nested_no_kvm`, `e2e_nested_stop_parent` | KVM, Firecracker guest tools, and the nested host image. Run the no-KVM daemon-host case on a separate host. |
| 12 Guest images | Firecracker ext4 boot and imported ownership checks | KVM and ext4 tools. The libkrun image checks need a driver with block support. |
| 13 Container import | `e2e_import_python`, `e2e_import_owners`, `e2e_import_too_large` | KVM, Docker, and local `python:3.12-slim`. |
| 14 Sandboxfile builder | `e2e_build_app`, `e2e_build_owners`, `e2e_build_network`, `e2e_build_resume` | KVM, ext4 tools, and a local network test server. Check driver capabilities and the image cache. |
| 15 OCI registry | `e2e_oci_docker_hub`, `e2e_oci_alpine`, `e2e_layers_equal_docker_export` | A local registry, a three-layer fixture, and Docker for the comparison. Also run a daemon-free Open Container Initiative (OCI) import. |

Feature 16 stays rejected.

## First increment

Load both Docker test images in the existing Ubuntu job. Print their local image identifiers.
Make missing images fail when `EWE_SANDBOX_E2E_REQUIRED=1`.
Run the existing Linux test step and check every Docker scenario for skips.
Use the manual native-only mode to keep this run on the Linux job.
