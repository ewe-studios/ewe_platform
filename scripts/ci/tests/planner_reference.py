"""Reference calculations used by the CI regression tests.

Production jobs call foundation-ci. Compare its workflow matrices with this
reference when changing affected package selection or shard calculations.
"""
from __future__ import annotations

import argparse
import functools
import json
import os
import signal
import re
import shlex
import subprocess
import sys
import threading
import time
import tomllib
from collections.abc import Callable
from dataclasses import dataclass, field
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
CONFIG_PATH = ROOT / "ci" / "packages.toml"
IN_GITHUB = bool(os.environ.get("GITHUB_ACTIONS"))


# Crates whose build compiles the `tools/llama.cpp` submodule.
LLAMA_CRATES = {"infrastructure_llama_bindings", "infrastructure_llama_cpp"}

# A change under any of these can affect every package, so on a pull request it
# selects the whole workspace. Entries ending in "/" are directory prefixes.
# Three files are not here because `affected` reads their content: Cargo.lock
# (only the users of a changed crate), the root Cargo.toml (only its workspace,
# patch and profile sections) and ci/packages.toml (`[defaults]` is global, a
# `[packages.X]` section marks X). Workflow files other than the two named below
# mark nothing: GitHub reruns the jobs of a changed workflow by itself.
GLOBAL_PATHS = (
    "rust-toolchain.toml",
    "build.rs",
    ".cargo/",
    "ci/",
    "scripts/ci/",
    ".github/workflows/check.yaml",
    # Inputs of the CI image every package job runs in (ci/ewe-platform-image):
    # tool pins, submodules (a gitlink bump under tools/ changes the image),
    # and the workflow that builds it.
    "mise.toml",
    "mise.lock",
    ".gitmodules",
    "tools/",
    ".github/workflows/platform-images.yaml",
)

STEPS = ("fmt", "build", "clippy", "test", "wasm")

# The manifest contract fixtures (spec 78) live in the spec directory, and each
# reader keeps a copy in its own crate. A change to a copy must run the
# `manifest-contract` package, even though the file is not Rust source.
MANIFEST_CONSUMER_PREFIXES = (
    "backends/foundation_installer/tests/fixtures/manifest/",
    "backends/foundation_registrar/tests/fixtures/manifest/",
)
MODES = ("enforce", "report", "off")
PLATFORMS = ("linux", "macos", "windows")


def host_platform() -> str:
    """The platform this script runs on: "macos", "windows" or "linux".

    One `sys.platform` check is enough. The macOS and Windows jobs run this
    script on the runner itself, with no container, so no flag is needed.
    """
    if sys.platform == "darwin":
        return "macos"
    if sys.platform == "win32":
        return "windows"
    return "linux"



# ---------------------------------------------------------------------------
# Workspace model


@dataclass
class Package:
    name: str
    dir: str  # relative to the workspace root
    needs_llama: bool
    dependents: set[str] = field(default_factory=set)
    # Names of the external (non-workspace) crates in the dependency closure.
    external: set[str] = field(default_factory=set)
    # Names of the direct dependencies, for `[workspace.dependencies]` changes.
    direct_deps: set[str] = field(default_factory=set)
    # True for a group whose recipe is a wasm32 workspace (`examples`,
    # `sandbox_worker`). The platform matrix includes it for its build and
    # clippy steps even though its test step is off (issue #1461).
    wasm_group: bool = False
    # A gate (`[gates.<name>]`) has no crate: it runs its recipe in its own
    # workflow job. `gate_packages` and `gate_paths` say what selects it.
    gate_recipe: str | None = None
    gate_packages: tuple[str, ...] = ()
    gate_paths: tuple[str, ...] = ()
    example_dirs: tuple[str, ...] = ()
    features: dict[str, list[str]] = field(default_factory=dict)


@dataclass
class Settings:
    """CI settings for one package: `[defaults]` merged with `[packages.<name>]`."""

    skip: str | None
    fmt: str
    build: str
    clippy: str
    test: str
    runs: list[str]  # one `cargo test` per entry; each entry is its feature flags
    build_runs: list[str]
    clippy_runs: list[str]  # one `cargo clippy` per entry; empty means `[runs[0]]`
    # True: every clippy run of the package gets `--no-deps -- -D warnings`, so a clippy
    # warning fails CI. Set it only for packages already at zero warnings.
    clippy_deny_warnings: bool
    wasm: str  # wasm32-unknown-unknown compile check mode
    wasm_runs: list[str]  # one `cargo check --target wasm32` per entry; feature flags
    # True: every wasm run of the package gets `RUSTFLAGS=-D warnings`, so a
    # warning fails the wasm gate. `cargo check` takes no trailing rustc args,
    # so the flag travels in the environment of that command only.
    wasm_deny_warnings: bool
    test_args: list[str]
    # Cargo test targets that need a desktop session. They add one unit to the
    # shard weight, and they fill the `desktop-packages` output.
    desktop_tests: list[dict]
    # Cargo test targets that run headless desktop suites. They fill the
    # `desktop-headless-packages` output.
    desktop_headless_tests: list[dict]
    timeout_minutes: int
    # Most failure lines kept per command for the end-of-run summary. The
    # `failure-lines` setting; the default is 200.
    failure_lines: int
    reason: str | None
    # Extra environment for this package's cargo commands (the `env` table).
    env: dict[str, str] = field(default_factory=dict)
    # Extra Docker options for this package's `container:` job. Only the io_uring
    # packages set it: Docker's default seccomp profile blocks `io_uring_setup`.
    container_options: str = ""
    # A wasm32 build that must fail with a named compile error, as a table with
    # `run` (feature flags) and `contains` (the message). Checks the documented
    # minimum feature set instead of dropping the configuration.
    wasm_expect_error: dict | None = None
    # Feature sets for the macOS test job, in the same syntax as `runs`. The
    # default is `runs` minus the sets that name a `linux-only-features` entry.
    # The `macos-runs` key replaces it. None means the package is not tested on
    # macOS: it opted out, or every run is Linux-only.
    macos_runs: list[str] | None = None
    # Environment for the macOS test commands. The `macos-env` key replaces it.
    # Without the key it is `env` minus the Linux-only `EWE_REQUIRE_*` variables.
    macos_env: dict[str, str] = field(default_factory=dict)
    # The same keys for the Windows test job (`windows-runs`, `windows-env`).
    windows_runs: list[str] | None = None
    windows_env: dict[str, str] = field(default_factory=dict)
    # `macos-tests = "none"` / `windows-tests = "none"`: the package cannot be
    # tested on that platform. The value is the reason text; an empty string is
    # an opt-out without a reason, which `platform_guard` rejects.
    macos_opt_out: str | None = None
    windows_opt_out: str | None = None
    # The `macos-runs` / `windows-runs` keys as written, for the guard. None
    # means the default applies.
    macos_runs_override: list[str] | None = None
    windows_runs_override: list[str] | None = None

    def platform_runs(self, platform: str) -> list[str] | None:
        """The feature sets of the test job for `platform`, or None."""
        return {"macos": self.macos_runs, "windows": self.windows_runs}.get(platform)

    def platform_env(self, platform: str) -> dict[str, str]:
        """The environment for `platform`; the Linux `env` otherwise."""
        if platform == "macos":
            return self.macos_env
        if platform == "windows":
            return self.windows_env
        return self.env


@dataclass
class PlannedCommand:
    """One planned command: the argv and extra environment for just this run.

    Most planned commands are plain argv lists. A command that needs a variable
    for itself (the wasm deny gate sets `RUSTFLAGS`) carries it here, so the
    package-wide `env` stays unchanged.
    """

    argv: list[str]
    env: dict[str, str] = field(default_factory=dict)


@functools.cache
def cargo_metadata() -> dict:
    try:
        out = subprocess.run(
            ["cargo", "metadata", "--format-version", "1"],
            cwd=ROOT,
            check=True,
            capture_output=True,
            text=True,
        ).stdout
    except subprocess.CalledProcessError as err:
        # Without this the traceback names only the exit code. The reason
        # (missing submodule, unparsable manifest, offline registry) is in
        # stderr, and CI captured it away.
        raise SystemExit(
            f"cargo metadata failed with exit {err.returncode}:\n{err.stderr}"
        ) from err
    return json.loads(out)


def gates() -> dict[str, dict]:
    """The `[gates]` table of ci/packages.toml: named checks outside the matrix."""
    return tomllib.loads(CONFIG_PATH.read_text()).get("gates", {})


