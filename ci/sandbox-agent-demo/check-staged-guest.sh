#!/usr/bin/env bash
# Verify package installation after the guest build output changes.
set -euo pipefail

work=$(mktemp -d)
trap 'rm -rf -- "$work"' EXIT
export EWE_GUEST_OUTPUT_FIXTURE="$work/guest-output"

cat > "$work/hook.sh" <<'HOOK'
install() {
    if [[ $# == 4 && $1 == -m && $3 == */agent/agent_sandbox && $4 == */embedded-guest-*/agent_sandbox ]]; then
        local output=$EWE_GUEST_OUTPUT_FIXTURE
        command install -m "$2" "$3" "$output"
        command install -m "$2" "$output" "$4"
        printf '%s\n' 'A later build replaced the shared guest output.' > "$output"
        return
    fi
    command install "$@"
}
HOOK

# The package checks the installed guest against the immutable input.
BASH_ENV="$work/hook.sh" bash ci/package_sandbox.sh local-staged-guest-check
grep -Fx 'A later build replaced the shared guest output.' "$EWE_GUEST_OUTPUT_FIXTURE"
