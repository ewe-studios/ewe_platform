path = Path(".github/workflows/release.yaml")
change(path, """          agent_sandbox install --driver firecracker --build-tools
          cp examples/sandbox-agent-demo/{Kernelfile,demo.config} "$proof/"
""", """          agent_sandbox install --driver firecracker --build-tools

          sudo chmod 000 /dev/net/tun
          trap 'sudo chmod a+rw /dev/net/tun' EXIT
          if agent_sandbox doctor --driver=firecracker > "$proof/denied.log" 2>&1; then
            echo "Expected doctor to report denied tunnel access." >&2
            exit 1
          fi
          cat "$proof/denied.log"
          grep -F '  tun: failed ' "$proof/denied.log"
          grep -F '  namespace: ok ' "$proof/denied.log"
          grep -F '  tap: failed ' "$proof/denied.log"
          sudo chmod a+rw /dev/net/tun
          trap - EXIT
          agent_sandbox doctor --driver=firecracker | tee "$proof/firecracker.log"
          for check in kvm tun unshare namespace tap; do
            grep -F "  $check: ok " "$proof/firecracker.log"
          done
          agent_sandbox doctor --driver=all | tee "$proof/all.log"
          grep -Fx 'firecracker: ok' "$proof/all.log"
          grep -E '^libkrun: (ok|not usable)$' "$proof/all.log"
          test -z "$(find "$proof/state" -maxdepth 1 -name 'doctor-*' -print -quit)"

          find "$proof/state" -mindepth 1 -maxdepth 1 -type d | sort > "$proof/state-before"
          reply=$(agent_sandbox run --driver firecracker -- /bin/echo 'Hello from a Firecracker guest.' </dev/null)
          printf '%s\\n' "$reply"
          test "$reply" = 'Hello from a Firecracker guest.'
          find "$proof/state" -mindepth 1 -maxdepth 1 -type d | sort > "$proof/state-after"
          diff -u "$proof/state-before" "$proof/state-after"

          cp examples/sandbox-agent-demo/{Kernelfile,demo.config} "$proof/"
""")
path = Path("ci/package_sandbox.sh")
change(path, '"$binary" image --help\n', """doctor_help=$("$binary" doctor --help)
grep -F -- '--driver <DRIVER>' <<< "$doctor_help"
grep -F -- '--driver-order' <<< "$doctor_help"
grep -F 'firecracker, libkrun, all' <<< "$doctor_help"
"$binary" image --help
""")
change(path, """elif [[ "$target" == *-windows-msvc ]]; then
    if "$binary" image list""", """    if "$binary" doctor --driver=firecracker > "$stage/doctor-firecracker.log" 2>&1; then
        echo "Expected the macOS package to report Firecracker unavailable." >&2
        exit 1
    fi
    grep -F 'Firecracker requires a Linux build' "$stage/doctor-firecracker.log"
    if ! "$binary" doctor --driver=libkrun > "$stage/doctor-libkrun.log" 2>&1; then
        grep -F 'sysctl kern.hv_support is not 1' "$stage/doctor-libkrun.log"
    fi
    cat "$stage/doctor-libkrun.log"
    grep -F '  libkrun: ok' "$stage/doctor-libkrun.log"
elif [[ "$target" == *-windows-msvc ]]; then
    if "$binary" doctor --driver=all > "$stage/doctor-all.log" 2>&1; then
        echo "Expected the Windows package to report both native drivers unavailable." >&2
        exit 1
    fi
    grep -Fx 'firecracker: not usable' "$stage/doctor-all.log"
    grep -Fx 'libkrun: not usable' "$stage/doctor-all.log"
    if "$binary" image list""")
