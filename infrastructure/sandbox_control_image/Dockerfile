# The control plane in a container (spec 77 feature 10, section 6.8).
#
# Build the programs first, then copy them into this directory (see README.md):
#   agent_sandbox
#   agent_sandbox-x86_64 and agent_sandbox-aarch64
FROM debian:stable-slim

COPY agent_sandbox /usr/local/bin/agent_sandbox
COPY agent_sandbox-x86_64 agent_sandbox-aarch64 /usr/local/bin/

# The control plane and the daemon must see the same run directory path.
ENV EWE_SANDBOX_STATE_DIR=/var/run/ewe-sbx

ENTRYPOINT ["/usr/local/bin/agent_sandbox", "serve", "--listen", "tcp:0.0.0.0:7070", "--token-file", "/run/secrets/sandbox_token"]
