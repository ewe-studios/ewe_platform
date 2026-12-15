"""Manage one user job per reminder key under the registry lock."""

from __future__ import annotations

import os
from pathlib import Path
import plistlib
import re
import shlex
import subprocess
import sys

import registry


def _run(command, *, data=None, **variables):
    try:
        return subprocess.run(command, input=data, capture_output=True, timeout=20,
                              env={**os.environ, "LC_ALL": "C", **variables})
    except (OSError, subprocess.TimeoutExpired) as error:
        raise ValueError(f"Cannot run {command[0]} for coordination.") from error


def _table() -> bytes:
    result = _run(["crontab", "-l"])
    if not result.returncode:
        return result.stdout
    if result.returncode == 1 and b"no crontab for " in result.stderr:
        return b""
    raise ValueError("Cannot read the user crontab.")


def choose() -> str:
    if sys.platform == "win32":
        return "windows"
    try:
        _table()
        return "cron"
    except ValueError:
        if sys.platform == "darwin":
            return "launchd"
        raise


def _quote(value: str) -> str:
    # Cron processes percent signs before the shell reads its quotes.
    return r'''"$(printf '\045')"'''.join(map(shlex.quote, value.split("%")))


def _cron(root, label, args, wanted, minutes):
    import fcntl

    marker = f"# {label}".encode()
    command = " ".join(map(_quote, args))
    minute = "*" if minutes == 1 else "*/5"
    line = f"{minute} * * * * {command} >/dev/null 2>&1 ".encode() + marker + b"\n"
    if len(line) >= 1000:
        raise ValueError("The reminder exceeds the cron line length limit.")
    # Serialize changes from different repositories for this user.
    handle = os.open(Path.home(), os.O_RDONLY)
    try:
        fcntl.flock(handle, fcntl.LOCK_EX)
        table = _table()
        lines = table.splitlines(keepends=True)
        matches = [entry for entry in lines if marker in entry]
        if matches and matches != [line]:
            raise ValueError(
                f"Cron entry {label} differs from the expected job. "
                "Use the original Python executable and checkout path, or inspect the entry with crontab -e."
            )
        if wanted is None or wanted == bool(matches):
            return bool(matches)
        if wanted:
            if table and not table.endswith(b"\n"):
                raise ValueError("The last cron entry has no newline.")
            changed = table + line
        else:
            changed = b"".join(entry for entry in lines if entry != line)
        if _table() != table:
            raise ValueError("The user crontab changed. Retry the operation.")
        if _run(["crontab", "-"], data=changed).returncode or _table() != changed:
            raise ValueError("Cannot verify the user crontab update.")
        return wanted
    finally:
        os.close(handle)


def _launchd(root, label, args, wanted, minutes):
    domain = f"gui/{os.getuid()}"
    service = f"{domain}/{label}"
    metadata = Path(registry.git(root, "rev-parse", "--absolute-git-dir"))
    path = registry.path(metadata, label + ".plist")
    expected = plistlib.dumps(dict(Label=label, ProgramArguments=args, StartInterval=60 * minutes))
    if path.exists() and path.read_bytes() != expected:
        raise ValueError("Another job owns this launchd file.")
    result = _run(["launchctl", "print", service])
    if result.returncode not in (0, 113):
        raise ValueError("Cannot check the launchd service.")
    loaded = result.returncode == 0
    if loaded and (not path.exists() or
                   b"path = " + os.fsencode(path) not in [entry.strip() for entry in result.stdout.splitlines()]):
        raise ValueError("Cannot verify ownership of the launchd service.")
    if wanted is None:
        return loaded
    if wanted and not loaded:
        if not path.exists():
            with path.open("xb") as stream:
                stream.write(expected)
        if _run(["launchctl", "bootstrap", domain, str(path)]).returncode:
            raise ValueError("Cannot load the launchd reminder.")
    if not wanted and loaded and _run(["launchctl", "bootout", service]).returncode:
        raise ValueError("Cannot unload the launchd reminder.")
    if loaded != wanted and _launchd(root, label, args, None, minutes) != wanted:
        raise ValueError("Cannot verify the launchd change.")
    if not wanted:
        path.unlink(missing_ok=True)
    return wanted