def load_workspace() -> dict[str, Package]:
    meta = cargo_metadata()
    members = set(meta["workspace_members"])
    by_id = {p["id"]: p for p in meta["packages"]}
    nodes = {n["id"]: n for n in meta["resolve"]["nodes"]}

    def closure(pid: str) -> set[str]:
        seen: set[str] = set()
        stack = [pid]
        while stack:
            for dep in nodes[stack.pop()]["deps"]:
                if dep["pkg"] not in seen:
                    seen.add(dep["pkg"])
                    stack.append(dep["pkg"])
        return seen

    closures = {pid: closure(pid) for pid in members}
    packages: dict[str, Package] = {}
    for pid in members:
        meta_pkg = by_id[pid]
        dep_names = {by_id[d]["name"] for d in closures[pid]}
        packages[meta_pkg["name"]] = Package(
            name=meta_pkg["name"],
            features=meta_pkg["features"],
            dir=Path(meta_pkg["manifest_path"]).parent.relative_to(ROOT).as_posix(),
            needs_llama=bool((dep_names | {meta_pkg["name"]}) & LLAMA_CRATES),
            external={by_id[d]["name"] for d in closures[pid] if d not in members},
            direct_deps={d.get("rename") or d["name"] for d in meta_pkg["dependencies"]}
            | {d["name"] for d in meta_pkg["dependencies"]},
        )

    # Reverse edges between workspace members: who is affected by a change.
    for pid in members:
        name = by_id[pid]["name"]
        for dep in closures[pid]:
            dep_name = by_id[dep]["name"]
            if dep_name in packages and dep_name != name:
                packages[dep_name].dependents.add(name)

    # The wasm runtime test suites live in wasm32-only test targets and in a
    # self-contained crate outside the root workspace, so cargo metadata's
    # library-only view never exercises them. Add one synthetic package whose
    # build step compiles those tests and whose test step runs the embedded-Deno
    # harnesses (feature 22 E4). See `wasm_tests_commands`.
    packages["wasm-tests"] = Package(
        name="wasm-tests",
        dir="backends/foundation_core/integration/wasm_tests",
        needs_llama=False,
    )

    # The manifest contract (spec 78) is JSON and Python, not a crate. Add one
    # synthetic package that owns the spec directory and runs the schema,
    # fixture and consumer-copy checks. See `manifest_contract_commands`.
    packages["manifest-contract"] = Package(
        name="manifest-contract",
        dir="specifications/completed/78-manifest-contract",
        needs_llama=False,
    )

    # Groups with a standalone Cargo workspace have no root metadata entry.
    groups = tomllib.loads(CONFIG_PATH.read_text()).get("groups", {})
    for name, group in groups.items():
        if name not in packages:
            packages[name] = Package(
                name=name,
                dir=group.get("directory", ""),
                example_dirs=tuple(
                    Path(path).parent.as_posix() for path in group.get("manifests", [])
                ),
                needs_llama=any(
                    packages[member].needs_llama for member in group.get("build-members", [])
                ),
                wasm_group=group.get("recipe") in {"example-applications", "sandbox-worker"},
            )

    # A gate is a named check outside the matrix (see `[gates]` in
    # ci/packages.toml). It owns no directory; the packages and paths in its
    # section select it.
    for name, gate in sorted(gates().items()):
        if name in packages:
            raise SystemExit(f"gate {name} conflicts with a package or build group")
        for dependency in gate.get("packages", []):
            if dependency not in packages:
                raise SystemExit(f"gate {name} refers to unknown package {dependency}")
        packages[name] = Package(
            name=name,
            dir="",
            needs_llama=False,
            gate_recipe=gate["recipe"],
            gate_packages=tuple(gate.get("packages", [])),
            gate_paths=tuple(gate.get("paths", [])),
        )
    return packages


def load_settings(packages: dict[str, Package]) -> dict[str, Settings]:
    config = tomllib.loads(CONFIG_PATH.read_text())
    defaults = config.get("defaults", {})
    overrides = config.get("packages", {})

    unknown = sorted(set(overrides) - set(packages))
    if unknown:
        raise SystemExit(f"ci/packages.toml names packages not in the workspace: {unknown}")

    return {
        name: settings_for(name, defaults, overrides.get(name, {}), packages[name].features)
        for name in packages
    }


def run_features(run: str) -> list[str]:
    """The feature names one `runs` entry turns on.

    An entry is "" (defaults), "a b" or "a,b" (feature names), or raw cargo flags
    that start with "-" (`--features a,b` / `-F a`). Other flags name no feature.
    """
    run = run.strip()
    if not run.startswith("-"):
        return [f for f in run.replace(",", " ").split() if f]
    tokens, found, i = run.split(), [], 0
    while i < len(tokens):
        tok = tokens[i]
        if tok in ("--features", "-F") and i + 1 < len(tokens):
            found += tokens[i + 1].split(",")
            i += 1
        elif tok.startswith("--features="):
            found += tok.split("=", 1)[1].split(",")
        i += 1
    return [f for f in found if f]


def run_is_linux_only(run: str, linux_only: list[str]) -> bool:
    """True when the entry turns on any feature in `linux-only-features`."""
    return any(f in linux_only for f in run_features(run))


def max_parallel() -> dict[str, int]:
    """The most jobs of one matrix that run at once, per OS (`[defaults]` keys).

    Limits are configuration (CLAUDE.md rule 8). The defaults match
    ci/packages.toml: free GitHub plans run about 20 jobs at once, with at most
    5 macOS jobs, so the macOS and Windows defaults stay small.
    """
    defaults = tomllib.loads(CONFIG_PATH.read_text()).get("defaults", {})
    result = {}
    for plat, fallback in (("linux", 8), ("macos", 2), ("windows", 2)):
        value = defaults.get(f"max-parallel-{plat}", fallback)
        if not isinstance(value, int) or isinstance(value, bool) or value < 1:
            raise SystemExit(f"[defaults]: `max-parallel-{plat}` must be a positive integer")
        result[plat] = value
    return result


def native_runs(graph: dict, separate: list[str], unavailable: list[str]) -> list[str]:
    """Compute the local feature closure independently from the Rust runner."""
    def closure(feature: str) -> set[str]:
        seen = set()
        pending = [feature]
        while pending:
            name = pending.pop()
            if name in graph and name not in seen:
                seen.add(name)
                pending.extend(edge.split("/")[0] for edge in graph[name])
        return seen

    if not separate and set(graph).isdisjoint(unavailable):
        return ["--all-features"]
    combined = sorted(name for name in graph if closure(name).isdisjoint(unavailable + separate))
    groups = [",".join(combined)] if combined else []
    groups.extend(name for name in separate if closure(name).isdisjoint(unavailable))
    return [f"--no-default-features --features {group}" for group in groups] or ["--no-default-features"]


