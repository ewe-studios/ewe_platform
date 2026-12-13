FROM alpine:3.22
COPY --chmod=0755 agent_sandbox /usr/local/bin/agent_sandbox
COPY --chmod=0755 workload /usr/local/bin/workload
RUN mkdir -p /workspace
ENTRYPOINT ["/usr/local/bin/agent_sandbox", "slave", "--listen", "tcp:0.0.0.0:1024"]
