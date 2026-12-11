FROM ubuntu:24.04 AS model
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates curl \
    && rm -rf /var/lib/apt/lists/*
WORKDIR /model
RUN curl -fsSL --retry 3 -o model.gguf \
    https://huggingface.co/unsloth/SmolLM2-135M-Instruct-GGUF/resolve/9e6855bc4be717fca1ef21360a1db4b29d5c559a/SmolLM2-135M-Instruct-Q4_K_M.gguf \
    && echo 'ed5fa30c487b282ec156c29062f1222e5c20875a944ac98289dbd242e947f747  model.gguf' | sha256sum -c -

FROM ubuntu:24.04
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates libgomp1 libstdc++6 \
    && rm -rf /var/lib/apt/lists/* && mkdir -p /workspace
COPY --chmod=0755 agent_sandbox ai_agentrpc /usr/local/bin/
COPY guest-services.json agent-serve.json MODEL-LICENSE-APACHE MODEL-NOTICE /opt/ewe/
COPY --from=model /model/model.gguf /opt/ewe/model.gguf
ENTRYPOINT ["/usr/local/bin/agent_sandbox", "slave"]
CMD ["--listen", "tcp:0.0.0.0:1024"]