def settings_for(name: str, defaults: dict, package: dict, graph: dict | None = None) -> Settings:
    """Merge `[defaults]` with one `[packages.<name>]` table and validate it."""
    merged = {**defaults, **package}
    # `env` merges key by key, so a package adds to [defaults.env] rather
    # than replacing it.
    for table, where in ((defaults, "[defaults]"), (package, f"[packages.{name}]")):
        if not isinstance(table.get("env", {}), dict):
            raise SystemExit(f"{where}: `env` must be a table of strings")
    env = {**defaults.get("env", {}), **package.get("env", {})}
    for key, value in env.items():
        if not isinstance(value, str):
            raise SystemExit(f"{name}: env.{key} must be a string, got {value!r}")
    container_options = merged.get("container-options", "")
    if not isinstance(container_options, str):
        raise SystemExit(f"{name}: `container-options` must be a string")
    wasm_expect_error = merged.get("wasm-expect-error")
    if wasm_expect_error is not None:
        if not isinstance(wasm_expect_error, dict):
            raise SystemExit(f"{name}: `wasm-expect-error` must be a table")
        for key in ("run", "contains"):
            if not isinstance(wasm_expect_error.get(key), str):
                raise SystemExit(f"{name}: wasm-expect-error.{key} must be a string")
    linux_only = defaults.get("linux-only-features", [])
    if not isinstance(linux_only, list) or not all(isinstance(f, str) for f in linux_only):
        raise SystemExit("[defaults]: `linux-only-features` must be a list of strings")
    explicit = bool(merged.get("runs") or merged.get("clippy-runs"))
    separate = merged.get("separate-features", [])
    graph = graph or {}
    if explicit:
        runs = list(merged.get("runs", [""])) or [""]
    else:
        runs = native_runs(graph, separate, [])
    platform_keys: dict[str, tuple] = {}
    for plat in ("macos", "windows"):
        runs_key = package.get(f"{plat}-runs")
        if runs_key is not None:
            if (
                not isinstance(runs_key, list)
                or not runs_key
                or not all(isinstance(r, str) for r in runs_key)
            ):
                raise SystemExit(f"{name}: `{plat}-runs` must be a non-empty list of strings")
        env_key = package.get(f"{plat}-env")
        if env_key is not None and (
            not isinstance(env_key, dict) or not all(isinstance(v, str) for v in env_key.values())
        ):
            raise SystemExit(f"{name}: `{plat}-env` must be a table of strings")
        opt_out = None
        if f"{plat}-tests" in package:
            if package[f"{plat}-tests"] != "none":
                raise SystemExit(f'{name}: `{plat}-tests` must be "none"')
            if runs_key is not None:
                raise SystemExit(f"{name}: `{plat}-tests` and `{plat}-runs` exclude each other")
            # A missing reason is not an error here: `platform_guard` reports it.
            opt_out = str(package.get(f"{plat}-reason") or package.get("reason") or "")
        # The default runs: the Linux list minus the Linux-only feature sets.
        if opt_out is not None:
            effective = None
        elif runs_key is not None:
            effective = list(runs_key)
        elif explicit:
            effective = [r for r in runs if not run_is_linux_only(r, linux_only)] or None
        else:
            effective = native_runs(graph, separate, linux_only)
        effective_env = (
            dict(env_key)
            if env_key is not None
            else {k: v for k, v in env.items() if not k.startswith("EWE_REQUIRE_")}
        )
        platform_keys[plat] = (effective, effective_env, opt_out, runs_key)
    macos_runs, macos_env, macos_opt_out, macos_override = platform_keys["macos"]
    windows_runs, windows_env, windows_opt_out, windows_override = platform_keys["windows"]
    s = Settings(
        skip=merged.get("skip"),
        fmt=merged.get("fmt", "report"),
        build=merged.get("build", "enforce"),
        clippy=merged.get("clippy", "enforce"),
        test=merged.get("test", "enforce"),
        runs=runs,
        clippy_runs=list(merged.get("clippy-runs", [])) if explicit else runs,
        build_runs=runs[:1] if explicit else runs,
        clippy_deny_warnings=bool(merged.get("clippy-deny-warnings", False)),
        wasm=merged.get("wasm", "off"),
        wasm_runs=list(merged.get("wasm-runs", [""])) or [""],
        wasm_deny_warnings=bool(merged.get("wasm-deny-warnings", False)),
        test_args=list(merged.get("test-args", [])),
        desktop_tests=list(merged.get("desktop-tests", [])),
        desktop_headless_tests=list(merged.get("desktop-headless-tests", [])),
        timeout_minutes=int(merged.get("timeout-minutes", 60)),
        # Default 200 lines: enough for many failed tests, small for a log tail.
        failure_lines=int(merged.get("failure-lines", 200)),
        reason=merged.get("reason"),
        env=env,
        container_options=container_options,
        wasm_expect_error=wasm_expect_error,
        macos_runs=list(macos_runs) if macos_runs is not None else None,
        macos_env=dict(macos_env),
        windows_runs=list(windows_runs) if windows_runs is not None else None,
        windows_env=dict(windows_env),
        macos_opt_out=macos_opt_out,
        windows_opt_out=windows_opt_out,
        macos_runs_override=list(macos_override) if macos_override is not None else None,
        windows_runs_override=list(windows_override) if windows_override is not None else None,
    )
    for step in STEPS:
        if getattr(s, step) not in MODES:
            raise SystemExit(f"{name}: `{step}` must be one of {MODES}, got {getattr(s, step)!r}")
    return s


# ---------------------------------------------------------------------------
# Selection


def git(*args: str, check: bool = True) -> subprocess.CompletedProcess:
    return subprocess.run(["git", *args], cwd=ROOT, check=check, capture_output=True, text=True)


def merge_base(base: str, head: str) -> str | None:
    """The common ancestor of `base` and `head`, or None (shallow clone)."""
    proc = git("merge-base", base, head, check=False)
    return proc.stdout.strip() or None if proc.returncode == 0 else None


def is_global(path: str) -> bool:
    return any(path.startswith(g) if g.endswith("/") else path == g for g in GLOBAL_PATHS)


def owning_package(path: str, packages: dict[str, Package]) -> str | None:
    """The package whose directory contains `path` (the deepest one wins).

    The root package (directory ".") owns only `src/`, `tests/` and `benches/`.
    A gate (empty directory) owns no path: its paths only select it.
    """
    best: str | None = None
    depth = 0
    for pkg in packages.values():
        for directory in (pkg.dir, *pkg.example_dirs):
            if directory == ".":
                if best is None and path.split("/", 1)[0] in ("src", "tests", "benches"):
                    best = pkg.name
            elif len(directory) > depth and path.startswith(directory + "/"):
                best, depth = pkg.name, len(directory)
    return best


@dataclass
class Changes:
    """The files a change touches and a way to read each one before and after.

    `old` and `new` return a file's text, or None when the file does not exist
    on that side. Tests inject dictionaries; `git_changes` reads git.
    """

    files: list[str]
    old: Callable[[str], str | None] = lambda path: None
    new: Callable[[str], str | None] = lambda path: None


def git_changes(base: str, head: str = "HEAD", include_local: bool = False) -> Changes:
    """The change from `base` to `head`, plus the working tree when `include_local`.

    The pull request diff is `base...head` (from the merge base). In a shallow
    clone with no merge base it falls back to `base..head`, which is the same
    when `head` is a merge commit on top of `base`.
    """
    mb = merge_base(base, head)
    if mb:
        diff = git("diff", "--name-only", f"{base}...{head}").stdout
    else:
        mb = base
        diff = git("diff", "--name-only", base, head).stdout
    files = {line for line in diff.splitlines() if line}
    if include_local:
        files |= set(git("diff", "--name-only", "HEAD").stdout.splitlines())
        files |= set(git("ls-files", "--others", "--exclude-standard").stdout.splitlines())

    def old(path: str) -> str | None:
        proc = git("show", f"{mb}:{path}", check=False)
        return proc.stdout if proc.returncode == 0 else None

    def new(path: str) -> str | None:
        if include_local:
            target = ROOT / path
            return target.read_text(encoding="utf-8", errors="replace") if target.is_file() else None
        proc = git("show", f"{head}:{path}", check=False)
        return proc.stdout if proc.returncode == 0 else None

    return Changes(sorted(f for f in files if f), old, new)


def lock_changed_crates(old: str | None, new: str | None) -> set[str] | None:
    """Names of the crates whose version or source differ between two lock files.

    None means a lock file is missing or unreadable, so the caller must assume
    every package changed.
    """
    if old is None or new is None:
        return None
    try:
        def entries(text: str) -> set[tuple]:
            return {
                (p["name"], p.get("version"), p.get("source"))
                for p in tomllib.loads(text).get("package", [])
            }

        old_entries, new_entries = entries(old), entries(new)
    except (tomllib.TOMLDecodeError, KeyError):
        return None
    return {entry[0] for entry in old_entries ^ new_entries}


def root_manifest_changes(old: str | None, new: str | None) -> tuple[bool, set[str]]:
    """What a root Cargo.toml change means: (is it global?, changed workspace dependencies).

    Global: any part other than `[workspace.dependencies]` changed (members,
    `[patch]`, profiles, lints, the root package). A changed workspace
    dependency affects the packages that use it.
    """
    if old is None or new is None:
        return True, set()
    try:
        old_doc, new_doc = tomllib.loads(old), tomllib.loads(new)
    except tomllib.TOMLDecodeError:
        return True, set()
    old_deps = old_doc.get("workspace", {}).pop("dependencies", {})
    new_deps = new_doc.get("workspace", {}).pop("dependencies", {})
    if old_doc != new_doc:
        return True, set()
    return False, {k for k in set(old_deps) | set(new_deps) if old_deps.get(k) != new_deps.get(k)}


def config_changes(old: str | None, new: str | None) -> tuple[bool, set[str]]:
    """What a ci/packages.toml change means: (is it global?, packages whose section changed)."""
    if old is None or new is None:
        return True, set()
    try:
        old_doc, new_doc = tomllib.loads(old), tomllib.loads(new)
    except tomllib.TOMLDecodeError:
        return True, set()
    old_pkgs, new_pkgs = old_doc.pop("packages", {}), new_doc.pop("packages", {})
    if old_doc != new_doc:  # [defaults] or any other top-level table
        return True, set()
    return False, {k for k in set(old_pkgs) | set(new_pkgs) if old_pkgs.get(k) != new_pkgs.get(k)}


