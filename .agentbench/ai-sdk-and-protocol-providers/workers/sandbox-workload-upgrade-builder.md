# sandbox-workload-upgrade-builder

Worktree: .worktrees/ai-sdk-and-protocol-providers

Workbench: ai-sdk-and-protocol-providers

## Assignment

Implement #3084 in foundation_sandbox and foundation_deployment_cloudflare: parse and forward wrangler.toml [vars], support --secret references on ewe_sandbox deploy, and support optional Cloudflare Access protection (--with-cf-access, --access-team, --allow-email) on published workload Worker scripts with tests.

## 1 · completed

Implemented #3084: forward wrangler.toml [vars] as Binding::PlainText, support local --secret references on ewe_sandbox deploy (rejecting CLOUDFLARE_API_TOKEN), and support optional --with-cf-access and --allow-email Cloudflare Access protection and cleanup on published workload Workers.

Evidence: fmt/clippy/git-diff-check exit 0; foundation_deployment_cloudflare 101/101 pass; foundation_sandbox deploy+cli+workload_client 133/133 pass; ewe_sandbox --features operator-cli build exit 0.
