import test from "node:test";
import assert from "node:assert/strict";
import {JsActionRegistry, WebActionManager, installActionRuntime} from "../../../foundation_wasm_jsruntime/runtimes/foundation-ui-actions.js";
import * as wire from "../../../foundation_wasm_jsruntime/runtimes/foundation-ui-wire.js";

function element(id, state, root) {
  const attrs = new Map([["primal-id", String(id)]]);
  if (state !== undefined) attrs.set("primal::state", state);
  return {
    value: "buy milk", checked: false, attributes: [],
    getAttribute: key => attrs.get(key) ?? null,
    closest: key => key === "[data-ewe-root]" ? root : null,
    toggleAttribute(key, on) { this[key] = on; },
  };
}
function setup(extra = {}) {
  const registry = new JsActionRegistry();
  registry.declare("server", "save");
  const errors = [], requests = [];
  const manager = new WebActionManager({registry, onError: e => errors.push(e.code),
    server: {send(bytes) { requests.push(wire.Frame.getRootAsFrame(new wire.ByteBuffer(bytes))); return []; }},
    ...extra});
  return {registry, manager, errors, requests};
}
test("bound element supplies the state, input and node on each request", async () => {
  const {manager, errors, requests} = setup();
  const parent = element(40, "BQ");
  const withState = element(42, "_wA", parent);
  withState.parentElement = parent;
  await manager.trigger("server:save", withState, {type:"submit", ctrlKey:true});
  const without = element(43, undefined, parent);
  without.parentElement = parent;
  await manager.trigger("server:save", without, {type:"tap"});
  assert.deepEqual(errors, []);
  assert.deepEqual(requests.map(r => r.sequenceId()), [1n, 2n]);
  const [a,b] = requests.map(r => r.kind(new wire.FrameRequest()).action());
  assert.equal(a.action(), "server:save");
  assert.equal(a.nodeId(), 42);
  assert.equal(a.input().parentNode(), 40);
  assert.equal(a.input().modifiers(), 2);
  assert.equal(a.input().value(), "buy milk");
  assert.deepEqual([...a.stateArray()], [255,0]);
  assert.equal(b.stateArray(), null);
});
test("portable switch changes carry checked state and disabled switches send nothing", async () => {
  const {manager, errors, requests} = setup();
  const toggle = Object.assign(element(44), {
    tagName: "INPUT", type: "checkbox", value: "updates", checked: true,
    classList: {contains: name => name === "ewe-toggle"},
    matches(selector) { return selector === ":disabled" && this.disabled; },
  });
  await manager.trigger("server:save", toggle, {type: "change"});
  toggle.checked = false;
  await manager.trigger("server:save", toggle, {type: "change"});
  toggle.disabled = true;
  await manager.trigger("server:save", toggle, {type: "change"});
  toggle.disabled = false;
  toggle.classList.contains = () => false;
  await manager.trigger("server:save", toggle, {type: "change"});
  assert.deepEqual(errors, []);
  assert.deepEqual(requests.map(frame => {
    const input = frame.kind(new wire.FrameRequest()).action().input();
    return [input.value(), input.checked()];
  }), [["true", true], ["false", false], ["updates", false]]);
});
test("portable checkboxes send their requested Boolean checked value", async () => {
  const {manager, errors, requests} = setup();
  const checkbox = Object.assign(element(45), {
    tagName: "INPUT", type: "checkbox", checked: true,
    classList: {contains: name => name === "ewe-checkbox"},
    matches(selector) { return selector === ":disabled" && this.disabled; },
  });

  await manager.trigger("server:save", checkbox, {type: "change"});
  checkbox.checked = false;
  await manager.trigger("server:save", checkbox, {type: "change"});
  checkbox.disabled = true;
  await manager.trigger("server:save", checkbox, {type: "change"});

  assert.deepEqual(errors, []);
  assert.deepEqual(requests.map(frame => {
    const input = frame.kind(new wire.FrameRequest()).action().input();
    return [input.value(), input.checked()];
  }), [["true", true], ["false", false]]);
});
test("busy group releases after a failed request", async () => {
  let reject;
  const {manager, errors} = setup({server:{send:() => new Promise((_, fail) => { reject = fail; })}});
  const el = element(3, undefined, {});
  const first = manager.trigger("server:save", el);
  await manager.trigger("server:save", el);
  assert.deepEqual(errors, ["Busy"]);
  reject(Error("disconnected"));
  await first;
  const next = manager.trigger("server:save", el);
  reject(Error("closed"));
  await next;
  assert.deepEqual(errors, ["Busy", "Transport", "Transport"]);
});
test("page handlers receive the bound element and can return frames", async () => {
  const frames = [], el = element(9);
  const {manager, registry, errors} = setup({scope:{go({node}) { assert.equal(node, el); return Uint8Array.of(7); }},
    frames:{receive:b => frames.push([...b])}});
  registry.declarePage("go");
  await manager.trigger("host:go", el);
  assert.deepEqual(frames, [[7]]);
  assert.deepEqual(errors, []);
});
test("ordered frame callbacks install caps and reload once", async () => {
  const errors = [], controls = [], scopes = [], reloads = [];
  const frames = {deps:{}, receive(b) {controls.push(b); return true;}};
  const registry = new JsActionRegistry();
  const behaviours = [];
  const manager = installActionRuntime({EventDispatcher:{}, Hydrator:{scopeExtensions:scopes}, Patcher:{runtime:{}}},
    {frames, registry, behaviours:{registerWebBehaviour:(...args) => behaviours.push(args)}, reload:() => reloads.push(1), onError:e => errors.push(e.code)});
  const scope = {};
  scopes[0](scope);
  const fn = () => {};
  scope.action("save", fn);
  scope.behaviour("focus", fn);
  assert.equal(registry.hostFunction("save"), fn);
  assert.deepEqual(behaviours, [["focus",fn]]);
  await manager.receive(Uint8Array.of(1));
  assert.equal(controls.length, 1);
  frames.deps.onCaps({streamId:7n, actions:[]});
  frames.deps.onError({code:"StateExpired"});
  frames.deps.onError({code:"UpdateRequired"});
  assert.equal(manager.streamId, 7n);
  assert.deepEqual(errors, ["StateExpired","UpdateRequired"]);
  assert.equal(reloads.length, 1);
});