def affected_with_reasons(changes: Changes, packages: dict[str, Package]) -> dict[str, str]:
    """Map each affected package to the reason it must run.

    Rules:
    - a file maps to the package with the longest matching directory, and the
      packages that depend on it (any dependency kind) are affected too;
    - Cargo.lock marks the packages that use a crate whose version or source
      changed, plus their dependents;
    - a global file marks every package (see `GLOBAL_PATHS`);
    - a `[packages.X]` section change in ci/packages.toml marks only X;
    - anything else (docs, specifications, prose) marks nothing.
    """
    everything = lambda why: {name: why for name in packages}  # noqa: E731
    direct: dict[str, str] = {}  # reasons that also reach the dependents
    only: dict[str, str] = {}  # reasons that do not
    workspace_deps: set[str] = set()
    paths: list[str] = []  # the non-prose paths, for the gate path prefixes

    for path in changes.files:
        if path.endswith(".md"):
            continue  # prose does not change what code does
        paths.append(path)
        if path == "Cargo.lock":
            crates = lock_changed_crates(changes.old(path), changes.new(path))
            if crates is None:
                return everything("Cargo.lock changed and could not be compared")
            crates -= set(packages)  # a workspace crate is covered by its own manifest
            for name, pkg in sorted(packages.items()):
                if used := sorted(crates & pkg.external):
                    direct.setdefault(name, f"Cargo.lock changed {used[0]}")
        elif path == "Cargo.toml":
            whole, deps = root_manifest_changes(changes.old(path), changes.new(path))
            if whole:
                return everything("the root Cargo.toml workspace, patch or profile settings changed")
            workspace_deps |= deps
        elif path == "ci/packages.toml":
            whole, names = config_changes(changes.old(path), changes.new(path))
            if whole:
                return everything("ci/packages.toml [defaults] changed")
            for name in names & set(packages):
                only.setdefault(name, "its section of ci/packages.toml changed")
        elif "foundation_ui_wire" in packages and (
            path == "backends/foundation_ci/src/wire.rs" or path.startswith("backends/foundation_ci/src/wire/")
            or path in ("backends/foundation_wasm_ui/runtimes/foundation-ui-wire.js", "pnpm-lock.yaml", "pnpm-workspace.yaml")
        ):
            direct.setdefault("foundation_ui_wire", f"{path} affects the wire bindings")
            if owner := owning_package(path, packages):
                direct.setdefault(owner, f"{path} changed")
        elif path.startswith(MANIFEST_CONSUMER_PREFIXES):
            # A reader's copy of a manifest fixture (spec 78). The drift check
            # runs once, in the synthetic package, so the fault names both
            # sides; the reader that owns the copy also runs its own tests.
            only.setdefault("manifest-contract", f"{path} changed")
            if owner := owning_package(path, packages):
                direct.setdefault(owner, f"{path} changed")
        elif is_global(path):
            return everything(f"{path} changed")
        elif owner := owning_package(path, packages):
            direct.setdefault(owner, f"{path} changed")

    for dep in sorted(workspace_deps):
        for name, pkg in sorted(packages.items()):
            if dep in pkg.direct_deps:
                direct.setdefault(name, f"the workspace dependency {dep} changed")

    reasons = dict(only)
    for name in sorted(direct):
        reasons.setdefault(name, direct[name])
    for name in sorted(direct):
        for dependent in sorted(packages[name].dependents):
            reasons.setdefault(dependent, f"depends on {name} ({direct[name]})")
    # A gate runs when a changed path belongs to one of its packages, or
    # starts with one of its path prefixes. It reads the files, not the
    # affected set: a dev-dependency cycle can mark a listed package through an
    # unrelated crate, and the gate must not follow that chain.
    for name, pkg in sorted(packages.items()):
        if not pkg.gate_recipe or name in reasons:
            continue
        hit = next(
            (
                p
                for p in paths
                if any(p.startswith(prefix) for prefix in pkg.gate_paths)
                or owning_package(p, packages) in pkg.gate_packages
            ),
            None,
        )
        if hit:
            reasons[name] = f"{hit} changed"
    return reasons


def resolve_base(explicit: str | None = None) -> str:
    """The base ref of a change: `--base`, CI_BASE_SHA, GITHUB_BASE_REF, or master.

    Order: the argument, `$CI_BASE_SHA`, `origin/$GITHUB_BASE_REF` (fetched when
    missing), then the merge base of HEAD and origin/master.
    """
    if explicit:
        return explicit
    if sha := os.environ.get("CI_BASE_SHA"):
        return sha
    if ref := os.environ.get("GITHUB_BASE_REF"):
        remote = f"origin/{ref}"
        if git("rev-parse", "--verify", "--quiet", remote, check=False).returncode != 0:
            git("fetch", "--no-tags", "origin", ref, check=False)
        return remote
    for candidate in ("origin/master", "master"):
        if git("rev-parse", "--verify", "--quiet", candidate, check=False).returncode == 0:
            return merge_base("HEAD", candidate) or candidate
    raise SystemExit("cannot find a base: pass --base, or fetch origin/master")


def compute_affected(
    packages: dict[str, Package], base: str, head: str = "HEAD"
) -> dict[str, str]:
    """The one implementation behind `plan`, `affected` and `run --if-affected`.

    Local changes (uncommitted and untracked files) count only for a local run
    on HEAD, never inside GitHub Actions.
    """
    include_local = head == "HEAD" and not os.environ.get("GITHUB_ACTIONS")
    return affected_with_reasons(git_changes(base, head, include_local), packages)


def select(args: argparse.Namespace, packages: dict[str, Package]) -> tuple[set[str], str]:
    requested = (args.packages or os.environ.get("CI_PACKAGES") or "").strip()
    if requested and requested != "all":
        names = {p for p in requested.replace(",", " ").split() if p}
        missing = sorted(names - set(packages))
        if missing:
            raise SystemExit(f"unknown package(s): {missing}")
        return names, "requested explicitly"
    if requested == "all":
        return set(packages), "all packages requested"

    base = args.base or os.environ.get("CI_BASE_SHA", "")
    head = args.head or os.environ.get("CI_HEAD_SHA", "") or "HEAD"
    # A new branch or a first push has an all-zero "before" commit: test everything.
    if base and not set(base) <= {"0"}:
        try:
            reasons = compute_affected(packages, base, head)
        except subprocess.CalledProcessError as err:
            # A force push can leave the "before" commit out of the clone.
            print(f"cannot diff against {base} ({err.stderr.strip()}); full run", file=sys.stderr)
            return set(packages), "full run (base commit not available)"
        return set(reasons), f"{len(reasons)} package(s) affected by the change"
    return set(packages), "full run"


# ---------------------------------------------------------------------------
# Running one package


def feature_flags(spec: str) -> list[str]:
    """`""` → default features; `"a b"` → `--features a,b`; anything starting
    with `-` is passed through verbatim (e.g. `--no-default-features --features x`)."""
    spec = spec.strip()
    if not spec:
        return []
    if spec.startswith("-"):
        return shlex.split(spec)
    return ["--features", ",".join(spec.split())]


def examples_commands(profile: str) -> dict[str, list[list[str]]]:
    """Build each configured application and the native workspace members."""
    plan: dict[str, list[list[str]]] = {step: [] for step in STEPS}
    group = tomllib.loads(CONFIG_PATH.read_text())["groups"]["examples"]
    for path in group["manifests"]:
        manifest = ROOT / path
        plan["build"].append(
            ["cargo", "build", "--target", "wasm32-unknown-unknown", "--manifest-path", manifest.as_posix()]
        )
    for member in group["build-members"]:
        plan["build"].append(["cargo", "build", "--profile", profile, "-p", member])
    return plan


