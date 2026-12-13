let requestTimeoutMs = 120000;

const readStreams = new Map();
const candidateStreams = new Map();
const writers = new Map();
const objectUrls = new Map();
const openLocalFiles = new Map();
let counter = 0;
let worker;
let workerFailure;
let localDatabase;
let mediaDirectory;
let pendingPicker;

export function gallerySettings() {
  const query = new URLSearchParams(location.search);
  const requested = query.get("folder-depth");
  const depth = requested === null ? undefined : Number(requested);
  if (depth !== undefined && (!Number.isInteger(depth) || depth < 0 || depth > 4294967295)) {
    throw new Error("Use a non-negative folder depth within the unsigned 32-bit range.");
  }
  return JSON.stringify({ gallery: query.get("gallery") || "gallery", folder_depth: depth });
}

export function configureTimeout(milliseconds) {
  requestTimeoutMs = milliseconds;
}

const pendingQueries = new Map();

export async function sqliteOperation(request) {
  if (!worker) {
    worker = new Worker("/sqlite-worker.js", { type: "module" });
    worker.addEventListener("message", ({ data: { id, result, error } }) => {
      const pending = pendingQueries.get(id);
      if (!pending) return;
      pendingQueries.delete(id);
      if (error) pending.reject(new Error(error));
      else pending.resolve(result);
    });
    worker.addEventListener("error", (event) => {
      workerFailure = new Error(event.message || "The SQLite worker stopped.");
      for (const pending of pendingQueries.values()) pending.reject(workerFailure);
      pendingQueries.clear();
    });
  }
  if (workerFailure) throw workerFailure;
  const id = ++counter;
  return new Promise((resolve, reject) => {
    pendingQueries.set(id, { resolve, reject });
    worker.postMessage({ id, request });
  });
}

export function waitFor(milliseconds) {
  return new Promise((resolve) => setTimeout(resolve, milliseconds));
}

export function publishState(json) {
  document.dispatchEvent(new CustomEvent("gallery-state", { detail: JSON.parse(json) }));
}

function snapshotLocation(gallery) {
  return `/api/gallery/${encodeURIComponent(gallery)}/snapshot`;
}

export async function snapshot(gallery, validator) {
  const headers = new Headers();
  if (validator) headers.set("If-None-Match", validator);
  const response = await fetch(snapshotLocation(gallery), {
    headers,
    cache: "no-store",
    signal: AbortSignal.timeout(requestTimeoutMs),
  });
  if (response.status === 304) return "";
  if (!response.ok) throw new Error(`Gallery snapshot returned HTTP ${response.status}.`);
  const etag = response.headers.get("ETag");
  if (!etag || !response.body) throw new Error("The gallery snapshot needs an entity tag and a body.");
  const id = ++counter;
  readStreams.set(id, response.body.getReader());
  return JSON.stringify({ validator: etag, id });
}

export async function openServerImage(gallery, location) {
  const url = new URL(location, new URL(snapshotLocation(gallery), window.location.origin));
  if (!["http:", "https:"].includes(url.protocol)) throw new Error("Invalid Server image location.");
  const response = await fetch(url, {
    credentials: "omit",
    signal: AbortSignal.timeout(requestTimeoutMs),
  });
  if (!response.ok || !response.body) throw new Error(`Server image returned HTTP ${response.status}.`);
  const mediaType = response.headers.get("Content-Type")?.split(";")[0].trim();
  if (!mediaType?.startsWith("image/")) throw new Error("The Server resource is not an image.");
  const id = ++counter;
  readStreams.set(id, response.body.getReader());
  return JSON.stringify({ id, mediaType });
}

export async function nextBytes(id) {
  const reader = readStreams.get(id);
  if (!reader) return undefined;
  const { value, done } = await reader.read();
  if (done) {
    readStreams.delete(id);
    reader.releaseLock();
    return undefined;
  }
  return value;
}

export function closeBytes(id) {
  const reader = readStreams.get(id);
  if (!reader) return;
  readStreams.delete(id);
  void reader.cancel().catch(() => {}).finally(() => reader.releaseLock());
}

function privateMediaDirectory() {
  return mediaDirectory ??= navigator.storage.getDirectory()
    .then((root) => root.getDirectoryHandle("ewe-gallery-media", { create: true }));
}

async function digest(text) {
  return new Uint8Array(await crypto.subtle.digest("SHA-256", new TextEncoder().encode(text))).toHex();
}

export async function beginCache(gallery, identity, version, mediaType) {
  const root = await privateMediaDirectory();
  const key = await digest(JSON.stringify([gallery, identity, version]));
  const file = await root.getFileHandle(key, { create: true });
  const id = ++counter;
  writers.set(id, { key, file, mediaType, destination: await file.createWritable() });
  return String(id);
}

