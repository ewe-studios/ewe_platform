#!/usr/bin/env bash
set -euo pipefail

story=${1:-}
if [[ $# -ne 1 || ! -d "$story/features" ]]; then
    echo "Usage: check.sh <story directory with a features directory>" >&2
    exit 2
fi

export LC_ALL=C
feature_paths=$(find "$story/features" -type f -name '*.md' | sort)
if [[ -z "$feature_paths" ]]; then
    echo "$story: no feature documents" >&2
    exit 1
fi

read_mappings() {
    awk '
        function trim(value) {
            sub(/^[[:space:]]+/, "", value)
            sub(/[[:space:]]+$/, "", value)
            return value
        }

        function reject(message) {
            print FILENAME ": " message > "/dev/stderr"
            bad = 1
        }

        function finish_scenario() {
            if (scenario != "" && !step) {
                reject("scenario has no steps: " scenario)
            }
            scenario = ""
            step = 0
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
            if (title in mappings) reject("duplicate mapping for: " title)
            mappings[title] = substr(test, 2, length(test) - 2)
            next
        }

        /^[[:space:]]*(```|~~~)gherkin[[:space:]]*$/ {
            fence = substr(trim($0), 1, 3)
            next
        }

        fence && trim($0) == fence { finish_scenario(); fence = ""; next }

        fence && /^[[:space:]]*Scenario Outline:/ {
            reject("scenario outlines need explicit test mappings for each example")
            next
        }

        fence && /^[[:space:]]*Scenario:/ {
            finish_scenario()
            scenario = $0
            sub(/^[[:space:]]*Scenario:/, "", scenario)
            scenario = trim(scenario)
            if (scenario == "") reject("scenario has no title")
            if (scenario in scenarios) reject("duplicate scenario: " scenario)
            scenarios[scenario] = 1
            scenario_count++
            next
        }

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

expected=""
feature_count=0
while IFS= read -r feature; do
    names=$(read_mappings "$feature")
    expected="${expected:+$expected$'\n'}$names"
    feature_count=$((feature_count + 1))
done <<< "$feature_paths"

if [[ $(printf '%s\n' "$expected" | sort | uniq -d) ]]; then
    echo "A Rust test maps to more than one scenario" >&2
    exit 1
fi

repo=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/../../../.." && pwd)
cd -- "$repo"
source=examples/ui_todo/tests/gpui_rendering.rs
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
            if (defined[name] != 1 || required[name] != 1) {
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
' "$source"

if ! output=$(cargo test --locked -p ui_todo --profile uat --test gpui_rendering -- \
    --test-threads=1 --format pretty --color never); then
    printf '%s\n' "$output"
    echo "The GPUI acceptance test target failed" >&2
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
        summary = "^test result: ok\\. " count " passed; 0 failed; 0 ignored; 0 measured; 0 filtered out(;|$)"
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

echo "Verified $feature_count feature document(s) against the GPUI acceptance tests"
