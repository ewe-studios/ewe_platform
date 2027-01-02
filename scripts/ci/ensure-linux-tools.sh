#!/usr/bin/env bash
# Ensure required Linux build tools exist on the runner.
# This script is idempotent and skips apt-get when all tools are present.
set -euo pipefail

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

if [[ "${#missing_packages[@]}" -eq 0 ]]; then
  exit 0
fi

sudo -n apt-get update -qq && sudo -n env DEBIAN_FRONTEND=noninteractive apt-get install -y -qq "${missing_packages[@]}"
