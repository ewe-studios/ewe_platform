#!/usr/bin/env bash
# Check registry and credential selection with synthetic values.
# See ../../../docs/guides/cloudflare/how-to-deploy-worker-to-project.md#check-the-four-source-formats-on-two-projects.
set -euo pipefail

script_dir=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
worktree=$(cd "$script_dir/../../../../.." && pwd -P)
mkdir -p "$worktree/.tmp"
scratch=$(mktemp -d "$worktree/.tmp/named-workload-registries.XXXXXXXX")
trap 'rm -rf -- "$scratch"' EXIT

export EWE_NAMED_HOST_A=first-proof EWE_NAMED_HOST_B=second-proof
export EWE_NAMED_REGISTRY_A="$scratch/first" EWE_NAMED_REGISTRY_B="$scratch/second"
export EWE_NAMED_WORKLOAD_FIXTURES="$scratch/fixtures"
export EWE_SANDBOX_BIN="$scratch/operator"
export EWE_NAMED_PROVIDER_TOKEN_A=fixture-a CLOUDFLARE_API_TOKEN=fixture-default
unset EWE_NAMED_PROVIDER_TOKEN_B
mkdir "$EWE_NAMED_REGISTRY_A" "$EWE_NAMED_REGISTRY_B"
EWE_NAMED_REGISTRY_A=$(cd "$EWE_NAMED_REGISTRY_A" && pwd -P)
EWE_NAMED_REGISTRY_B=$(cd "$EWE_NAMED_REGISTRY_B" && pwd -P)
for profile in a b; do
    for format in python js js-wasm rust; do
        dir="$EWE_NAMED_WORKLOAD_FIXTURES/$profile/$format"
        mkdir -p "$dir"
        printf 'FROM test:%s\n' "$format" > "$dir/Sandboxfile"
        printf '%s-%s\n' "$profile" "$format" > "$dir/expected.txt"
    done
done

cat > "$EWE_SANDBOX_BIN" <<'MOCK'
#!/usr/bin/env bash
set -euo pipefail
command=$1
shift
fetch=0
if [[ "${1:-}" == fetch ]]; then
    fetch=1
    shift
fi
[[ "$1" == --host ]]
host=$2
shift 2
case "$host" in
    first-proof)
        expected_registry=$EWE_NAMED_REGISTRY_A
        expected_token=fixture-a
        ;;
    second-proof)
        expected_registry=$EWE_NAMED_REGISTRY_B
        expected_token=${FIXTURE_TOKEN_B:-fixture-default}
        ;;
    *) exit 2 ;;
esac
[[ "$EWE_SANDBOX_REGISTRY_DIR" == "$expected_registry" ]]
[[ "$CLOUDFLARE_API_TOKEN" == "$expected_token" ]]
[[ -z ${EWE_NAMED_PROVIDER_TOKEN_A:-}${EWE_NAMED_PROVIDER_TOKEN_B:-} ]]
state="$expected_registry/state"
printf '%s %s\n' "$command" "$host" >> "$expected_registry/trace"

case "$command" in
    list)
        if [[ "${FAIL_FINAL_LIST:-0}" == 1 && "$host" == first-proof ]]; then
            lists=$(grep -c '^list ' "$expected_registry/trace")
            if [[ "$lists" == 6 ]]; then exit 18; fi
        fi
        if [[ -f "$state" ]]; then head -n 1 "$state"; fi
        ;;
    stop)
        [[ "$1" == --name ]]
        if [[ -f "$state" ]]; then
            [[ "$(head -n 1 "$state")" == "$2" ]]
            rm "$state"
        fi
        ;;
    deploy)
        [[ "$1" == --name ]]
        name=$2
        shift 2
        if (( fetch )); then
            [[ "$(head -n 1 "$state")" == "$name" ]]
            tail -n +2 "$state"
        elif [[ "${FAIL_SECOND:-0}" == 1 && "$host" == second-proof ]]; then
            exit 17
        else
            printf '%s\n' "$name" > "$state"
            cat "$1/expected.txt" >> "$state"
            printf '%s\n' "$name"
        fi
        ;;
    *) exit 2 ;;
esac
MOCK
chmod +x "$EWE_SANDBOX_BIN"

output=$(bash "$script_dir/named-workload-formats.sh")
for format in python js js-wasm rust; do
    grep -Fxq "$format: both replies verified and both workloads removed" <<< "$output"
done
for registry in "$EWE_NAMED_REGISTRY_A" "$EWE_NAMED_REGISTRY_B"; do
    [[ ! -e "$registry/state" ]]
    [[ "$(grep -c '^stop ' "$registry/trace")" == 4 ]]
done

if FAIL_SECOND=1 EWE_NAMED_PROVIDER_TOKEN_B=fixture-b FIXTURE_TOKEN_B=fixture-b bash "$script_dir/named-workload-formats.sh"; then
    printf '%s\n' 'Expected the second deployment to fail.' >&2
    exit 1
fi
for registry in "$EWE_NAMED_REGISTRY_A" "$EWE_NAMED_REGISTRY_B"; do
    [[ ! -e "$registry/state" ]]
    [[ "$(grep -c '^stop ' "$registry/trace")" == 5 ]]
done

for registry in "$EWE_NAMED_REGISTRY_A" "$EWE_NAMED_REGISTRY_B"; do
    : > "$registry/trace"
done
if FAIL_FINAL_LIST=1 bash "$script_dir/named-workload-formats.sh" > "$scratch/final-list.log"; then
    printf '%s\n' 'Expected the final list failure to fail the check.' >&2
    exit 1
fi
grep -Fxq 'rust: both replies verified and both workloads removed' "$scratch/final-list.log"
for registry in "$EWE_NAMED_REGISTRY_A" "$EWE_NAMED_REGISTRY_B"; do
    [[ ! -e "$registry/state" ]]
    [[ "$(grep -c '^list ' "$registry/trace")" == 6 ]]
done

ln -s "$EWE_NAMED_REGISTRY_A" "$scratch/duplicate"
if EWE_NAMED_REGISTRY_B="$scratch/duplicate" bash "$script_dir/named-workload-formats.sh"; then
    printf '%s\n' 'Expected the shared registry to be rejected.' >&2
    exit 1
fi

printf '%s\n' 'Separate workload registries, credential selection, and cleanup pass.'