test("a declared web host action can call a global function", async () => {
  let calls = 0;
  const {manager, registry, errors} = setup({scope: {notify() {calls++;}}});
  registry.declare("host", "notify", "web");
  await manager.trigger("host:notify", element(2));
  assert.equal(calls, 1);
  assert.deepEqual(errors, []);
});

test("a remount can replace the callback owned by its node", () => {
  const registry = new JsActionRegistry();
  const next = () => {};
  registry.registerHost("notify", () => {}, element(2));
  registry.registerHost("notify", next, element(2));
  assert.equal(registry.hostFunction("notify"), next);
  assert.throws(() => registry.registerHost("notify", next, element(3)));
});

test("caps mark missing controls and reject server requests before sending", async () => {
  const el = element(2);
  el.attributes = [{name:"primal:onclick", value:"server:save"}];
  const {manager, requests, errors} = setup({document:{querySelectorAll:() => [el]}});
  manager.applyCaps({streamId:80n, actions:[]});
  assert.equal(el["data-ewe-unavailable"], true);
  await manager.trigger("server:save", el);
  assert.deepEqual(errors, ["UnavailableOrigin"]);
  manager.applyCaps({streamId:80n, actions:[{name:"save"}]});
  assert.equal(el["data-ewe-unavailable"], false);
  await manager.trigger("server:save", el);
  assert.equal(requests.length, 1);
  assert.equal(requests[0].streamId(), 80n);
});

test("server-only installation wires an existing control", async () => {
  const ui = await import("../../../foundation_wasm_jsruntime/runtimes/foundation-wasm-ui.js");
  const {MockDocument} = await import("../mock-dom.js");
  const doc = new MockDocument();
  doc.body = doc.createElement("body");
  const button = doc.createElement("button");
  button.setAttribute("primal:onclick", "server:save");
  button.closest = () => null;
  doc.body.appendChild(button);
  const registry = new JsActionRegistry();
  registry.declare("server", "save");
  let count = 0;
  const wasmUi = {...ui, Patcher:{runtime:{}}};
  installActionRuntime(wasmUi, {document:doc, registry, frames:{deps:{}}, server:{send:() => { count++; return []; }}});
  button.dispatchEvent("click");
  assert.equal(count, 1);
});

test("a sheet button with its own action keeps its state and submits the sibling field value", async () => {
  const {manager, requests} = setup();
  const sheet = element(60);
  const button = element(62, "BQ", sheet);
  const field = {tagName: "INPUT", value: "Read chapter three", hasAttribute: key => key === "primal:onsubmit"};
  button.classList = {contains: name => name === "ewe-submit-button"};
  button.closest = selector => selector === ".ewe-bottom-sheet" ? sheet : null;
  button.parentElement = sheet;
  sheet.children = [field, button];

  await manager.trigger("server:save", button, {type: "click"});
  assert.equal(requests.length, 1);
  const action = requests[0].kind(new wire.FrameRequest()).action();
  assert.equal(action.nodeId(), 62);
  assert.deepEqual([...action.stateArray()], [5]);
  assert.equal(action.input().value(), "Read chapter three");
});

