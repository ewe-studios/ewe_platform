#!/usr/bin/env bash
# Ensure required Linux build tools exist on the runner.
# This script is idempotent and skips apt-get when all tools are present.
set -euo pipefail

install_desktop=0
for arg in "$@"; do
  case "$arg" in
    --desktop)
      install_desktop=1
      ;;
    *)
      printf 'Unknown argument: %s\n' "$arg" >&2
      exit 1
      ;;
  esac
done

add_cargo_bin_to_path() {
  local cargo_bin="$HOME/.cargo/bin"
  if [[ -d "$cargo_bin" ]]; then
    case ":$PATH:" in
      *":$cargo_bin:"*) ;;
      *) export PATH="$cargo_bin:$PATH" ;;
    esac
    if [[ -n "${GITHUB_PATH:-}" ]]; then
      printf '%s\n' "$cargo_bin" >> "$GITHUB_PATH"
    fi
  fi
}

add_cargo_bin_to_path

if ! command -v rustup >/dev/null 2>&1; then
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --profile minimal
  add_cargo_bin_to_path
fi

missing_packages=()

check_tool() {
  local bin="$1"
  local pkg="$2"
  if ! command -v "$bin" >/dev/null 2>&1; then
    missing_packages+=("$pkg")
  fi
}

check_tool clang clang
check_tool ld.lld lld
check_tool protoc protobuf-compiler
check_tool cmake cmake
check_tool pkg-config pkg-config
check_tool musl-gcc musl-tools

if command -v docker >/dev/null 2>&1; then
  if ! docker compose version >/dev/null 2>&1; then
    missing_packages+=(docker-compose-v2)
  fi
fi

if [[ "${#missing_packages[@]}" -gt 0 ]]; then
  sudo -n apt-get update -qq && sudo -n env DEBIAN_FRONTEND=noninteractive apt-get install -y -qq "${missing_packages[@]}"
fi

if [[ "$install_desktop" -eq 0 ]]; then
  exit 0
fi

desktop_tools_present() {
  pkg-config --exists fontconfig alsa glib-2.0 vulkan wayland-client xcb xkbcommon-x11 || return 1
  local tool
  for tool in grim openbox sway xdotool Xvfb wtype xauth; do
    command -v "$tool" >/dev/null 2>&1 || return 1
  done
}

if desktop_tools_present; then
  exit 0
fi

sudo -n apt-get update && sudo -n env DEBIAN_FRONTEND=noninteractive apt-get install -y --no-install-recommends \
  at-spi2-core \
  dbus-x11 \
  fonts-dejavu-core \
  gir1.2-atspi-2.0 \
  grim \
  imagemagick \
  libasound2-dev \
  libclang-dev \
  libfontconfig-dev \
  libglib2.0-bin \
  libglib2.0-dev \
  libssl-dev \
  libudev-dev \
  libva-dev \
  libvulkan-dev \
  libwayland-dev \
  libx11-xcb-dev \
  libxcb1-dev \
  libxcb-cursor-dev \
  libxcb-randr0-dev \
  libxcb-shape0-dev \
  libxcb-xfixes0-dev \
  libxkbcommon-x11-dev \
  mesa-vulkan-drivers \
  openbox \
  python3-gi \
  python3-pil \
  sway \
  wtype \
  x11-utils \
  xauth \
  xdotool \
  xvfb
