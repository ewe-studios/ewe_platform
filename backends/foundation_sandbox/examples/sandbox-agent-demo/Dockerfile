FROM ewestudios/ewe-platform-ci@sha256:bd8be317652fdca5df0deb7b6d4e1c7768b75a2a220dfd9cf2fbce1c0f27e7f7 AS agent-build
WORKDIR /src
COPY . .
RUN --mount=type=cache,id=ewe-agent-demo-sccache,target=/var/cache/ewe-agent-demo-sccache,sharing=locked \
    CARGO_INCREMENTAL=0 RUSTC_WRAPPER=sccache SCCACHE_DIR=/var/cache/ewe-agent-demo-sccache \
    CARGO_PROFILE_UAT_DEBUG=0 CARGO_PROFILE_UAT_STRIP=debuginfo \
    cargo build --locked --profile uat -p foundation_ai_agentrpc \
      --no-default-features --features multi --bin ai_agentrpc --example agent_demo_client && sccache --show-stats

FROM agent-build AS guest-build
RUN --mount=type=cache,id=ewe-agent-demo-sccache,target=/var/cache/ewe-agent-demo-sccache,sharing=locked \
    target="$(uname -m)-unknown-linux-musl" && rustup target add "$target" && \
    CARGO_INCREMENTAL=0 RUSTC_WRAPPER=sccache SCCACHE_DIR=/var/cache/ewe-agent-demo-sccache \
    RUSTFLAGS="-C linker=rust-lld -C link-self-contained=yes" \
      cargo build --locked --profile agent -p foundation_sandbox \
        --target "$target" --no-default-features --features slave-cli --bin ewe_sandbox_slave && \
    cp "target/$target/agent/ewe_sandbox_slave" /guest && sccache --show-stats

FROM scratch AS tools
COPY --from=guest-build /guest /ewe_sandbox_slave

FROM ubuntu:24.04 AS base
RUN apt-get update && \
    DEBIAN_FRONTEND=noninteractive apt-get install -y --no-install-recommends python3 ca-certificates && \
    rm -rf /var/lib/apt/lists/*
COPY --from=agent-build /src/target/uat/ai_agentrpc /opt/agent-demo/ai_agentrpc
COPY --from=agent-build /src/target/uat/examples/agent_demo_client /opt/agent-demo/client
