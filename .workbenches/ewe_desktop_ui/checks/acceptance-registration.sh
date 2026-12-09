# Read the integration test registration from a feature document.
# A feature without any registration can still enter syntax review.
read_acceptance_registration() {
    awk '
        NR == 1 { front = ($0 == "---"); next }
        front && $0 == "---" { closed = 1; exit }
        front && /^acceptance-(source|package|target):/ {
            key = $0
            sub(/:.*/, "", key)
            value = $0
            sub(/^[^:]+:[[:space:]]*/, "", value)
            sub(/[[:space:]]+$/, "", value)
            if (key in fields) invalid = 1
            fields[key] = value
            count++
        }
        END {
            if (!count) exit 0
            source = fields["acceptance-source"]
            package = fields["acceptance-package"]
            target = fields["acceptance-target"]
            if (invalid || !closed ||
                source !~ /^[a-zA-Z0-9_.-]+(\/[a-zA-Z0-9_.-]+)*\.rs$/ ||
                source ~ /(^|\/)\.\.?\// ||
                package !~ /^[a-zA-Z0-9_][a-zA-Z0-9_-]*$/ ||
                target !~ /^[a-zA-Z0-9_][a-zA-Z0-9_-]*$/) {
                print FILENAME ": invalid acceptance source, package, or target registration" > "/dev/stderr"
                exit 1
            }
            printf "%s\t%s\t%s\n", source, package, target
        }
    ' "$1"
}