def wasm_tests_commands() -> dict[str, list[list[str]]]:
    """Commands for the synthetic `wasm-tests` package (feature 22 E4, spec 88 T8).

    (1) Compile every crate with wasm tests, plus each standalone wasm test
    crate outside the root workspace, with `--tests --target wasm32` so the
    test code itself is checked (the default wasm gate checks libraries only,
    which let the `wasm_bindgen_test` suites rot). `foundation_http` and
    `foundation_connectrpc` get a library check: their dev-dependency
    `foundation_testing` pulls `socket2`, which has no wasm backend (#576).
    (2) Run the five executors, cheapest first: owned Deno, bindgen Deno, the
    valtron bindgen cases, the worker, the owned browser, bindgen web, then the
    failing fixture, which must turn both bindgen runners red. `MISE_ENV=wasm`
    (set in `ci/packages.toml`) selects `mise.wasm.toml`, which pins only deno +
    wasm-bindgen and turns off auto_install.
    """
    plan: dict[str, list[list[str]]] = {step: [] for step in STEPS}
    plan["build"] = [
        ["cargo", "check", "--tests", "--target", "wasm32-unknown-unknown",
         "-p", "foundation_core", *feature_flags("--no-default-features --features std,js-wasmbindgen")],
        ["cargo", "check", "--tests", "--target", "wasm32-unknown-unknown",
         "-p", "foundation_netio", *feature_flags("--no-default-features --features wasm-fetch")],
        # Spec 85 T5: the Durable Object stub client sits behind the `cloudflare`
        # feature, which no other step enables. A compile check keeps it honest.
        ["cargo", "check", "--lib", "--target", "wasm32-unknown-unknown",
         "-p", "foundation_netio", *feature_flags("--no-default-features --features wasm-fetch,cloudflare")],
        ["cargo", "check", "--tests", "--target", "wasm32-unknown-unknown",
         "-p", "foundation_wireguard", *feature_flags("--no-default-features --features wasm-bindgen-test")],
        ["cargo", "check", "--tests", "--target", "wasm32-unknown-unknown",
         "--manifest-path", "backends/foundation_core/integration/wasm_tests/Cargo.toml"],
        # Spec 85 T6: the standalone wasm test crate for the connectrpc streaming
        # sink and the foundation_http streaming inbound bridge. A package-level
        # `--tests` check is not possible for either crate (#576).
        ["cargo", "check", "--tests", "--target", "wasm32-unknown-unknown",
         "--manifest-path",
         "backends/foundation_connectrpc/integration/wasm/Cargo.toml"],
        # Spec 70 feature 76: the standalone Cloudflare wasm store tests. The
        # wrangler run below compiles them too, but this step names a compile
        # break directly, before the harness starts.
        ["cargo", "check", "--tests", "--target", "wasm32-unknown-unknown",
         "--manifest-path", "backends/foundation_db/integration/wasm_cf/Cargo.toml"],
        ["cargo", "check", "--tests", "--target", "wasm32-unknown-unknown",
         "--manifest-path", "backends/foundation_db/integration/browser/Cargo.toml"],
        ["cargo", "fmt", "--manifest-path",
         "backends/foundation_db/integration/browser/Cargo.toml", "--check"],
        # Spec 85 T5: the Durable Object stub client on the real local bindings.
        ["cargo", "check", "--tests", "--target", "wasm32-unknown-unknown",
         "--manifest-path", "backends/foundation_netio/integration/wasm_cf/Cargo.toml"],
        # This package sets fmt = "off" (the workspace fmt step cannot see a
        # crate outside the workspace), so the standalone crate's formatting
        # is checked here.
        ["cargo", "fmt", "--manifest-path",
         "backends/foundation_db/integration/wasm_cf/Cargo.toml", "--check"],
        ["cargo", "fmt", "--manifest-path",
         "backends/foundation_netio/integration/wasm_cf/Cargo.toml", "--check"],
        ["cargo", "fmt", "--manifest-path",
         "backends/foundation_core/integration/wasm_tests/Cargo.toml", "--check"],
        ["cargo", "fmt", "--manifest-path",
         "backends/foundation_connectrpc/integration/wasm/Cargo.toml", "--check"],
        # Spec 88 feature 02: the foundation_http wasm-bindgen crate. It is
        # outside the root workspace, so a `--tests` check by manifest is the
        # form, and its formatting is checked here (the package sets fmt = off).
        ["cargo", "check", "--tests", "--target", "wasm32-unknown-unknown",
         "--manifest-path", "backends/foundation_http/integration/wasm/Cargo.toml"],
        ["cargo", "fmt", "--manifest-path",
         "backends/foundation_http/integration/wasm/Cargo.toml", "--check"],
        # Spec 88 feature 02 T6: the owned-harness package. It leaves out the
        # fetch client, so its wasm module imports no wasm-bindgen glue.
        ["cargo", "check", "--tests", "--target", "wasm32-unknown-unknown",
         "--manifest-path",
         "backends/foundation_http/integration/wasm_owned/Cargo.toml"],
        ["cargo", "fmt", "--manifest-path",
         "backends/foundation_http/integration/wasm_owned/Cargo.toml", "--check"],
        # Spec 88 feature 03 T7: the foundation_connectrpc owned-harness package.
        # It leaves out the fetch client, so its wasm module imports only `abi`.
        ["cargo", "check", "--tests", "--target", "wasm32-unknown-unknown",
         "--manifest-path",
         "backends/foundation_connectrpc/integration/wasm_owned/Cargo.toml"],
        ["cargo", "fmt", "--manifest-path",
         "backends/foundation_connectrpc/integration/wasm_owned/Cargo.toml", "--check"],
        # Spec 88 T8: the wasm bridge of foundation_http and the wasm build of
        # foundation_connectrpc were compiled by no CI run. A package-level
        # `--tests` check is not possible for foundation_http (#576), so these
        # are library checks.
        ["cargo", "check", "--target", "wasm32-unknown-unknown", "-p", "foundation_http",
         *feature_flags("--no-default-features --features wasm-bindgen-http")],
        ["cargo", "check", "--target", "wasm32-unknown-unknown", "-p", "foundation_connectrpc",
         *feature_flags("--no-default-features --features rpc")],
        # Spec 88 T5: the regression fixture with one failing case.
        ["cargo", "check", "--tests", "--target", "wasm32-unknown-unknown",
         "--manifest-path",
         "backends/foundation_testbed/integration/bindgen_failing_case/Cargo.toml"],
        ["cargo", "fmt", "--manifest-path",
         "backends/foundation_testbed/integration/bindgen_failing_case/Cargo.toml", "--check"],
    ]
    plan["test"] = [
        # The five executors, cheapest failure first (spec 88 T8).
        ["mise", "run", "test:wasm-testbed:deno"],
        ["mise", "run", "test:wasm-bindgen:deno"],
        # Spec 88 #575: the 19 `dual!` wasm-bindgen cases.
        ["mise", "run", "test:wasm-bindgen:core"],
        # Spec 85 T6: foundation_netio's wasm suite executes (it was compile
        # checked only), and the standalone connectrpc/http wasm tests.
        ["mise", "run", "test:wasm-bindgen:netio"],
        ["mise", "run", "test:wasm-bindgen:connectrpc"],
        # Spec 70 feature 76: the D1/R2/KV wasm stores on the real local
        # bindings (`wrangler dev --local`). The REST clients use the same
        # local D1/R2 state through the explorer API.
        ["mise", "run", "test:wasm-testbed:wrangler"],
        # Spec 85 T5: the Durable Object stub client on the real local bindings.
        ["mise", "run", "test:wasm-testbed:wrangler-netio"],
        # The owned browser host, then the wasm-bindgen web host on
        # foundation_core's 34 cases (spec 88 T9, #586).
        ["mise", "run", "test:wasm-testbed:browser"],
        ["mise", "run", "test:wasm-bindgen:web"],
        # Spec 88 feature 02: the native pure-Rust wasm module suite (#570), then
        # the foundation_http bridge and writer cases on the three hosts.
        ["cargo", "test", "--profile", "uat", "-p", "foundation_http",
         *feature_flags("--features wasm-test")],
        ["mise", "run", "test:wasm-bindgen:http:deno"],
        ["mise", "run", "test:wasm-bindgen:http:web"],
        ["mise", "run", "test:wasm-bindgen:http:wrangler"],
        # Spec 88 feature 02 T6: the same pure-Rust cases on the owned harness,
        # with no fetch client in the module.
        ["mise", "run", "test:wasm-testbed:http:deno"],
        ["mise", "run", "test:wasm-testbed:http:browser"],
        # Spec 88 feature 03: the foundation_connectrpc wasm cases on the web and
        # workerd hosts, then the pure-Rust cases on the owned harness. The
        # Deno wasm-bindgen run is `test:wasm-bindgen:connectrpc` above.
        ["mise", "run", "test:wasm-bindgen:connectrpc:web"],
        ["mise", "run", "test:wasm-bindgen:connectrpc:wrangler"],
        ["mise", "run", "test:wasm-testbed:connectrpc:deno"],
        ["mise", "run", "test:wasm-testbed:connectrpc:browser"],
        # The suite proves it can fail: both bindgen runners must reject the
        # fixture's failing case (rules I1, I7).
        ["mise", "run", "test:wasm-testbed:bindgen-fails"],
    ]
    return plan


def manifest_contract_commands() -> dict[str, list[list[str]]]:
    """Commands for the synthetic `manifest-contract` package (spec 78).

    (1) Validate the schema document and every canonical fixture. (2) Compare
    each reader's copy with the canonical file by SHA-256. The copy check
    passes while a reader has no copies yet.
    """
    plan: dict[str, list[list[str]]] = {step: [] for step in STEPS}
    plan["build"] = [
        ["foundation-ci", "manifest-contract", "--check-schema"],
        ["foundation-ci", "manifest-contract", "--check-copies"],
    ]
    return plan


def test_command(name: str, run: str, profile: str, test_args: list[str]) -> list[str]:
    """One `cargo test` for one feature set."""
    cmd = ["cargo", "test", "--profile", profile, "-p", name, "--no-fail-fast", *feature_flags(run)]
    # `--nocapture` prints every test's output, so a failing or hanging
    # test leaves its own trace instead of a bare "FAILED" line.
    return cmd + ["--", "--nocapture", *test_args]


