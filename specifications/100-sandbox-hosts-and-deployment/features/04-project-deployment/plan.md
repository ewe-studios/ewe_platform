# Remote workload delivery plan

Feature 04 defines the public `foundation_sandbox` operation and the `ewe_sandbox deploy` command.
The general workload command and its remote acceptance test remain open.

1. Resolve the sandbox name and host. Ask the driver to check the recipe requirements before sending workload bytes.
2. Build for the selected target, or open the client’s prebuilt files. Verify their association with the Sandboxfile.
3. For a custom guest, package the disk, kernel, and manifest in one compressed archive.
4. Stream the upload through the authenticated control plane connection. Report progress to the caller.
5. Stage the archive on the host. Check its length, member lengths, and digests before activation.
6. Give a verified program bundle to the running slave. Give a verified disk and kernel to the host driver.
7. Return the sandbox name and reachable service address. Keep the existing workload available after an incomplete or damaged upload.

Review the wire format, manifest encoding, release catalog, and transfer retry rules before implementation.

## Acceptance on separate machines

Use a registered client and a Firecracker host with separate filesystems.
Keep the source files on the client. Give the test service a distinct response.

1. Deploy the project directory. Request the service from the client and check its response.
2. Deploy the client’s prebuilt disk and kernel to a second sandbox. Use the command in the [feature](feature.md).
3. Check the service response and kernel release inside the second guest.
4. Repeat with an incompatible target. Verify that the client sends no artifact bytes.
5. Interrupt an upload and damage a separate upload. Verify that the existing service still answers after each failure.

A Mac client and Dark Tower provide one test arrangement. The public command uses the same contract on every supported client.
