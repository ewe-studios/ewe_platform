#!/usr/bin/env python3
"""Observe a desktop window through Linux accessibility."""

import argparse
from dataclasses import dataclass
from io import BytesIO
import json
import os
from pathlib import Path
import re
import subprocess
import sys
import time

import gi

gi.require_version("Atspi", "2.0")
from gi.repository import Atspi, GLib
from PIL import Image


@dataclass(frozen=True)
class Window:
    id: int
    title: str
    width: int
    height: int
    region: str | None = None
    focused: bool = True


def command(*args):
    return subprocess.run(args, check=True, capture_output=True, timeout=3).stdout


def children(node):
    for index in range(node.get_child_count()):
        child = node.get_child_at_index(index)
        if child is not None:
            yield child


def accessible_window(pid):
    windows = []
    for app in children(Atspi.get_desktop(0)):
        if app.get_process_id() == pid:
            windows.extend(
                item
                for item in children(app)
                if item.get_role() in (Atspi.Role.FRAME, Atspi.Role.WINDOW)
            )
    if len(windows) > 1:
        raise ValueError(f"Process {pid} has more than one accessibility window")
    return windows[0] if windows else None


def named_elements(window, request, frame):
    role_names = {
        "text": Atspi.Role.LABEL,
        "image": Atspi.Role.IMAGE,
        "button": Atspi.Role.PUSH_BUTTON,
        "text_field": Atspi.Role.ENTRY,
        "checkbox": Atspi.Role.CHECK_BOX,
        "radio_button": Atspi.Role.RADIO_BUTTON,
    }
    selectors = request["required"] + request["absent"]
    roles = {(selector["id"], role_names[selector["role"]]) for selector in selectors}
    groups = [(group["id_prefix"], role_names[group["role"]]) for group in request["collect"]]
    matches = {}
    pending = list(children(window))
    while pending:
        node = pending.pop()
        pending.extend(children(node))
        role = node.get_role()
        if role not in role_names.values():
            continue
        name = node.get_accessible_id()
        if not name:
            continue
        if (name, role) not in roles:
            if not any(role == expected and name.startswith(prefix) for prefix, expected in groups):
                continue
            states = node.get_state_set()
            rect = bounds(node)
            if not (states.contains(Atspi.StateType.SHOWING)
                    and states.contains(Atspi.StateType.VISIBLE) and rect is not None
                    and rect.x < frame.width and rect.y < frame.height
                    and rect.x + rect.width > 0 and rect.y + rect.height > 0):
                continue
        if name in matches:
            raise ValueError(f"More than one visible element has identifier {name}")
        matches[name] = node
    return matches, role_names


def x11_windows(pid):
    clients = command("xprop", "-root", "_NET_CLIENT_LIST").decode()
    for address in re.findall(r"0x[0-9a-fA-F]+", clients):
        properties = command(
            "xprop", "-id", address, "_NET_WM_PID", "_NET_WM_NAME", "_NET_WM_STATE"
        ).decode()
        owner = re.search(r"^_NET_WM_PID\(CARDINAL\) = (\d+)$", properties, re.M)
        if not owner or int(owner[1]) != pid or "_NET_WM_STATE_HIDDEN" in properties:
            continue
        title = re.search(r'^_NET_WM_NAME\(UTF8_STRING\) = "(.*)"$', properties, re.M)
        geometry = command("xdotool", "getwindowgeometry", "--shell", address).decode()
        dimensions = dict(line.split("=", 1) for line in geometry.splitlines() if "=" in line)
        width, height = int(dimensions.get("WIDTH", 0)), int(dimensions.get("HEIGHT", 0))
        if width <= 0 or height <= 0:
            raise ValueError(f"Invalid client geometry for X11 window {address}")
        yield Window(int(address, 16), title[1] if title else "", width, height)


