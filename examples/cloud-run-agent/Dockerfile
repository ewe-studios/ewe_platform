FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates jq && \
    rm -rf /var/lib/apt/lists/*
COPY --chmod=0755 ai_agentrpc /usr/local/bin/ai_agentrpc
COPY --chmod=0755 serve.sh /usr/local/bin/serve-agent
USER 65532:65532
ENTRYPOINT ["/usr/local/bin/serve-agent"]