_WINDOWS = r"""
$ErrorActionPreference = 'Stop'
$name = $env:LETS_NAME
$user = [Security.Principal.WindowsIdentity]::GetCurrent()
function Find-Reminder {
    $task = Get-ScheduledTask -TaskPath '\' | Where-Object { $_.TaskName -eq $name }
    if (!$task) { return $false }
    if ($task.Principal.UserId -notin @($user.Name, $user.User.Value) -or
        $task.Actions.Count -ne 1 -or $task.Actions[0].Execute -cne $env:LETS_EXE -or
        $task.Actions[0].Arguments -cne $env:LETS_ARGS -or $task.Triggers.Count -ne 1 -or
        $task.Triggers[0].Repetition.Interval -ne 'PT1M') { throw 'Unexpected task owner or action' }
    if ($env:LETS_MODE -ne 'remove' -and (!$task.Settings.Enabled -or !$task.Triggers[0].Enabled)) {
        throw 'Task disabled'
    }
    return $true
}
$found = Find-Reminder
if ($env:LETS_MODE -eq 'ensure' -and !$found) {
    $action = New-ScheduledTaskAction -Execute $env:LETS_EXE -Argument $env:LETS_ARGS
    $timer = New-ScheduledTaskTrigger -Once -At (Get-Date).AddMinutes(1) -RepetitionInterval (New-TimeSpan -Minutes 1)
    $owner = New-ScheduledTaskPrincipal -UserId $user.Name -LogonType Interactive -RunLevel Limited
    Register-ScheduledTask -TaskName $name -Action $action -Trigger $timer -Principal $owner | Out-Null
} elseif ($env:LETS_MODE -eq 'remove' -and $found) {
    Unregister-ScheduledTask -TaskName $name -TaskPath '\' -Confirm:$false
}
if (Find-Reminder) { 'present' } else { 'absent' }
"""


def _windows(root, label, args, wanted, minutes):
    mode = {None: "check", True: "ensure", False: "remove"}[wanted]
    script = _WINDOWS if minutes == 1 else _WINDOWS.replace("PT1M", "PT5M")
    result = _run(["powershell.exe", "-NoProfile", "-NonInteractive", "-Command", script],
                  LETS_MODE=mode, LETS_NAME=label, LETS_EXE=args[0],
                  LETS_ARGS=subprocess.list2cmdline(args[1:]))
    state = result.stdout.strip()
    if result.returncode or state not in (b"present", b"absent"):
        raise ValueError("Cannot verify the Windows reminder task or its owner.")
    return state == b"present"


def _job(root, backend, key, wanted, *, legacy=False):
    if not re.fullmatch("[a-f0-9]{32}", key):
        raise ValueError("Invalid reminder key.")
    if not root.is_absolute() or any(c in str(root) + sys.executable for c in "\n\r\0"):
        raise ValueError("Use an absolute path without control characters.")
    args = [sys.executable, "-B", str(root / ".agentbench/tools/letsagent.py"),
            "--root", str(root), "reminder-tick", "--key", key]
    handlers = {"cron": _cron, "launchd": _launchd, "windows": _windows}
    if backend not in handlers or (backend == "windows") != (sys.platform == "win32") or (
            backend == "launchd" and sys.platform != "darwin"):
        raise ValueError(f"Scheduler {backend} is unavailable on this platform.")
    found = handlers[backend](root, f"org.ewe-studios.letsagent.{key}", args, wanted, 5 if legacy else 1)
    if wanted is not None and found != wanted:
        raise ValueError("The scheduler did not confirm the change.")
    return found


def present(root: Path, backend: str, key: str) -> bool:
    return _job(root, backend, key, None)


def ensure(root: Path, backend: str, key: str) -> None:
    _job(root, backend, key, True)


def remove(root: Path, backend: str, key: str) -> None:
    _job(root, backend, key, False)


def remove_legacy(root: Path, backend: str, key: str) -> None:
    """Remove only a verified five-minute job from the previous version."""
    _job(root, backend, key, False, legacy=True)