def sway_windows(pid):
    pending = [json.loads(command("swaymsg", "-t", "get_tree", "-r"))]
    while pending:
        node = pending.pop()
        pending.extend(node["nodes"])
        pending.extend(node["floating_nodes"])
        if node.get("pid") != pid or node.get("window") is not None:
            continue
        if not node.get("visible"):
            continue
        outer, client = node["rect"], node["window_rect"]
        x, y = outer["x"] + client["x"], outer["y"] + client["y"]
        width, height = client["width"], client["height"]
        if width > 0 and height > 0:
            yield Window(
                node["id"], node["name"] or "", width, height, f"{x},{y} {width}x{height}", node["focused"]
            )


def screenshot(window):
    if window.region is None:
        return command("import", "-window", hex(window.id), "png:-")
    return command("grim", "-g", window.region, "-")


def matches_pixels(png, samples):
    with Image.open(BytesIO(png)) as image:
        color = image.convert("RGB")
        for sample in samples:
            x = color.width * sample["x_percent"] // 100
            y = color.height * sample["y_percent"] // 100
            actual = color.getpixel((x, y))
            if not any(
                all(abs(channel - target) <= sample["tolerance"] for channel, target in zip(actual, expected))
                for expected in sample["colors"]
            ):
                return False
    return True


def single_color(png):
    """Return whether every pixel in the image has the same color."""
    with Image.open(BytesIO(png)) as image:
        colors = image.convert("RGB").getcolors(maxcolors=2)
    return colors is not None and len(colors) == 1


def bounds(node):
    component = node.get_component_iface()
    if component is None:
        return None
    rect = component.get_extents(Atspi.CoordType.WINDOW)
    return rect if rect.width > 0 and rect.height > 0 else None


def element_text(node):
    name = node.get_name()
    if name:
        return name
    text = node.get_text_iface()
    if text is None:
        return ""
    return Atspi.Text.get_text(text, 0, Atspi.Text.get_character_count(text))


def describe_elements(elements):
    details = []
    for identifier, node in sorted(elements.items()):
        rect = bounds(node)
        area = (rect.x, rect.y, rect.width, rect.height) if rect is not None else None
        details.append(
            f"{identifier} role={node.get_role_name()!r} "
            f"interfaces={node.get_interfaces()!r} text={element_text(node)!r} bounds={area}"
        )
    return ", ".join(details) or "no named elements"


def observation(request, window, elements, role_names):
    def present(selector):
        node = elements.get(selector["id"])
        return node is not None and node.get_role() == role_names[selector["role"]]

    if any(present(selector) for selector in request["absent"]):
        return None
    if not all(present(selector) for selector in request["required"]):
        return None
    names = {role: name for name, role in role_names.items()}
    required = {selector["id"]: selector for selector in request["required"]}
    observed = {}
    for identifier, node in elements.items():
        selector = required.get(identifier)
        text = element_text(node)
        rect = bounds(node)
        if selector and (not text or (selector["require_bounds"] and rect is None)):
            return None
        observed[identifier] = {
            "role": names[node.get_role()],
            "text": text,
            "bounds": None if rect is None else {
                "x": rect.x, "y": rect.y, "width": rect.width, "height": rect.height
            },
        }
        states = node.get_state_set()
        observed[identifier]["enabled"] = states.contains(Atspi.StateType.ENABLED)
        if node.get_role() in (Atspi.Role.CHECK_BOX, Atspi.Role.RADIO_BUTTON):
            if states.contains(Atspi.StateType.INDETERMINATE):
                state = "indeterminate"
            elif states.contains(Atspi.StateType.CHECKED):
                state = "checked"
            else:
                state = "unchecked"
            observed[identifier]["state"] = state
    change = request["text_change"]
    if change is not None and observed.get(change["id"], {}).get("text") in (
        None, change["previous"]
    ):
        return None
    return {"window": window.id, "elements": observed}


def display_windows():
    session = os.environ.get("XDG_SESSION_TYPE")
    if session == "wayland" or (session != "x11" and os.environ.get("WAYLAND_DISPLAY")):
        if not os.environ.get("SWAYSOCK"):
            raise ValueError("A Sway compositor socket is required for Wayland window capture")
        return sway_windows
    if os.environ.get("DISPLAY"):
        return x11_windows
    raise ValueError("Set up an X11 or Wayland display before observing a window")


