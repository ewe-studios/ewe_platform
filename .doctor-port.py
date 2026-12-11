from pathlib import Path
import subprocess

crate = Path("backends/foundation_sandbox")

def source(path, ref="379e84a43"):
    return subprocess.check_output(["git", "show", f"{ref}:{path}"], text=True)

def change(path, old, new):
    text = path.read_text()
    assert text.count(old) == 1, (path, old)
    path.write_text(text.replace(old, new))

path = Path("specifications/77-foundation-platform-sandbox/features/19-unified-sandbox-command/feature.md")
change(path, "The driver selector proposal awaits owner approval.", "The public `native::doctor::diagnose` operation checks selected drivers.")
change(path, "Status: plan ready for owner approval.", "The owner approves these checks on December 9.")
change(path, """These commands use the stable v0.0.8 release.
The run command boots the default guest and prints the exact reply.
""", """These commands use the stable v0.0.8 release.
The next release uses `agent_sandbox doctor --driver=firecracker` before the same run command.
The run command boots the default guest and prints the exact reply.
""")

for target in ("src/native/doctor.rs", "src/native/doctor/firecracker.rs"):
    path = crate / target
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(source(path))

path = crate / "src/native/mod.rs"
change(path, "pub mod docker;\n", """pub mod docker;

/// Inspect the requirements for native virtualization drivers.
#[cfg(feature = "control")]
pub mod doctor;
""")

path = crate / "src/cli/sandbox.rs"
change(path, "use clap::{Args, Parser, Subcommand};", "use clap::{Args, Parser, Subcommand, ValueEnum};")
change(path, "pub struct DoctorArgs {\n", """pub struct DoctorArgs {
    /// Check one driver or both virtualization drivers.
    #[arg(long, value_enum, conflicts_with = "driver_order")]
    pub driver: Option<DoctorDriverArg>,
""")
args_end = path.read_text().index("\n}", path.read_text().index("pub struct DoctorArgs {")) + len("\n}")
text = path.read_text()
path.write_text(text[:args_end] + """

/// The virtualization drivers that doctor can check.
#[derive(Clone, Copy, Debug, ValueEnum)]
pub enum DoctorDriverArg {
    /// Check Firecracker.
    Firecracker,
    /// Check libkrun.
    Libkrun,
    /// Check both drivers.
    All,
}""" + text[args_end:])
change(path, "doctor_command(ctx, args).await", "doctor_command(ctx, args, limits).await")
change(path, "async fn doctor_command(ctx: Ctx, args: DoctorArgs) -> i32 {", """async fn doctor_command(ctx: Ctx, args: DoctorArgs, limits: SandboxLimits) -> i32 {
    use crate::native::doctor::{diagnose, DoctorSelection};

    if let Some(driver) = args.driver {
        let selection = match driver {
            DoctorDriverArg::Firecracker => DoctorSelection::Firecracker,
            DoctorDriverArg::Libkrun => DoctorSelection::Libkrun,
            DoctorDriverArg::All => DoctorSelection::All,
        };
        return print_doctor_reports(&diagnose(ctx, selection, limits).await);
    }
""".rstrip())
change(path, """    let mut usable = false;
    for report in &reports {
        usable |= report.usable;
""", """    print_doctor_reports(&reports)
}

fn print_doctor_reports(reports: &[crate::shared::driver::HostReport]) -> i32 {
    let mut usable = false;
    for report in reports {
        usable |= report.usable;
""")
path = crate / "src/native/firecracker_network.rs"
change(path, """        return helper_result(probe_helper(&GuestNetworkConfig::default()).map(|()| {""", """        let config = GuestNetworkConfig::default();
        return helper_result(probe_network(&config, |step| println!("{step}")).map(|()| {""")
change(path, """pub fn probe_helper(config: &GuestNetworkConfig) -> std::io::Result<()> {
    let mtu""", """pub fn probe_helper(config: &GuestNetworkConfig) -> std::io::Result<()> {
    probe_network(config, |_| {})
}

#[cfg(feature = "cli")]
fn probe_network(config: &GuestNetworkConfig, report: impl FnMut(&str)) -> std::io::Result<()> {
    let mtu""")
change(path, "open_network(&config.tap, mtu)?", "open_network(&config.tap, mtu, report)?")
change(path, "open_network(&parsed.tap, parsed.mtu)?", "open_network(&parsed.tap, parsed.mtu, |_| {})?")
change(path, """#[cfg(feature = "cli")]
fn open_network(tap: &str, mtu: u32) -> std::io::Result<(std::os::fd::OwnedFd, i32)> {
    make_namespace().map_err(|error| step_context("make the private namespaces", &error))?;
    create_tap(tap, mtu).map_err(|error| step_context("make the TAP device", &error))?;""", """#[cfg(any(feature = "cli", feature = "control"))]
pub(crate) const PROBE_NAMESPACE_OK: &str = "private namespaces verified";
#[cfg(any(feature = "cli", feature = "control"))]
pub(crate) const PROBE_TAP_OK: &str = "TAP device verified";

#[cfg(feature = "cli")]
fn open_network(
    tap: &str,
    mtu: u32,
    mut report: impl FnMut(&str),
) -> std::io::Result<(std::os::fd::OwnedFd, i32)> {
    make_namespace().map_err(|error| step_context("make the private namespaces", &error))?;
    report(PROBE_NAMESPACE_OK);
    create_tap(tap, mtu).map_err(|error| step_context("make the TAP device", &error))?;
    report(PROBE_TAP_OK);""")

path = crate / "tests/cli/entry.rs"
tests = source(path)
tests = tests[tests.index("#[test]\nfn doctor_accepts"):tests.index("#[test]\nfn command_preserves_remote_usage_errors")]
change(path, "#[test]\nfn command_preserves_remote_usage_errors", tests + "#[test]\nfn command_preserves_remote_usage_errors")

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

