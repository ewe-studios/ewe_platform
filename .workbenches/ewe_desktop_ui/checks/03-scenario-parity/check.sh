#!/usr/bin/env bash
set -euo pipefail

story=${1:-}
if [[ $# -ne 1 || ! -d "$story" ]]; then
    echo "Usage: check.sh <story directory>" >&2
    exit 2
fi

check_dir=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)
repo=$(git -C "$check_dir" rev-parse --show-toplevel)
source "$check_dir/../acceptance-registration.sh"
export LC_ALL=C
if [[ ! -d "$story/features" ]]; then
    echo "$story: no feature documents" >&2
    exit 1
fi
feature_paths=$(find "$story/features" -type f -name '*.md' | sort)
if [[ -z "$feature_paths" ]]; then
    echo "$story: no feature documents" >&2
    exit 1
fi

read_mappings() {
    awk '
        BEGIN {
            split(ENVIRON["EWE_ACCEPTANCE_HOSTS"], hosts, ",")
            for (index_host in hosts) allowed[hosts[index_host]] = 1
            filter_hosts = (ENVIRON["EWE_ACCEPTANCE_HOSTS"] != "")
        }

        function trim(value) {
            sub(/^[[:space:]]+/, "", value)
            sub(/[[:space:]]+$/, "", value)
            return value
        }

        function reject(message) {
            print FILENAME ": " message > "/dev/stderr"
            bad = 1
        }

        function register_scenario(title) {
            if (title in scenarios) reject("duplicate scenario or outline example: " title)
            scenarios[title] = 1
            scenario_count++
        }

        function finish_examples() {
            if (examples && !example_count) {
                reject("Examples has no data rows: " scenario)
            }
            examples = 0
            width = 0
            example_count = 0
        }

        function finish_scenario() {
            finish_examples()
            if (scenario != "" && !step) {
                reject("scenario has no steps: " scenario)
            }
            if (outline && !outline_rows) {
                reject("outline has no example rows: " scenario)
            }
            scenario = ""
            step = 0
            outline = 0
            outline_rows = 0
        }

        function read_example(row,    cells, count, index_cell, value, key) {
            count = split(row, cells, "|") - 2
            if (count < 1 || cells[count + 2] != "") {
                reject("invalid Examples table row: " row)
                return
            }
            if (!width) {
                width = count
                return
            }
            if (count != width) {
                reject("Examples row has the wrong number of columns: " row)
                return
            }
            for (index_cell = 2; index_cell <= count + 1; index_cell++) {
                value = trim(cells[index_cell])
                key = key (index_cell == 2 ? "" : ", ") value
            }
            register_scenario(scenario " [" key "]")
            example_count++
            outline_rows++
        }

        excerpt && trim($0) == excerpt { excerpt = ""; next }
        excerpt { next }

        /^## Executable specification[[:space:]]*$/ { executable = 1; next }
        /^##[[:space:]]/ { executable = 0 }

        executable && /^[[:space:]]*(```|~~~)/ {
            excerpt = substr(trim($0), 1, 3)
            if (trim($0) != excerpt "rust") {
                reject("unsupported code block in executable specification; use a Rust excerpt")
            }
            next
        }

        executable && /^[[:space:]]*\|/ {
            if (split($0, columns, "|") != 4 || trim(columns[4]) != "") {
                reject("expected two columns in the scenario table")
                next
            }
            title = trim(columns[2])
            test = trim(columns[3])
            if (title == "Scenario" && test == "Rust test") {
                header++
                next
            }
            if (title ~ /^:?-+:?$/ && test ~ /^:?-+:?$/) next
            if (title == "" || test !~ /^`[a-zA-Z_][a-zA-Z_0-9]*(::[a-zA-Z_][a-zA-Z_0-9]*)+`$/) {
                reject("invalid scenario or Rust test name: " $0)
                next
            }
            name = substr(test, 2, length(test) - 2)
            module = name
            sub(/::.*/, "", module)
            if (filter_hosts && !(module in allowed)) next
            if (title in mappings) mappings[title] = mappings[title] "\n" name
            else mappings[title] = name
            next
        }

        /^[[:space:]]*(```|~~~)gherkin[[:space:]]*$/ {
            fence = substr(trim($0), 1, 3)
            next
        }

        fence && trim($0) == fence { finish_scenario(); fence = ""; next }

        fence && /^[[:space:]]*(Rule|Background):/ { finish_scenario(); next }

        fence && /^[[:space:]]*Scenario( Outline)?:/ {
            finish_scenario()
            outline = ($0 ~ /^[[:space:]]*Scenario Outline:/)
            scenario = $0
            sub(/^[[:space:]]*Scenario( Outline)?:/, "", scenario)
            scenario = trim(scenario)
            if (scenario == "") reject("scenario has no title")
            if (!outline) register_scenario(scenario)
            next
        }

        fence && /^[[:space:]]*Examples:/ {
            if (!outline) {
                reject("Examples requires a scenario outline")
                next
            }
            finish_examples()
            examples = 1
            next
        }

        fence && examples && /^[[:space:]]*\|/ { read_example(trim($0)); next }

        fence && scenario != "" && /^[[:space:]]*(Given|When|Then|And|But|\*)[[:space:]]+[^[:space:]]/ { step = 1 }

        END {
            if (fence) reject("unclosed Gherkin fence")
            if (excerpt) reject("unclosed excerpt fence")
            if (!scenario_count) reject("no Gherkin scenarios")
            if (header != 1) reject("expected one Scenario and Rust test table")
            for (title in scenarios) {
                if (!(title in mappings)) reject("scenario has no Rust test: " title)
            }
            for (title in mappings) {
                if (!(title in scenarios)) reject("Rust test has no scenario: " title)
            }
            if (bad) exit 1
            for (title in mappings) print mappings[title]
        }
    ' "$1"
}

verify_target() (
    local source=$1 package=$2 target=$3 expected=$4

    cd -- "$repo"
    if [[ ! -f "$source" || -L "$source" ]]; then
        echo "$source: acceptance source is missing or is a symbolic link" >&2
        return 1
    fi

    local required_features
    if ! required_features=$(cargo metadata --locked --no-deps --format-version 1 |
        jq -er --arg package "$package" --arg target "$target" --arg source "$repo/$source" '
            [.packages[] | select(.name == $package) | .targets[] |
             select(.name == $target and .kind == ["test"] and .src_path == $source)] |
            if length == 1 then (.[0]["required-features"] // [] | join(",")) else error("missing test target") end
        '); then
        echo "$source: Cargo must register this source as test target $package/$target" >&2
        return 1
    fi

    local -a scenario_sources=("$source")
    local included include_path
    while IFS= read -r included; do
        include_path="$(dirname -- "$source")/$included"
        if [[ ! -f "$include_path" || -L "$include_path" ]]; then
            echo "$include_path: included scenario source is missing or is a symbolic link" >&2
            return 1
        fi
        scenario_sources+=("$include_path")
    done < <(sed -nE 's/^[[:space:]]*include!\("([[:alnum:]_.-]+\.rs)"\);[[:space:]]*$/\1/p' "$source")

    EXPECTED_RUST_TESTS="$expected" awk '
        BEGIN {
            split(ENVIRON["EXPECTED_RUST_TESTS"], names, "\n")
            for (index_name in names) {
                name = names[index_name]
                sub(/^.*::/, "", name)
                required[name]++
            }
        }

        /^[[:space:]]*#\[specification\(tests[[:space:]]*=/ { specifications++ }
        /^[[:space:]]*#\[scenario\][[:space:]]*$/ { scenario = 1; next }

        scenario && /^[[:space:]]*#\[(tokio|valtron)::test\][[:space:]]*$/ { next }

        scenario {
            if ($0 ~ /^[[:space:]]*(pub[[:space:]]+)?(async[[:space:]]+)?fn[[:space:]]+/) {
                name = $0
                sub(/^[[:space:]]*(pub[[:space:]]+)?(async[[:space:]]+)?fn[[:space:]]+/, "", name)
                sub(/[[:space:]]*\(.*/, "", name)
                defined[name]++
            }
            scenario = 0
        }

        END {
            if (!specifications) {
                print FILENAME ": missing #[specification(tests = ...)]" > "/dev/stderr"
                bad = 1
            }
            for (name in required) {
                if (defined[name] < 1) {
                    print FILENAME ": expected one #[scenario] method for " name > "/dev/stderr"
                    bad = 1
                }
            }
            for (name in defined) {
                if (!(name in required)) {
                    print FILENAME ": Rust scenario method has no mapping: " name > "/dev/stderr"
                    bad = 1
                }
            }
            exit bad
        }
    ' "${scenario_sources[@]}"

    local -a test_command=(cargo test --locked -p "$package" --profile uat --test "$target")
    if [[ -n "$required_features" ]]; then
        test_command+=(--features "$required_features")
    fi
    local -a test_filters=()
    if [[ -n "${EWE_ACCEPTANCE_HOSTS:-}" ]]; then
        local host wanted found
        local -a requested
        IFS=',' read -r -a requested <<< "$EWE_ACCEPTANCE_HOSTS"
        for host in desktop web ios android; do
            found=0
            for wanted in "${requested[@]}"; do
                [[ $host == "$wanted" ]] && found=1
            done
            [[ $found -eq 0 ]] && test_filters+=(--skip "${host}::")
        done
    fi
    if ! output=$("${test_command[@]}" -- \
        --test-threads=1 --format pretty --color never ${test_filters[@]+"${test_filters[@]}"}); then
        printf '%s\n' "$output"
        echo "The acceptance test target $package/$target failed" >&2
        exit 1
    fi
    printf '%s\n' "$output"

    EXPECTED_RUST_TESTS="$expected" awk '
        BEGIN {
            count = split(ENVIRON["EXPECTED_RUST_TESTS"], names, "\n")
            for (index_name in names) required[names[index_name]] = 1
        }

        /^test [^[:space:]]+ \.\.\. ok$/ {
            if (!($2 in required) || passed[$2]++) {
                print "Unexpected successful Rust test: " $2 > "/dev/stderr"
                bad = 1
            }
        }

        /^test result:/ {
            summaries++
            filtered = ENVIRON["EWE_ACCEPTANCE_HOSTS"] == "" ? "0" : "[0-9]+"
            summary = "^test result: ok\\. " count " passed; 0 failed; 0 ignored; 0 measured; " filtered " filtered out(;|$)"
            if ($0 !~ summary) {
                print "Expected " count " Rust tests to pass with no failures, ignored tests, or filters" > "/dev/stderr"
                bad = 1
            }
        }

        END {
            for (name in required) {
                if (!(name in passed)) {
                    print "Mapped Rust test did not pass: " name > "/dev/stderr"
                    bad = 1
                }
            }
            if (summaries != 1) {
                print "Expected one Rust test result summary" > "/dev/stderr"
                bad = 1
            }
            exit bad
        }
    ' <<< "$output"

)

feature_count=0
while IFS= read -r feature; do
    registration=$(read_acceptance_registration "$feature")
    if [[ -z "$registration" ]]; then
        echo "$feature: missing acceptance source, package, and target registration" >&2
        exit 1
    fi

    IFS=$'\t' read -r source package target <<< "$registration"
    expected=$(read_mappings "$feature")
    if [[ $(printf '%s\n' "$expected" | sort | uniq -d) ]]; then
        echo "$feature: a Rust test maps to more than one scenario" >&2
        exit 1
    fi

    verify_target "$source" "$package" "$target" "$expected"
    feature_count=$((feature_count + 1))
done <<< "$feature_paths"

echo "Verified $feature_count feature document(s) against their Rust acceptance tests"
