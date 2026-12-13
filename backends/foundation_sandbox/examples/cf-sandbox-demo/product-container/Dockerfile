ARG AGENT_IMAGE
FROM ${AGENT_IMAGE}
COPY agent-serve.json registrar.json ewe-registrar /opt/ewe/
ENTRYPOINT ["/opt/ewe/ewe-registrar", "supervise", "--manifest", "/opt/ewe/registrar.json"]