export async function writeCache(id, bytes) {
  await writers.get(id).destination.write(bytes);
}

async function checkImage(blob) {
  const bitmap = await createImageBitmap(blob);
  bitmap.close();
}

export async function finishCache(id) {
  const entry = writers.get(id);
  try {
    await entry.destination.close();
    const file = await entry.file.getFile();
    await checkImage(file.slice(0, file.size, entry.mediaType));
    writers.delete(id);
    return JSON.stringify(["server", entry.key, entry.mediaType]);
  } catch (error) {
    await abortCache(id);
    throw error;
  }
}

export async function abortCache(id) {
  const entry = writers.get(id);
  if (!entry) return;
  writers.delete(id);
  await entry.destination.abort().catch(() => {});
  const root = await privateMediaDirectory();
  await root.removeEntry(entry.key).catch((error) => {
    if (error.name !== "NotFoundError") throw error;
  });
}

export async function removeCache(asset) {
  const [origin, key] = JSON.parse(asset);
  if (origin !== "server") return;
  const root = await privateMediaDirectory();
  await root.removeEntry(key).catch((error) => {
    if (error.name !== "NotFoundError") throw error;
  });
}

function requestResult(request) {
  return new Promise((resolve, reject) => {
    request.addEventListener("success", () => resolve(request.result), { once: true });
    request.addEventListener("error", () => reject(request.error), { once: true });
  });
}

function localEntries() {
  if (!localDatabase) {
    const request = indexedDB.open("ewe-gallery-handles", 1);
    request.addEventListener("upgradeneeded", () => request.result.createObjectStore("files"));
    localDatabase = requestResult(request);
  }
  return localDatabase;
}

async function getLocal(token) {
  const database = await localEntries();
  return requestResult(database.transaction("files").objectStore("files").get(token));
}

async function saveLocal(entries) {
  const database = await localEntries();
  const transaction = database.transaction("files", "readwrite");
  const store = transaction.objectStore("files");
  for (const [token, record] of entries) store.put(record, token);
  return new Promise((resolve, reject) => {
    transaction.addEventListener("complete", resolve, { once: true });
    transaction.addEventListener("abort", () => reject(transaction.error), { once: true });
  });
}

async function registerLocal(gallery, handle, file, location) {
  const group = "files:" + await digest(JSON.stringify([gallery, file.name]));
  return navigator.locks.request(group, async () => {
    const tokens = await getLocal(group) ?? [];
    for (const token of tokens) {
      const record = await getLocal(token);
      if (!record) continue;
      if (handle && record.handle) {
        if (await handle.isSameEntry(record.handle)) return token;
      } else if (!handle && record.file) {
        const pathMatches = !location.includes("/") || !record.location.includes("/") || record.location === location;
        if (pathMatches && record.file.size === file.size && record.file.lastModified === file.lastModified) {
          return token;
        }
      }
    }
    const token = crypto.randomUUID();
    const record = handle ? { handle } : { file, location };
    await saveLocal([[token, record], [group, [...tokens, token]]]);
    return token;
  });
}

function inputPicker(kind) {
  const folder = kind === "folder";
  const name = folder ? "folder-picker" : "file-picker";
  let input = document.getElementById(name);
  if (!input) {
    input = document.createElement("input");
    input.id = name;
    input.type = "file";
    input.hidden = true;
    input.accept = "image/*";
    input.multiple = true;
    if (folder) input.webkitdirectory = true;
    document.body.append(input);
  }
  return new Promise((resolve) => {
    const listeners = new AbortController();
    const finish = (result) => {
      listeners.abort();
      input.value = "";
      resolve(result);
    };
    input.addEventListener("change", () => finish({ files: Array.from(input.files) }), { signal: listeners.signal });
    input.addEventListener("cancel", () => finish(null), { signal: listeners.signal });
    input.click();
  });
}

export function preparePicker(kind, useInput) {
  if (pendingPicker) return false;
  const nativeFiles = !useInput && typeof window.showOpenFilePicker === "function";
  const nativeFolder = !useInput && typeof window.showDirectoryPicker === "function";
  const result = kind === "folder" && nativeFolder
    ? window.showDirectoryPicker({ mode: "read" }).then((folder) => ({ folder }))
    : kind === "images" && nativeFiles
      ? window.showOpenFilePicker({ multiple: true, types: [{
        description: "Images",
        accept: { "image/*": [".avif", ".bmp", ".gif", ".jpeg", ".jpg", ".png", ".svg", ".webp"] },
      }] }).then((handles) => ({ handles }))
      : inputPicker(kind);
  pendingPicker = { kind, result: result.then((value) => ({ value }), (error) => ({ error })) };
  return true;
}

