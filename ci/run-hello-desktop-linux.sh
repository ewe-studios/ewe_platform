#!/usr/bin/env bash
# Run the registered desktop cases in an isolated Linux display session.
set -euo pipefail

session=${1:?Select x11 or wayland}
case "$session" in
  x11|wayland) ;;
  *) echo "Unknown display session: $session" >&2; exit 2 ;;
esac

capture_dir="$(pwd -P)/.artefacts/hello/ci/$session"
mkdir -p "$capture_dir"
export XDG_SESSION_TYPE="$session"
export EWE_DESKTOP_HELLO_SCREENSHOT="$capture_dir/hello-desktop.png"
export EWE_HELLO_SERVER_CAPTURES="$capture_dir"
export LIBGL_ALWAYS_SOFTWARE=1
for driver in /usr/share/vulkan/icd.d/lvp_icd*.json; do
  if [[ -f "$driver" ]]; then
    export VK_DRIVER_FILES="$driver"
    break
  fi
done

if [[ ${2:-} != observe ]]; then
  if [[ "$session" == x11 ]]; then
    unset WAYLAND_DISPLAY SWAYSOCK
    exec dbus-run-session -- xvfb-run -a -s '-screen 0 1280x960x24' bash "$0" "$session" observe
  fi

  unset DISPLAY WAYLAND_DISPLAY SWAYSOCK
  exec dbus-run-session -- bash "$0" "$session" observe
fi

# Enable the accessibility bus before the desktop application starts.
gdbus call --session --dest org.a11y.Bus --object-path /org/a11y/bus \
  --method org.freedesktop.DBus.Properties.Set org.a11y.Status IsEnabled '<true>'

deadline=$((SECONDS + ${EWE_DESKTOP_SESSION_TIMEOUT_SECONDS:-30}))
if [[ "$session" == x11 ]]; then
  openbox --sm-disable > "$capture_dir/session.log" 2>&1 &
  desktop_session_pid=$!
  trap 'kill "$desktop_session_pid" 2>/dev/null || true' EXIT
  while ! xprop -root _NET_SUPPORTING_WM_CHECK | grep -q 'window id # 0x[1-9a-f]'; do
    if (( SECONDS >= deadline )); then
      echo 'The X11 window manager did not register.' >&2
      exit 1
    fi
    sleep 1
  done
else
  export XDG_RUNTIME_DIR
  XDG_RUNTIME_DIR=$(mktemp -d "${RUNNER_TEMP:-$capture_dir}/hello-wayland.XXXXXX")
  export WLR_BACKENDS=headless WLR_RENDERER=pixman WLR_HEADLESS_OUTPUTS=1 WLR_LIBINPUT_NO_DEVICES=1
  printf 'xwayland disable\noutput HEADLESS-1 resolution 1280x960\ndefault_border pixel 1\n' > "$XDG_RUNTIME_DIR/sway.conf"
  sway -c "$XDG_RUNTIME_DIR/sway.conf" > "$capture_dir/session.log" 2>&1 &
  desktop_session_pid=$!
  stop_wayland() {
    kill "$desktop_session_pid" 2>/dev/null || true
    wait "$desktop_session_pid" 2>/dev/null || true
    rm -rf -- "$XDG_RUNTIME_DIR"
  }
  trap stop_wayland EXIT
  while true; do
    ipc_sockets=("$XDG_RUNTIME_DIR"/sway-ipc.*.sock)
    display_sockets=("$XDG_RUNTIME_DIR"/wayland-[0-9]*)
    if [[ -S ${ipc_sockets[0]} && -S ${display_sockets[0]} ]]; then
      export SWAYSOCK=${ipc_sockets[0]}
      export WAYLAND_DISPLAY=${display_sockets[0]##*/}
      break
    fi
    if (( SECONDS >= deadline )); then
      echo 'The Wayland compositor did not publish both sockets.' >&2
      exit 1
    fi
    sleep 1
  done
fi

cargo test --locked --profile "${CI_PROFILE:-uat}" -p foundation_ui_native \
  --features desktop-test,hello-server --test hello_spec -- --test-threads=1 desktop \
  2>&1 | tee "$capture_dir/test.log"
grep -Fxq 'running 2 tests' "$capture_dir/test.log"
for capture in hello-desktop server-desktop-splash server-desktop-initial server-desktop-updated; do
  test -s "$capture_dir/$capture.png"
done
