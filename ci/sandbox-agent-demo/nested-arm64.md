# Run the two-agent Firecracker test on an Apple Silicon Mac

The Mac starts an Arm64 Linux virtual machine (VM). That Linux VM is the
Firecracker host. It uses Kernel-based Virtual Machine (KVM) to start two
separate Firecracker guests. This guide uses a temporary host disk and a
dedicated shared directory.

## Prepare the Linux host

1. Use a Mac and macOS version that support Apple's nested virtualization.
   The launcher checks this before it starts the Linux host. [Apple Virtualization documentation](https://developer.apple.com/documentation/virtualization/vzgenericplatformconfiguration/isnestedvirtualizationsupported)
2. Download the Debian 13 Arm64 NoCloud disk and verify its published checksum.
   Extract the archive into a temporary directory. Use an independent copy of
   the raw disk and extract its matching kernel and initial RAM disk from
   the first partition. On Linux, use a read-only loop device with partition
   scanning, or extract with `debugfs` from a copy of that partition.
   [Debian images and checksums](https://cloud.debian.org/images/cloud/trixie/)
3. Put only the test bundle, tools, and test script in a dedicated `share`
   directory. Start the launcher from the repository root on macOS.

```sh
host_dir=/absolute/path/to/disposable-host
source_dir=ci/sandbox-agent-demo
xcrun swiftc "$source_dir/nested-arm64-host.swift" -o "$host_dir/nested-arm64-host"
codesign --force --sign - --entitlements "$source_dir/nested-arm64-host.plist" \
  "$host_dir/nested-arm64-host"
"$host_dir/nested-arm64-host" "$host_dir/disk.raw" "$host_dir/vmlinuz" \
  "$host_dir/initrd.img" "$host_dir/share"
```

The launcher starts a root shell on the console. It mounts the Debian root
partition from `/dev/vda1`. The Debian kernel in the verified run was
`6.12.121+deb13-arm64`. Use the console only for this disposable host.

In the Linux console, mount the host resources and check KVM.

```sh
mount -t proc proc /proc
mount -t sysfs sysfs /sys
mount -t tmpfs tmpfs /tmp
mkdir -p /mnt/eweproof
modprobe virtiofs
mount -t virtiofs eweproof /mnt/eweproof
modprobe tun
ip link set lo up
test -w /dev/net/tun
python3 - <<'PYTHON'
import fcntl
import os
import platform

assert platform.machine() == "aarch64"
with open("/dev/kvm", "rb+", buffering=0) as kvm:
    version = fcntl.ioctl(kvm, 0xAE00, 0)  # KVM_GET_API_VERSION
    assert version == 12
    vm = fcntl.ioctl(kvm, 0xAE01, 0)       # KVM_CREATE_VM
    os.close(vm)
    print("KVM API 12, VM creation succeeded")
PYTHON
```

## Run the Firecracker test from Linux

Use the Arm64 operator, matching static guest helper, verified Firecracker
binary, and Arm64 kernel export. The script expects `arm64/Image`, the
kernel receipt and checksums, and the three guest disk files in the bundle.
The guest disk must contain the two Arm64 agent programs from the
[agent example](../../backends/foundation_sandbox/examples/sandbox-agent-demo/README.md).

The verified run used the Arm64 operator and kernel exported by the
[package workflow](https://github.com/ewe-studios/ewe_platform/actions/runs/48351773132).
It built the guest disk with the example recipe. The recipe used an image tag
for the same Ubuntu Arm64 base, imported from a Docker filesystem export.
`agent_sandbox image build` writes `builds/guest.*` in its current working
directory. The fixture runs on guest loopback and requires no provider account.

Set `AGENT_SANDBOX` to the Arm64 operator. Set `EWE_FIRECRACKER` to the verified
Arm64 Firecracker binary. Set `EWE_SANDBOX_SLAVE` to the static Arm64 guest helper.
From the mounted test directory, run the unmodified test:

```sh
cd /mnt/eweproof
bash run.sh firecracker /mnt/eweproof/bundle
```

Check that both guests report Arm64 and the selected kernel release. Each
agent must stream its own reply. The second agent must reply after the first
guest stops. The script checks that both guest directories are gone and
that the original guest disk checksum matches.

## Clean up the Linux host

Run `sync` and `poweroff -f` in the Linux console. When the launcher reports
that the guest powered off, delete the temporary Linux host disk. Remove
the exported test disk and the Docker fixture tag if you created them.
