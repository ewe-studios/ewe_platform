import assert from "node:assert/strict";
import { test } from "node:test";
import { fixtureContainerName, fixtureProxyIds } from "./container-class-cleanup.mjs";

const pid = 19740;
const run = `sandbox-class-fixture-${pid}`;
const object = "c".repeat(64);
const hash = "a".repeat(16);
const plain = `workerd-${run}-SandboxDo-${object}`;
const prefixed = `workerd-${hash}-${run}-AlternateSandboxDo-${object}`;
const image = "cloudflare/proxy-everything:3cb1195";

test("select only proxies that belong to this fixture", () => {
  const rows = [
    `111111111111 ${image} ${plain}-proxy`,
    `222222222222 ${image} ${prefixed}-proxy`,
    `333333333333 ${image} ${plain.replace(run, run + "1")}-proxy`,
    `444444444444 another/proxy:latest ${prefixed}-proxy`,
    `555555555555 ${image} unrelated-${plain}-proxy`,
    `666666666666 ${image} ${plain}-proxy-extra`,
    `777777777777 ${image} ${plain}`,
    `888888888888 ${image} ${plain.replace("SandboxDo", "DifferentDo")}-proxy`,
  ].join("\n");
  assert.deepEqual(fixtureProxyIds(pid, rows), ["111111111111", "222222222222"]);
});

test("match both exact guest names and reject proxy names", () => {
  assert.equal(fixtureContainerName(pid, "/" + plain), true);
  assert.equal(fixtureContainerName(pid, "/" + prefixed), true);
  assert.equal(fixtureContainerName(pid, prefixed + "-proxy"), false);
  assert.equal(fixtureContainerName(pid, prefixed.replace(run, run + "1")), false);
});
