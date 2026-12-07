#!/usr/bin/env python3
"""Verify that the Worker streams an agent turn from its fake provider."""

import json
import os
import sys
import urllib.error
import urllib.request


def request(base_url, procedure, body, *, stream=False, token=None):
    payload = json.dumps(body).encode()
    if stream:
        payload = b"\0" + len(payload).to_bytes(4, "big") + payload
    path = "/ewe.agent_rpc.v1.AgentService/" + procedure
    headers = {
        "Authorization": "Bearer " + (token or os.environ["EWE_SANDBOX_WORKER_TOKEN"]),
        "Connect-Protocol-Version": "1",
        "Content-Type": "application/connect+json" if stream else "application/json",
    }
    return urllib.request.urlopen(
        urllib.request.Request(base_url + path, payload, headers), timeout=60
    )


def turn_frames(response):
    while header := response.read(5):
        assert len(header) == 5
        length = int.from_bytes(header[1:], "big")
        body = response.read(length)
        assert len(body) == length
        yield header[0], json.loads(body)


def check(base_url):
    try:
        request(base_url, "GetCapabilities", {}, token="bad-token")
    except urllib.error.HTTPError as error:
        assert error.code == 401
    else:
        raise AssertionError("GetCapabilities accepted an invalid token")

    with request(base_url, "GetCapabilities", {}) as response:
        capabilities = json.load(response)
    assert capabilities["hostKind"] == "worker-do"
    assert [model["name"] for model in capabilities["models"]] == ["fake"]

    with request(base_url, "CreateInstance", {"name": "local", "model": "fake"}) as response:
        assert json.load(response)["name"] == "local"

    text = []
    complete = False
    with request(base_url, "ChatStream", {"instance": "local", "prompt": "hello"}, stream=True) as response:
        for flags, frame in turn_frames(response):
            if flags == 2:
                assert "error" not in frame, frame
                complete = True
            else:
                text.append(json.dumps(frame))
    assert complete
    assert any("hello from the fake model server" in frame for frame in text)

    with request(base_url, "DestroyInstance", {"name": "local"}) as response:
        assert response.status == 200


if __name__ == "__main__":
    check(sys.argv[1])