def commands(
    name: str, s: Settings, profile: str, platform: str = "linux"
) -> dict[str, list[list[str] | PlannedCommand]]:
    if name == "wasm-tests" and platform in ("macos", "windows"):
        # Spec 88 T8: the synthetic package has no cargo tests of its own. The
        # macOS job runs the owned browser suite, which needs only cargo and the
        # Chrome in /Applications. The Deno and wrangler runners stay Linux-only
        # because their tools are in the image. Windows opts out in
        # `ci/packages.toml`.
        plan: dict[str, list[list[str] | PlannedCommand]] = {step: [] for step in STEPS}
        if platform == "macos" and s.test != "off":
            runner = [
                "cargo", "run", "-p", "foundation_testbed", "--no-default-features",
                "--features", "wasm", "--profile", profile, "--bin", "wasm-testbed", "--",
                "browser",
            ]
            plan["test"] = [
                [*runner, "backends/foundation_testbed/integration/module",
                 "--filter", "passes", "--headless"],
                [*runner, "backends/foundation_core/integration/wasm_tests", "--headless"],
            ]
        return plan
    if platform in ("macos", "windows"):
        # The macOS and Windows jobs run tests only. Format, clippy and the wasm
        # gate stay on Linux. `cargo test` builds the targets, so no build step.
        host_plan: dict[str, list[list[str] | PlannedCommand]] = {step: [] for step in STEPS}
        host_runs = s.platform_runs(platform)
        if host_runs and s.test != "off":
            for run in host_runs:
                host_plan["test"].append(test_command(name, run, profile, s.test_args))
        return host_plan
    if name == "examples":
        return examples_commands(profile)
    if name == "wasm-tests":
        return wasm_tests_commands()
    if name == "manifest-contract":
        return manifest_contract_commands()
    plan: dict[str, list[list[str] | PlannedCommand]] = {step: [] for step in STEPS}
    if s.fmt != "off":
        plan["fmt"].append(["cargo", "fmt", "-p", name, "--check"])
    if name == "foundation_core" and s.build == "enforce":
        # Spec 70 feature 80: the executor wake functions are private to valtron.
        # One repository-wide scan, run with the package that owns them (in the
        # enforced `build` step), and the test of the scan itself.
        plan["build"].append(["foundation-ci", "check-executor-wake"])
        # Spec 70 feature 117: a crate reads the time from the injected `Clock`,
        # never from the global. The allowlist names every remaining offender.
        plan["build"].append(
            ["foundation-ci", "check-time-sources", "--check"]
        )
        # Spec 76 feature 06: a crate takes a `Ctx`, not a bare `Arc<dyn Clock>`,
        # and only a host entry point builds `MonotonicClock`.
        plan["build"].append(
            ["foundation-ci", "check-clock-params", "--check"]
        )
        # Issue #453: a crate reads random bytes and IDs from the injected
        # context, never from a global source. The allowlist names the
        # remaining offenders.
        plan["build"].append(
            ["foundation-ci", "check-entropy-sources", "--check"]
        )
        plan["build"].append([sys.executable, "-m", "unittest", "discover", "-s", "scripts/ci/tests"])
    if s.build != "off":
        # Library, binaries, tests, examples and benches: compile errors show
        # up here, separately from test failures.
        for run in s.build_runs:
            plan["build"].append(
                ["cargo", "build", "--profile", profile, "-p", name, "--all-targets", *feature_flags(run)]
            )
    if s.clippy != "off":
        for run in s.clippy_runs or [s.runs[0]]:
            cmd = ["cargo", "clippy", "--profile", profile, "-p", name, "--all-targets", *feature_flags(run)]
            if s.clippy_deny_warnings:
                cmd += ["--no-deps", "--", "-D", "warnings"]
            plan["clippy"].append(cmd)
    if s.test != "off":
        for run in s.runs:
            plan["test"].append(test_command(name, run, profile, s.test_args))
    if s.wasm != "off":
        # A wasm32 compile gate: no `--all-targets`/profile (wasm has no test
        # binaries or uat tuning), just `cargo check` on the wasm-relevant
        # feature set. Catches the `multi`-into-`!Send`-wasm leak and other
        # native-dep regressions that native-only builds never see.
        wasm_commands: list[list[str]] = []
        for run in s.wasm_runs:
            wasm_commands.append(
                ["cargo", "check", "--target", "wasm32-unknown-unknown", "-p", name, *feature_flags(run)]
            )
        if s.wasm_expect_error:
            # The configuration is unsupported, and the crate refuses it with a
            # `compile_error!`. Require that exact failure, so the message and
            # the documented minimum cannot drift apart.
            expect = s.wasm_expect_error
            check = [
                "cargo",
                "check",
                "--target",
                "wasm32-unknown-unknown",
                "-p",
                name,
                *feature_flags(expect["run"]),
            ]
            wasm_commands.append(
                ["foundation-ci", "expect-compile-error", expect["contains"], "--", *check]
            )
        for cmd in wasm_commands:
            if s.wasm_deny_warnings:
                # `cargo check` rejects trailing rustc args, so the deny flag
                # goes through `RUSTFLAGS` for this command only.
                plan["wasm"].append(PlannedCommand(cmd, {"RUSTFLAGS": "-D warnings"}))
            else:
                plan["wasm"].append(cmd)
    return plan


def display_command(cmd: list[str]) -> str:
    """The command as one line for the log. Display only: no shell runs it.

    Every command runs as an argument list, so no POSIX shell is involved. The
    quoting follows the host (`shlex` on POSIX, `list2cmdline` on Windows).
    """
    if os.name == "nt":
        return subprocess.list2cmdline(cmd)
    return shlex.join(cmd)


def annotate(level: str, message: str) -> None:
    print(f"::{level}::{message}" if IN_GITHUB else f"{level}: {message}", flush=True)


# Lines that show why a test run failed. Kept for the end-of-run summary.
FAILURE_LINE = re.compile(r"^test .* \.\.\. FAILED$|^---- .* stdout ----$|panicked at")


def kill_process_group(proc: subprocess.Popen) -> None:
    """Kill `proc` and every process it started, then reap it.

    `run_streamed` starts each command in its own session. A test that forks a
    child leaves that child running when only the direct process is killed, and
    the child keeps the output pipe open, so the reader never ends. Killing the
    group ends both (issue #803).
    """
    if proc.poll() is not None:
        return
    try:
        os.killpg(proc.pid, signal.SIGKILL)
    except (ProcessLookupError, PermissionError):
        pass
    except AttributeError:
        # Windows has no process groups on `os`; the direct kill is all there is.
        proc.kill()


def run_streamed(
    cmd: list[str], env: dict[str, str], timeout: float, limit: int
) -> tuple[int, list[str]]:
    """Run `cmd`, stream its merged output, and keep the failure lines.

    Returns (exit code, kept lines). Raises `subprocess.TimeoutExpired` after it
    kills the process when `timeout` seconds pass. At most `limit` lines are kept.
    """
    proc = subprocess.Popen(
        cmd,
        cwd=ROOT,
        env=env,
        stdout=subprocess.PIPE,
        stderr=subprocess.STDOUT,
        text=True,
        # Cargo prints UTF-8 on every host. The Windows default code page
        # (cp1252) would garble or reject it.
        encoding="utf-8",
        errors="replace",
        bufsize=1,
        # A timeout must kill the whole tree. `proc.kill()` alone leaves a test
        # binary (a grandchild) alive, and it keeps the pipe open, so the loop
        # below never ends: the macOS 2/4 shard of the nightly hung for hours
        # this way (issue #803).
        start_new_session=True,
    )
    kept: list[str] = []
    timer = threading.Timer(timeout, kill_process_group, args=(proc,))
    timer.start()
    try:
        after_panic = False
        assert proc.stdout is not None
        for raw in proc.stdout:
            sys.stdout.write(raw)
            sys.stdout.flush()
            text = raw.rstrip("\n")
            if FAILURE_LINE.search(text) or after_panic:
                if len(kept) < limit:
                    kept.append(text)
            # The line after `panicked at` holds the panic message.
            after_panic = "panicked at" in text
        code = proc.wait()
    finally:
        expired = not timer.is_alive()
        timer.cancel()
        if proc.poll() is None:
            proc.kill()
            proc.wait()
        if proc.stdout is not None and not proc.stdout.closed:
            proc.stdout.close()
    if expired:
        # Close the pipe so a grandchild that outlived the group cannot keep the
        # reader loop in `run_streamed` from returning.
        if proc.stdout is not None:
            proc.stdout.close()
        raise subprocess.TimeoutExpired(cmd, timeout)
    return code, kept