test("structured events preserve field presence and require negotiated support", async () => {
  const { manager, errors, requests } = setup();
  const el = element(42, "_wA", {});
  const payload = {title:"Buy milk", list:{id:7}};
  await manager.triggerStructured("server:save", el, payload, {type:"submit"});
  manager.applyCaps({status:wire.CapsStatus.Ok, vocabularyVersion:8, streamId:7n, actions:[{name:"save"}]});
  await manager.triggerStructured("server:save", el, payload, {type:"submit"});
  assert.deepEqual(errors, ["UnsupportedAction","UnsupportedAction"]);
  assert.equal(requests.length, 0);
  manager.applyCaps({status:wire.CapsStatus.Ok, vocabularyVersion:9, streamId:7n, actions:[{name:"save"}]});
  await manager.triggerStructured("server:save", el, payload, {type:"submit"});
  await manager.trigger("server:save", el, {type:"submit"});
  const [structured, text] = requests.map(r => r.kind(new wire.FrameRequest()).action().input());
  assert.equal(structured.value(), null);
  assert.deepEqual(JSON.parse(new TextDecoder().decode(structured.jsonArray())), payload);
  assert.equal(text.jsonArray(), null);
  assert.equal(text.value(), "buy milk");
});

test("a delayed reply retains the receiving view after its control disappears", async () => {
  const mount = element(6), clicked = element(12);
  clicked.parentElement = mount;
  const destinations = [];
  let finish;
  const { manager, errors } = setup({
    frames: {
      receivingView: el => el.parentElement,
      receive: (_, origin) => destinations.push(origin.viewMount),
    },
    server: { send: () => new Promise(resolve => { finish = resolve; }) },
  });
  const pending = manager.trigger("server:save", clicked);
  clicked.parentElement = null;
  finish([Uint8Array.of(1)]);
  await pending;
  assert.deepEqual(errors, []);
  assert.deepEqual(destinations, [mount]);
});

test("a nested action uses its parent view and a fresh input", async () => {
  const mount = element(5), input = element(6, "BQ", mount);
  const {manager, registry, requests, errors} = setup({
    frames: {receivingView: () => mount, receive: () => true},
  });
  manager.applyCaps({status:wire.CapsStatus.Ok, vocabularyVersion:9, streamId:8n, actions:[{name:"save"}]});
  registry.registerHost("submit", async ({callAction}) => {
    await callAction("server:save", {title:"bread"});
    await assert.rejects(callAction("server:missing", {}), {code:"UnknownAction"});
  });
  await manager.trigger("host:submit", input, {type:"click"});
  assert.deepEqual(errors, []);
  assert.equal(requests.length, 1);
  const action = requests[0].kind(new wire.FrameRequest()).action();
  assert.equal(action.nodeId(), 0);
  assert.equal(action.stateArray(), null);
  assert.deepEqual(JSON.parse(new TextDecoder().decode(action.input().jsonArray())), {title:"bread"});
});

test("rapid viewport scroll events coalesce to the latest range without Busy errors", async () => {
  const sent = [];
  let releaseFirst;
  const firstDone = new Promise(resolve => { releaseFirst = resolve; });
  const {manager, errors} = setup({
    server: {
      async send(bytes) {
        const frame = wire.Frame.getRootAsFrame(new wire.ByteBuffer(bytes));
        const value = frame.kind(new wire.FrameRequest()).action().input().value();
        sent.push(value);
        if (sent.length === 1) await firstDone;
        return [];
      },
    },
  });
  const root = element(1);
  const viewport = Object.assign(element(10, undefined, root), {
    id: "kit-dt-viewport",
    value: undefined,
    isConnected: true,
  });
  const first = manager.trigger("server:save", viewport, {type: "viewport", detail: "1:34"}, "viewport");
  const second = manager.trigger("server:save", viewport, {type: "viewport", detail: "4:37"}, "viewport");
  const third = manager.trigger("server:save", viewport, {type: "viewport", detail: "9:42"}, "viewport");
  releaseFirst();
  await Promise.all([first, second, third]);
  assert.deepEqual(errors, []);
  assert.deepEqual(sent, ["1:34", "9:42"]);
});
