FROM ewestudios/ewe-platform-ci@sha256:bd8be317652fdca5df0deb7b6d4e1c7768b75a2a220dfd9cf2fbce1c0f27e7f7 AS agent-build
WORKDIR /src
COPY . .
RUN CARGO_PROFILE_UAT_DEBUG=0 CARGO_PROFILE_UAT_STRIP=debuginfo \
    cargo build --locked --profile uat -p foundation_ai_agentrpc \
      --no-default-features --features multi --bin ai_agentrpc --example agent_demo_client

FROM agent-build AS sandbox-build
RUN cargo build --locked --profile agent -p foundation_sandbox \
      --no-default-features --features operator-cli --bin agent_sandbox && \
    cp target/agent/agent_sandbox /operator && \
    target="$(uname -m)-unknown-linux-musl" && rustup target add "$target" && \
    RUSTFLAGS="-C linker=rust-lld -C link-self-contained=yes" \
      cargo build --locked --profile agent -p foundation_sandbox \
        --target "$target" --no-default-features --features cli,guest-services --bin agent_sandbox && \
    cp "target/$target/agent/agent_sandbox" /guest

FROM scratch AS tools
COPY --from=sandbox-build /operator /agent_sandbox
COPY --from=sandbox-build /guest /agent_sandbox-guest

FROM ubuntu:24.04 AS base
RUN apt-get update && \
    DEBIAN_FRONTEND=noninteractive apt-get install -y --no-install-recommends python3 ca-certificates && \
    rm -rf /var/lib/apt/lists/*
COPY --from=agent-build /src/target/uat/ai_agentrpc /opt/agent-demo/ai_agentrpc
COPY --from=agent-build /src/target/uat/examples/agent_demo_client /opt/agent-demo/client
