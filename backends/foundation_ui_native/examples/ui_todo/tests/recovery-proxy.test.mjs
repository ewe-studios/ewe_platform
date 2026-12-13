// Check the recovery proxy against an isolated loopback fixture.
import assert from "node:assert/strict";
import {spawn} from "node:child_process";
import {once} from "node:events";
import http from "node:http";
import {createInterface} from "node:readline";
import {test} from "node:test";
import {fileURLToPath} from "node:url";

if (process.env.EWE_TODO_PROXY_TEST_FIXTURE === "1") {
  const fixture = http.createServer(async (request, response) => {
    const chunks = [];
    for await (const chunk of request) chunks.push(chunk);
    response.end(JSON.stringify({
      target: request.url,
      host: request.headers.host,
      body: Buffer.concat(chunks).toString(),
    }));
  });
  fixture.listen(0, "127.0.0.1");
  await once(fixture, "listening");
  console.log(`Open http://127.0.0.1:${fixture.address().port}/`);
} else {
  test("forward to the local fixture only", {timeout: 10_000}, async () => {
    const proxyFile = fileURLToPath(new URL("./recovery-proxy.mjs", import.meta.url));
    const fixtureFile = fileURLToPath(import.meta.url);
    const proxy = spawn(process.execPath, [proxyFile, "0", fixtureFile], {
      env: {...process.env, EWE_TODO_REPLAY_BIN: process.execPath, EWE_TODO_PROXY_TEST_FIXTURE: "1"},
      stdio: ["ignore", "pipe", "inherit"],
    });
    const exit = once(proxy, "exit");
    try {
      const output = createInterface({input: proxy.stdout});
      const [line] = await Promise.race([
        once(output, "line"),
        exit.then(([code]) => { throw new Error(`The recovery proxy exited with ${code}`); }),
      ]);
      const port = new URL(line.slice("Open ".length)).port;
      const get = await request(port, "/live?cursor=12");
      assert.equal(get.status, 200);
      assert.equal(JSON.parse(get.body).target, "/live?cursor=12");
      assert.match(JSON.parse(get.body).host, /^127\.0\.0\.1:\d+$/);

      const post = await request(port, "/action", {method: "POST", body: "known action"});
      assert.equal(post.status, 200);
      assert.equal(JSON.parse(post.body).body, "known action");
      for (const target of ["http://fixture.invalid/live", "//fixture.invalid/live", "/\\fixture.invalid/live"]) {
        assert.equal((await request(port, target)).status, 400);
      }
      assert.equal((await request(port, "/test/status")).status, 200);
    } finally {
      proxy.kill();
      await exit;
    }
  });
}

function request(port, target, {method = "GET", body} = {}) {
  return new Promise((resolve, reject) => {
    const outgoing = http.request(
      {hostname: "127.0.0.1", port, path: target, method, headers: {host: "fixture.invalid"}},
      async response => {
        try {
          const chunks = [];
          for await (const chunk of response) chunks.push(chunk);
          resolve({status: response.statusCode, body: Buffer.concat(chunks).toString()});
        } catch (error) {
          reject(error);
        }
      },
    );
    outgoing.once("error", reject);
    outgoing.end(body);
  });
}