def run_package(
    name: str,
    steps: list[str],
    profile: str,
    platform: str | None = None,
    report: list[tuple[str, list[str], dict[str, list[str]]]] | None = None,
) -> int:
    """Run the steps of one package. Return 1 when a command failed.

    `report` collects `(name, failures, details)` for a failed package, so
    `run-many` can print one combined summary.
    """
    platform = platform or host_platform()
    packages = load_workspace()
    if name not in packages:
        raise SystemExit(f"unknown package: {name}")
    s = load_settings(packages)[name]
    if s.skip:
        print(f"skipping {name}: {s.skip}")
        return 0

    if platform != "linux" and s.platform_runs(platform) is None:
        label = {"macos": "macOS", "windows": "Windows"}[platform]
        opt_out = s.macos_opt_out if platform == "macos" else s.windows_opt_out
        why = f"it opted out: {opt_out}" if opt_out else "every run names a Linux-only feature"
        print(f"skipping {name}: not tested on {label}; {why}")
        return 0

    plan = commands(name, s, profile, platform)
    # The package's `env` applies to every step. A value already set in the
    # environment wins, so a bigger machine can still override it locally.
    # On macOS and Windows the package's `<platform>-env` replaces `env`.
    package_env = s.platform_env(platform)
    env = {**package_env, **os.environ}
    if package_env:
        print(f"{name}: env " + " ".join(f"{k}={v}" for k, v in sorted(package_env.items())), flush=True)
    # One message per failed or timed-out command. Used for the summary below.
    failures: list[str] = []
    # Kept failure lines per failure note, printed under it in the summary.
    details: dict[str, list[str]] = {}
    timed_out = False
    # One hard deadline for the whole package. GitHub gives the same job
    # `timeout-minutes`; a local run had no kill switch, so a step that looped
    # (a hung test, a deadlocked build) never returned. Each command borrows
    # the time still left, and a command that overruns is fatal for the package.
    deadline = time.monotonic() + s.timeout_minutes * 60
    for step in steps:
        mode = getattr(s, step)
        for entry in plan[step]:
            if isinstance(entry, PlannedCommand):
                cmd, cmd_env = entry.argv, entry.env
            else:
                cmd, cmd_env = entry, {}
            line = display_command(cmd)
            if cmd_env:
                # Show the command-only environment in the log, so a reader can
                # see the deny flag that the runner applies.
                line = " ".join(
                    f"{k}={display_command([v])}" for k, v in sorted(cmd_env.items())
                ) + " " + line
            print(f"::group::{step}: {line}" if IN_GITHUB else f"$ {line}", flush=True)
            remaining = deadline - time.monotonic()
            if remaining <= 0:
                if IN_GITHUB:
                    print("::endgroup::", flush=True)
                note = f"{name}: `{line}` timed out after {s.timeout_minutes} minutes"
                failures.append(note)
                annotate("error", note)
                timed_out = True
                break
            try:
                code, kept = run_streamed(
                    cmd, {**env, **cmd_env}, remaining, s.failure_lines
                )
            except subprocess.TimeoutExpired:
                if IN_GITHUB:
                    print("::endgroup::", flush=True)
                note = f"{name}: `{line}` timed out after {s.timeout_minutes} minutes"
                failures.append(note)
                annotate("error", note)
                timed_out = True
                break
            if IN_GITHUB:
                print("::endgroup::", flush=True)
            if code == 0:
                continue
            if mode == "enforce":
                note = f"{name}: `{line}` failed"
                failures.append(note)
                details[note] = kept
                annotate("error", note)
            else:
                why = f" — {s.reason}" if s.reason else ""
                annotate("warning", f"{name}: `{line}` failed (report-only{why})")
        if timed_out:
            # A timeout ends the package, as it always did. Skip later steps.
            break

    if failures:
        # Why this summary: the per-command error line can scroll out of the log
        # tail. GitHub's log API returns only the last 5000 lines. A later command
        # can print thousands of lines and push the error out of that window.
        # This block prints last, so every failed command stays visible.
        steps_text = ", ".join(steps)
        header = f"{name}: {len(failures)} failed command(s) in step {steps_text}"
        if IN_GITHUB:
            print(f"::group::{header}", flush=True)
        else:
            print(header, flush=True)
        for note in failures:
            print(note, flush=True)
            for kept_line in details.get(note, []):
                print(f"    {kept_line}", flush=True)
        if IN_GITHUB:
            print("::endgroup::", flush=True)
        annotate("error", f"{header}: " + "; ".join(failures))
        if report is not None:
            report.append((name, list(failures), dict(details)))

    return 1 if failures else 0


def run_many(
    names: list[str],
    steps: list[str],
    profile: str,
    if_affected: bool = False,
    base: str | None = None,
    head: str | None = None,
    platform: str | None = None,
) -> int:
    """Run several packages in turn with one target directory (one shard job).

    It does not stop at the first failure. Dependencies that two packages share
    build once, because every package uses the same Cargo target. It ends
    with one summary block that lists each failed package, its failed commands
    and their failure lines. Return 1 when any package failed.
    """
    report: list[tuple[str, list[str], dict[str, list[str]]]] = []
    failed: list[str] = []
    for name in names:
        print(f"==== {name} ====", flush=True)
        if if_affected and not_affected(name, base, head):
            continue
        if run_package(name, steps, profile, platform, report) != 0:
            failed.append(name)
    print(f"==== summary: {len(names)} package(s), {len(failed)} failed ====", flush=True)
    if IN_GITHUB and failed:
        print("::group::failed packages", flush=True)
    for name, failures, details in report:
        print(f"{name}: {len(failures)} failed command(s)", flush=True)
        for note in failures:
            print(f"  {note}", flush=True)
            for kept_line in details.get(note, []):
                print(f"      {kept_line}", flush=True)
    for name in failed:
        if name not in {r[0] for r in report}:
            print(f"{name}: failed", flush=True)
    if IN_GITHUB and failed:
        print("::endgroup::", flush=True)
    if failed:
        annotate("error", "failed packages: " + ", ".join(failed))
    return 1 if failed else 0


# ---------------------------------------------------------------------------
# Platform guard
#
# Every package is tested on macOS and Windows unless it opts out. The guard
# keeps the opt-outs and overrides honest. It runs in `plan`, so every CI run
# checks it.


def cargo_features(package_dir: Path) -> set[str] | None:
    """The feature names a package's Cargo.toml offers, or None without a manifest.

    That is the `[features]` table plus every optional dependency, which cargo
    turns into an implicit feature of the same name.
    """
    manifest = package_dir / "Cargo.toml"
    if not manifest.is_file():
        return None
    try:
        data = tomllib.loads(manifest.read_text(encoding="utf-8"))
    except tomllib.TOMLDecodeError:
        return None  # a manifest that is a template, not TOML: cannot check
    names = set(data.get("features", {}))

    def collect(tables: dict) -> None:
        for dep, spec in tables.items():
            if isinstance(spec, dict) and spec.get("optional"):
                names.add(dep)

    for key in ("dependencies", "build-dependencies"):
        collect(data.get(key, {}))
    for target in data.get("target", {}).values():
        collect(target.get("dependencies", {}))
    return names


def platform_guard(
    packages: dict[str, Package], settings: dict[str, Settings], root: Path = ROOT
) -> list[str]:
    """One error message per broken `macos-*` / `windows-*` setting.

    Two checks:
    - an opt-out (`<platform>-tests = "none"`) has a reason;
    - a `<platform>-runs` entry names only features the package has.

    The synthetic packages (`examples`, `wasm-tests`) have no manifest of their
    own, so the feature check skips them. Skipped packages are not checked.
    """
    errors = []
    for name in sorted(packages):
        s = settings[name]
        if s.skip:
            continue
        features = None if name in ("examples", "wasm-tests") else cargo_features(root / packages[name].dir)
        for plat, label in (("macos", "macOS"), ("windows", "Windows")):
            opt_out = s.macos_opt_out if plat == "macos" else s.windows_opt_out
            override = s.macos_runs_override if plat == "macos" else s.windows_runs_override
            if opt_out is not None and not opt_out.strip():
                errors.append(
                    f"{name}: `{plat}-tests = \"none\"` has no reason. Add a `{plat}-reason` "
                    f"(or `reason`) in ci/packages.toml that names the missing tool, library or "
                    f"service on {label}."
                )
            if features is None or override is None:
                continue
            for run in override:
                for feature in run_features(run):
                    if feature.split("/", 1)[0].removeprefix("dep:") not in features:
                        errors.append(
                            f"{name}: `{plat}-runs` entry {run!r} names feature {feature!r}, "
                            f"which {packages[name].dir}/Cargo.toml does not define."
                        )
    return errors


# ---------------------------------------------------------------------------
# CLI


