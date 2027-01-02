#!/usr/bin/env bash
# Run a command in an isolated Linux display session.
set -euo pipefail

session=${1:?Select x11 or wayland}
shift
case "$session" in
  x11|wayland) ;;
  *) echo "Unknown display session: $session" >&2; exit 2 ;;
esac
if (( $# == 0 )); then
  echo 'Pass the command to run in the desktop session.' >&2
  exit 2
fi

export XDG_SESSION_TYPE="$session"
export LIBGL_ALWAYS_SOFTWARE=1
for driver in /usr/share/vulkan/icd.d/lvp_icd*.json; do
  if [[ -f "$driver" ]]; then
    export VK_DRIVER_FILES="$driver"
    break
  fi
done

unset EWE_EXPLORER_ISOLATED_DISPLAY
if [[ $1 != --inside-session ]]; then
  # Isolate XDG_RUNTIME_DIR per run so runners do not share Desktop Bus (D-Bus) state.
  XDG_RUNTIME_DIR=$(mktemp -d "${RUNNER_TEMP:-/tmp}/ewe-xdg-XXXXXX")
  cleanup_xdg_runtime_dir() {
    if [[ -n "${XDG_RUNTIME_DIR:-}" ]]; then
      rm -rf -- "$XDG_RUNTIME_DIR"
    fi
  }
  trap cleanup_xdg_runtime_dir EXIT
  chmod 700 "$XDG_RUNTIME_DIR"
  export XDG_RUNTIME_DIR

  if [[ "$session" == x11 ]]; then
    unset WAYLAND_DISPLAY SWAYSOCK
    dbus-run-session -- xvfb-run -a -s '-screen 0 1280x960x24' bash "$0" "$session" --inside-session "$@"
    exit $?
  fi

  unset DISPLAY WAYLAND_DISPLAY SWAYSOCK
  dbus-run-session -- bash "$0" "$session" --inside-session "$@"
  exit $?
fi
shift

# Enable the accessibility bus before the desktop application starts.
gdbus call --session --dest org.a11y.Bus --object-path /org/a11y/bus \
  --method org.freedesktop.DBus.Properties.Set org.a11y.Status IsEnabled '<true>'

deadline=$((SECONDS + ${EWE_DESKTOP_SESSION_TIMEOUT_SECONDS:-30}))
if [[ "$session" == x11 ]]; then
  openbox --sm-disable &
  desktop_session_pid=$!
  stop_x11() {
    kill "$desktop_session_pid" 2>/dev/null || true
    wait "$desktop_session_pid" 2>/dev/null || true
  }
  trap stop_x11 EXIT
  while ! xprop -root _NET_SUPPORTING_WM_CHECK | grep -q 'window id # 0x[1-9a-f]'; do
    if (( SECONDS >= deadline )); then
      echo 'The X11 window manager did not register.' >&2
      exit 1
    fi
    sleep 1
  done
else
  export WLR_BACKENDS=headless WLR_RENDERER=pixman WLR_HEADLESS_OUTPUTS=1 WLR_LIBINPUT_NO_DEVICES=1
  printf 'xwayland disable\noutput HEADLESS-1 resolution 1280x960\ndefault_border pixel 1\n' > "$XDG_RUNTIME_DIR/sway.conf"
  sway -c "$XDG_RUNTIME_DIR/sway.conf" &
  desktop_session_pid=$!
  stop_wayland() {
    kill "$desktop_session_pid" 2>/dev/null || true
    wait "$desktop_session_pid" 2>/dev/null || true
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

export EWE_EXPLORER_DESKTOP_MODE="${EWE_EXPLORER_DESKTOP_MODE:-all}"
EWE_EXPLORER_ISOLATED_DISPLAY=1 "$@"
