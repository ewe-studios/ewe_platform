FROM alpine:3.22
COPY agent_sandbox /usr/local/bin/agent_sandbox
RUN mkdir -p /workspace
CMD ["/usr/local/bin/agent_sandbox", "slave", "--listen", "tcp:0.0.0.0:1024"]