def cmd_list(_: argparse.Namespace) -> int:
    packages = load_workspace()
    settings = load_settings(packages)
    for name in sorted(packages):
        p, s = packages[name], settings[name]
        status = f"SKIP: {s.skip}" if s.skip else f"fmt={s.fmt} build={s.build} clippy={s.clippy}{'+deny' if s.clippy_deny_warnings else ''} test={s.test} wasm={s.wasm}"
        runs = ", ".join(repr(r) for r in s.runs)
        env = "".join(f"  {k}={v}" for k, v in sorted(s.env.items()))
        print(f"{name:36} {status:42} runs=[{runs}]{'  +llama.cpp' if p.needs_llama else ''}{env}")
    return 0


def package_weight(s: Settings, plat: str) -> int:
    """The weight of a package for sharding: its test runs and desktop suites."""
    return len(s.platform_runs(plat) or []) + len(s.desktop_tests) + len(s.desktop_headless_tests)


def split_shards(items: list[dict], count: int) -> list[list[dict]]:
    """Split `items` (dicts with `package` and `weight`) into at most `count` shards.

    Greedy: take the heaviest package first and put it in the lightest shard.
    The result is deterministic (ties break on the package name and the shard
    index), has no empty shard, and holds every package exactly once.
    """
    if not items:
        return []
    count = max(1, min(count, len(items)))
    shards: list[list[dict]] = [[] for _ in range(count)]
    loads = [0] * count
    for item in sorted(items, key=lambda i: (-i["weight"], i["package"])):
        index = min(range(count), key=lambda k: (loads[k], k))
        shards[index].append(item)
        loads[index] += item["weight"]
    return [sorted(shard, key=lambda i: i["package"]) for shard in shards]


def shard_matrix(
    items: list[dict], count: int, max_timeout: int
) -> list[dict]:
    """The matrix entries of one OS: one entry per shard."""
    shards = split_shards(items, count)
    return [
        {
            "shard": f"{n}/{len(shards)}",
            "index": n,
            "packages": " ".join(i["package"] for i in shard),
            # A wasm group has `test = "off"`, but its build and clippy steps
            # run on every host (issue #1461).
            "wasm-packages": " ".join(
                i["package"] for i in shard if i.get("wasm_group", False)
            ),
            "weight": sum(i["weight"] for i in shard),
            "timeout": min(sum(i["timeout"] for i in shard), max_timeout),
            "llama": any(i["llama"] for i in shard),
            "wasm-packages": " ".join(i["package"] for i in shard if i.get("wasm_group")),
        }
        for n, shard in enumerate(shards, start=1)
    ]


def shard_settings() -> dict[str, int]:
    """`macos-shards`, `windows-shards` and `shard-timeout-minutes` from `[defaults]`."""
    defaults = tomllib.loads(CONFIG_PATH.read_text()).get("defaults", {})
    result = {}
    for key, fallback in (("macos-shards", 4), ("windows-shards", 4), ("shard-timeout-minutes", 300)):
        value = defaults.get(key, fallback)
        if not isinstance(value, int) or isinstance(value, bool) or value < 1:
            raise SystemExit(f"[defaults]: `{key}` must be a positive integer")
        result[key] = value
    return result


def cmd_plan(args: argparse.Namespace) -> int:
    packages = load_workspace()
    settings = load_settings(packages)
    if problems := platform_guard(packages, settings):
        for problem in problems:
            annotate("error", problem)
        return 1
    selected, why = select(args, packages)

    include = [
        {
            "package": name,
            "llama": packages[name].needs_llama,
            "timeout": settings[name].timeout_minutes,
            "container-options": settings[name].container_options,
        }
        for name in sorted(selected)
        if not settings[name].skip and not packages[name].gate_recipe
    ]
    gates_in = sorted(n for n in selected if packages[n].gate_recipe)
    skipped = sorted(n for n in selected if settings[n].skip)
    matrix = json.dumps({"include": include})
    # The packages whose desktop test targets run in the desktop job.
    desktop_packages = " ".join(
        item["package"]
        for item in include
        if settings[item["package"]].test != "off"
        and settings[item["package"]].desktop_tests
    )
    # The packages whose headless desktop test targets run in the headless desktop job.
    desktop_headless_packages = " ".join(
        item["package"]
        for item in include
        if settings[item["package"]].test != "off"
        and settings[item["package"]].desktop_headless_tests
    )
    # The macOS and Windows test matrices: every selected package that has a
    # run for that OS, so every package except the opted-out ones. GitHub allows
    # 256 jobs per matrix; the workspace has about 110 packages, so it fits. If
    # the workspace ever passes 256 packages, split the matrix by package.
    def platform_include(plat: str) -> list[dict]:
        return [
            {
                "package": item["package"],
                "llama": item["llama"],
                "timeout": item["timeout"],
                "weight": package_weight(settings[item["package"]], plat),
                "wasm_group": packages[item["package"]].wasm_group,
            }
            for item in include
            if settings[item["package"]].platform_runs(plat) is not None
            and (
                settings[item["package"]].test != "off"
                or packages[item["package"]].wasm_group
            )
        ]

    # One matrix entry per shard, not per package: a shard job tests several
    # packages in a row with one target directory (see `run_many`).
    sh = shard_settings()
    macos_include = platform_include("macos")
    macos_shards = shard_matrix(macos_include, sh["macos-shards"], sh["shard-timeout-minutes"])
    macos_matrix = json.dumps({"include": macos_shards})
    windows_include = platform_include("windows")
    windows_shards = shard_matrix(windows_include, sh["windows-shards"], sh["shard-timeout-minutes"])
    windows_matrix = json.dumps({"include": windows_shards})
    summary = f"{len(include)} package(s) selected ({why})"
    print(summary, file=sys.stderr)
    if gates_in:
        print(f"gates: {', '.join(gates_in)}", file=sys.stderr)

    if out := os.environ.get("GITHUB_OUTPUT"):
        with open(out, "a") as fh:
            fh.write(f"matrix={matrix}\ncount={len(include)}\n")
            fh.write(f"desktop-packages={desktop_packages}\n")
            fh.write(f"desktop-headless-packages={desktop_headless_packages}\n")
            fh.write(f"macos-matrix={macos_matrix}\nmacos-count={len(macos_include)}\n")
            fh.write(f"macos-shard-count={len(macos_shards)}\n")
            fh.write(f"windows-matrix={windows_matrix}\nwindows-count={len(windows_include)}\n")
            fh.write(f"windows-shard-count={len(windows_shards)}\n")
            for plat, limit in max_parallel().items():
                fh.write(f"max-parallel-{plat}={limit}\n")
    if step_summary := os.environ.get("GITHUB_STEP_SUMMARY"):
        with open(step_summary, "a") as fh:
            fh.write(f"### CI plan\n\n{summary}\n\n")
            for item in include:
                fh.write(f"- `{item['package']}`{' (needs llama.cpp)' if item['llama'] else ''}\n")
            if gates_in:
                fh.write(f"\nGates (selected, not matrix jobs): {', '.join(gates_in)}\n")
            for label, shards in (("macOS", macos_shards), ("Windows", windows_shards)):
                for shard in shards:
                    fh.write(f"\n{label} {shard['shard']} (weight {shard['weight']}): {shard['packages']}\n")
            for name in skipped:
                fh.write(f"- ~~`{name}`~~ skipped: {settings[name].skip}\n")
    print(matrix)
    return 0


def cmd_affected(args: argparse.Namespace) -> int:
    packages = load_workspace()
    base = resolve_base(args.base)
    head = args.head or "HEAD"
    reasons = compute_affected(packages, base, head)
    if args.json:
        print(json.dumps({"base": base, "head": head, "affected": reasons}, indent=2, sort_keys=True))
    else:
        print(f"{len(reasons)} of {len(packages)} package(s) affected by {base}..{head}")
        for name in sorted(reasons):
            print(f"{name:36} {reasons[name]}")
    return 0


def not_affected(name: str, base_arg: str | None, head_arg: str | None) -> bool:
    """True when `--if-affected` says to skip `name`.

    It fails open: when git cannot say, the package runs.
    """
    try:
        packages = load_workspace()
        base = resolve_base(base_arg)
        head = head_arg or "HEAD"
        reasons = compute_affected(packages, base, head)
    except (subprocess.CalledProcessError, SystemExit, OSError) as err:
        print(f"{name}: cannot tell what changed ({err}); running", file=sys.stderr)
        return False
    if name in reasons:
        return False
    print(f"{name}: not affected by {base}..{head}, skipping")
    return True


def cmd_run(args: argparse.Namespace) -> int:
    if args.if_affected and not_affected(args.package, args.base, args.head):
        return 0
    return run_package(args.package, args.step or list(STEPS), args.profile)


def cmd_run_many(args: argparse.Namespace) -> int:
    return run_many(
        args.packages, args.step or list(STEPS), args.profile, args.if_affected, args.base, args.head
    )