def select_native_window(windows, pid, window_id):
    candidates = [
        window for window in windows(pid)
        if window.id > 0 and (window_id is None or window.id == window_id)
    ]
    if len(candidates) > 1:
        raise ValueError(f"Process {pid} owns more than one matching native window")
    return candidates[0] if candidates else None


def observe_window(pid, request, window, apply_steps=False):
    accessible = accessible_window(pid)
    if accessible is None:
        return None, f"Window {window.id} has no accessibility window", False
    accessible_title = accessible.get_name()
    if accessible_title != window.title:
        return None, f"Window title {window.title!r} differs from {accessible_title!r}", False
    elements, role_names = named_elements(accessible, request, window)
    if apply_steps:
        perform_steps(request, accessible, elements)
        return None, "Applied the requested input steps", True
    found = observation(request, window, elements, role_names)
    if found is None:
        return None, f"Window {window.id} exposes {describe_elements(elements)}", False
    found["window_bounds"] = {"x": 0, "y": 0, "width": window.width, "height": window.height}
    if not (request["pixels"] or request["capture"]):
        return found, "", False
    if not window.focused:
        return None, f"Window {window.id} is not in the foreground for capture", False
    png = screenshot(window)
    if not matches_pixels(png, request["pixels"]):
        return None, f"Window {window.id} does not match the requested pixels", False
    if request["capture"] and not request["pixels"] and single_color(png):
        return None, f"Window {window.id} has not painted its first frame", False
    if request["capture"]:
        with Image.open(BytesIO(png)) as image:
            if image.format != "PNG":
                raise ValueError("Window capture did not produce a PNG")
            image.verify()
        Path(request["capture"]).write_bytes(png)
    return found, "", False


def named_element(window, identifier):
    matches = []
    pending = list(children(window))
    while pending:
        node = pending.pop()
        pending.extend(children(node))
        if node.get_accessible_id() == identifier:
            matches.append(node)
    if len(matches) > 1:
        raise ValueError(f"More than one accessibility element has identifier {identifier!r}")
    return matches[0] if matches else None


def perform_steps(request, accessible, elements):
    """Apply named input steps before checking the resulting accessibility state."""
    for step in request["steps"]:
        if step["kind"] == "press":
            node = elements.get(step["id"]) or named_element(accessible, step["id"])
            if node is None:
                raise ValueError(f"Input target {step['id']!r} is not a required named element")
            actions = node.get_action_iface()
            if actions is None or not actions.do_action(0):
                raise ValueError(f"Input target {step['id']!r} did not perform its action")
        else:
            raise ValueError(f"Unsupported input step {step['kind']!r}")


def observe(pid, request):
    windows = display_windows()
    Atspi.set_timeout(1000, 1000)
    if Atspi.init() not in (0, 1):
        raise RuntimeError("Cannot connect to the Linux accessibility bus")
    deadline = time.monotonic() + request["timeout_millis"] / 1000
    latest = "The process has no visible window"
    steps_applied = not request["steps"]
    while time.monotonic() < deadline:
        try:
            native = select_native_window(windows, pid, request["window"])
            if native is not None:
                apply_steps = not steps_applied
                found, latest, steps_performed = observe_window(
                    pid, request, native, apply_steps
                )
                if steps_performed:
                    steps_applied = True
                    continue
                if found is not None:
                    return found
        except subprocess.CalledProcessError as error:
            if not steps_applied:
                raise
            latest = f"{error}: {error.stderr.decode(errors='replace').strip()}"
        except (GLib.Error, subprocess.TimeoutExpired) as error:
            if not steps_applied:
                raise
            latest = str(error)
        time.sleep(0.05)
    raise TimeoutError(latest)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("pid", type=int)
    parser.add_argument("request", type=Path)
    args = parser.parse_args()
    try:
        request = json.loads(args.request.read_text(encoding="utf-8"))
        print(json.dumps(observe(args.pid, request)))
    except (OSError, RuntimeError, ValueError) as error:
        print(f"Cannot observe the Linux window: {error}", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
