#!/usr/bin/env bash
# Run the TypeScript or JavaScript stack checks for one package.
# Usage: run.sh [package-directory]
set -euo pipefail

dir="${1:-.}"
pm="${PACKAGE_MANAGER:-pnpm}"
cd "$dir"

if [ ! -f package.json ]; then
  echo "no package.json in $dir" >&2
  exit 2
fi

for script in typecheck lint test build; do
  if node -e "const p=require('./package.json'); process.exit(p.scripts && p.scripts['$script'] ? 0 : 1);"; then
    echo "== $pm run $script"
    "$pm" run "$script"
  else
    echo "SKIP: no $script script"
  fi
done
