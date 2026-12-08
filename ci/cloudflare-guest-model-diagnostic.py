"""Check the declared model through its authenticated guest service route."""
import base64
import io
import json
import os
from struct import pack, unpack
import subprocess
import time
from urllib import request, error

base = os.environ.get("GUEST_URL", "http://127.0.0.1:11024")
token = os.environ["GUEST_TOKEN"]
agent = "/ewe.agent_rpc.v1.AgentService/"
guest_route = "/ewe.sandbox.guest.v1.GuestServiceRoute/Fetch"

def post(path, data, kind="application/json", key=None):
    headers = {"content-type": kind, "connect-protocol-version": "1"}
    if key:
        headers["authorization"] = f"Bearer {key}"
    return request.urlopen(request.Request(base + path, data=data, headers=headers), timeout=130)

def frame(data):
    payload = json.dumps(data).encode()
    return pack(">BI", 0, len(payload)) + payload

def frames(source):
    while header := source.read(5):
        assert len(header) == 5
        flag, size = unpack(">BI", header)
        payload = source.read(size)
        assert len(payload) == size
        item = json.loads(payload)
        if flag == 2:
            yield flag, item
            return
        yield flag, item
    raise RuntimeError("stream has no Connect trailer")

def guest(method, data, mode="application/json", key=token):
    message = {"method":"POST", "path":agent+method,
               "headers":[["content-type",mode],["connect-protocol-version","1"]],
               "body":base64.b64encode(data).decode()}
    with post(guest_route, frame(message), "application/connect+json", key) as response:
        for flag, item in frames(response):
            if flag == 2:
                if "error" in item:
                    raise RuntimeError(item["error"])
            elif "Head" in item:
                if item["Head"]["status"] != 200:
                    raise RuntimeError(item["Head"])
            else:
                yield base64.b64decode(item["Chunk"]["data"])

limits = dict(chunk_bytes=65536, max_exec_sessions=8, output_drain_timeout_ms=2000,
              upload_idle_timeout_ms=60000, input_queue_bytes=262144, input_pipe_bytes=65536,
              max_message_bytes=4194304, event_queue_len=4, max_unpack_entries=50000,
              max_unpack_bytes=268435456, max_unpack_path_bytes=4096)
prepare = dict(root={"source":"Plain","mode":"overlay"}, workdir="/workspace",
               env=[], mounts=[], dns=[], limits=limits)
for attempt in range(15):
    try:
        with post("/ewe.sandbox.slave.v1.SlaveService/Prepare", json.dumps(prepare).encode()) as response:
            print(response.read().decode())
        break
    except error.URLError:
        if attempt == 14:
            raise
        time.sleep(1)
for attempt in range(120):
    try:
        capability = json.loads(b"".join(guest("GetCapabilities", b"{}")))
        break
    except RuntimeError:
        if attempt == 119:
            raise
        time.sleep(1)
assert capability["hostKind"] == "native", capability
assert any(item["kind"] == "MODEL_KIND_GGUF" and item["name"] == "smollm2-135m-instruct"
           for item in capability["models"]), capability
print("native GGUF model", capability["models"])
for method, key, expected in [("GetCapabilities", "wrong", "unauthenticated"),
                              ("Health", token, "not_found")]:
    try:
        list(guest(method, b"{}", key=key))
    except RuntimeError as failure:
        assert expected in str(failure), failure
    else:
        raise RuntimeError("the guest service accepted a disallowed request")
ctn = os.environ["MODEL_DIAGNOSTIC_CONTAINER"]

def direct_chat(data):
    path = agent + "ChatStream"
    raw = (
        f"POST {path} HTTP/1.1\r\nHost: 127.0.0.1:7443\r\n"
        f"Content-Length: {len(data)}\r\nContent-Type: application/connect+json\r\n"
        "Connect-Protocol-Version: 1\r\nConnection: close\r\n\r\n"
    ).encode() + data
    result = subprocess.run(
        ["docker", "exec", "-i", ctn, "/bin/bash", "-c",
         "exec 3<>/dev/tcp/127.0.0.1/7443; cat >&3; cat <&3"],
        input=raw, capture_output=True, timeout=130,
    )
    print("direct loopback", result.returncode, result.stdout[:1800], result.stderr)

for trial, options, prompt in [
        ("original", dict(maxTokens=32), "Say hello in one short sentence."),
        ("greedy", dict(maxTokens=64, temperature=0.0),
         "What is the capital city of France? Reply in a short sentence."),
]:
    create = dict(name=trial, model="smollm2-135m-instruct", **options)
    print(json.loads(b"".join(guest("CreateInstance", json.dumps(create).encode()))))
    data = dict(instance=trial, prompt=prompt)
    try:
        result = b"".join(guest("ChatStream", frame(data), "application/connect+json"))
        print("guest route", list(frames(io.BytesIO(result))))
    except Exception as err:
        print("guest route failure", err)
    direct_chat(frame(data))