export function clearPicker() {
  pendingPicker = undefined;
}

const hidden = (part) => part.startsWith(".");

async function* scanFolder(folder, maximumDepth, depth = 0, path = folder.name, visited = []) {
  if (hidden(folder.name)) return;
  for (const handle of visited) if (await folder.isSameEntry(handle)) return;
  visited.push(folder);
  for await (const handle of folder.values()) {
    if (hidden(handle.name)) continue;
    const location = `${path}/${handle.name}`;
    if (handle.kind === "file") yield { handle, location };
    else if (depth < maximumDepth) yield* scanFolder(handle, maximumDepth, depth + 1, location, visited);
  }
}

async function* selectedEntries(selection, maximumDepth) {
  if (selection.folder) {
    yield* scanFolder(selection.folder, maximumDepth);
  } else if (selection.handles) {
    for (const handle of selection.handles) if (!hidden(handle.name)) yield { handle, location: handle.name };
  } else {
    for (const file of selection.files) {
      const location = file.webkitRelativePath || file.name;
      const parts = location.split("/");
      if (!parts.some(hidden) && parts.length - 2 <= maximumDepth) yield { file, location };
    }
  }
}

async function* imageCandidates(gallery, selection, maximumDepth) {
  for await (const { handle, file, location } of selectedEntries(selection, maximumDepth)) {
    let image;
    try {
      image = file ?? await handle.getFile();
    } catch (error) {
      if (["NotAllowedError", "NotFoundError"].includes(error.name)) continue;
      throw error;
    }
    if (!image.type.startsWith("image/")) continue;
    const token = await registerLocal(gallery, handle, image, location);
    yield { id: token, token, name: image.name.replace(/\.[^.]+$/, "") };
  }
}

export async function openPicker(gallery, kind, maximumDepth) {
  const picker = pendingPicker;
  if (!picker || picker.kind !== kind) return "0";
  const { value, error } = await picker.result;
  if (error?.name === "AbortError") return "0";
  if (error) throw error;
  if (!value) return "0";
  const id = ++counter;
  candidateStreams.set(id, imageCandidates(gallery, value, maximumDepth));
  return String(id);
}

export async function nextCandidate(id) {
  const stream = candidateStreams.get(id);
  if (!stream) return "";
  const { value, done } = await stream.next();
  if (done) candidateStreams.delete(id);
  return done ? "" : JSON.stringify(value);
}

export function closePicker(id) {
  const stream = candidateStreams.get(id);
  candidateStreams.delete(id);
  if (stream) void stream.return().catch((error) => console.error(error));
}

async function localFile(token) {
  const record = await getLocal(token);
  if (!record) return undefined;
  if (record.file) return record.file;
  if (await record.handle.queryPermission({ mode: "read" }) !== "granted") return undefined;
  try {
    return await record.handle.getFile();
  } catch (error) {
    if (["NotAllowedError", "NotFoundError"].includes(error.name)) return undefined;
    throw error;
  }
}

export async function openLocal(token) {
  const file = await localFile(token);
  if (!file) return "";
  const id = ++counter;
  readStreams.set(id, file.stream().getReader());
  openLocalFiles.set(id, file);
  return JSON.stringify({ id, size: file.size, modified: file.lastModified });
}

export async function finishLocal(id, token, checksum) {
  const file = openLocalFiles.get(id);
  await checkImage(file);
  const asset = JSON.stringify(["local", token, file.type, checksum]);
  if (!objectUrls.has(asset)) objectUrls.set(asset, URL.createObjectURL(file));
  return asset;
}

export function closeLocal(id) {
  closeBytes(id);
  openLocalFiles.delete(id);
}

export async function assetUrl(asset) {
  if (objectUrls.has(asset)) return objectUrls.get(asset);
  const [origin, key, mediaType] = JSON.parse(asset);
  let blob;
  if (origin === "server") {
    const root = await privateMediaDirectory();
    const handle = await root.getFileHandle(key);
    const file = await handle.getFile();
    blob = file.slice(0, file.size, mediaType);
  } else {
    blob = await localFile(key);
  }
  if (!blob) return "";
  const url = URL.createObjectURL(blob);
  objectUrls.set(asset, url);
  return url;
}

export function retainAssets(assets) {
  const retained = new Set(assets);
  for (const [asset, url] of objectUrls) {
    if (retained.has(asset)) continue;
    URL.revokeObjectURL(url);
    objectUrls.delete(asset);
  }
}
