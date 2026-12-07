# Verification findings

Check individual test steps when a workflow permits a credential skip.
The December 6 live key management workflow succeeds while the live test step skips.
[Workflow evidence](https://github.com/ewe-studios/ewe_platform/actions/runs/47647385909)

The Firecracker example uses the pinned guest artifacts from the sandbox test suite.
The example compares each file chunk with the expected bytes during the transfer.
The Mac cross-check with the default features needs a Linux C compiler for the transport dependency.
The hosted Linux job builds those features and runs the guest.

The current example formats an ext4 image from a directory that starts empty.
The image command uses the local image store and does not launch a guest during formatting.
The image verifier reads the Python program, certificate path, and service source from the ext4 image.

The command-line program shared shutdown logic between run and exec.
A successful exec stopped the sandbox before a second command could use it.
The run command now owns sandbox shutdown. The exec command owns only its process.
[Issue 1571](https://github.com/ewe-studios/ewe_platform/issues/1571)

The first two-guest run boots both guests and verifies DNS and public HTTPS.
It reaches the host port check, where the relay drops the first write during the guest TCP handshake.
The foreground CLI streams then expire while the services wait for requests.
The next proof checks each service inside its guest before testing host port forwarding.
[Issue 1578](https://github.com/ewe-studios/ewe_platform/issues/1578)

The clean run builds both artifacts again and passes the same runtime checks from the new download.
The two native kernel builds have the same 256-bit Secure Hash Algorithm (SHA-256) digest.
[Clean runtime proof](https://github.com/ewe-studios/ewe_platform/actions/runs/47819812113/job/146644561054)
