// Run with the release bundle path and the pinned Wrangler Miniflare package path.
const { deepEqual, equal, match } = require('node:assert/strict');
const { join, resolve } = require('node:path');

const [bundlePath, miniflarePath] = process.argv.slice(2);
const bundle = resolve(bundlePath);
const { Miniflare, convertV4MiniflareOptions } = require(resolve(miniflarePath));

async function checkReply(scenario) {
    const source = `export class IndexFixture {
        fetch() {
            if (${JSON.stringify(scenario)} === 'ok') return Response.json({sandboxes: []});
            if (${JSON.stringify(scenario)} === 'oversize') {
                return Response.json({sandboxes: [], padding: 'p'.repeat(4096)});
            }
            return new Response(new ReadableStream({
                start(controller) {
                    controller.enqueue(new TextEncoder().encode('fixture-error:' + 'x'.repeat(4096)));
                },
                pull() { return new Promise(() => {}); },
            }), {status: 502});
        }
    }`;
    const service = new Miniflare(convertV4MiniflareOptions({workers: [
        {
            name: 'demo',
            compatibilityDate: '2026-05-12',
            compatibilityFlags: ['enable_request_signal'],
            modulesRoot: bundle,
            modules: [
                {type: 'ESModule', path: join(bundle, 'index.js')},
                {type: 'CompiledWasm', path: join(bundle, 'index_bg.wasm')},
            ],
            bindings: {ERROR_TEXT_MAX_BYTES: '32'},
            durableObjects: {SANDBOX_INDEX: {className: 'IndexFixture', scriptName: 'index-fixture'}},
        },
        {
            name: 'index-fixture',
            compatibilityDate: '2026-05-12',
            modules: true,
            script: source,
            durableObjects: {INDEX_FIXTURE: 'IndexFixture'},
        },
    ]}));
    let timer;
    try {
        const reply = await Promise.race([
            service.dispatchFetch('http://fixture.invalid/api/sandboxes'),
            new Promise((_, reject) => {
                timer = setTimeout(() => reject(Error('the control reply timed out')), 5000);
            }),
        ]);
        const body = await reply.json();
        if (scenario === 'ok') {
            equal(reply.status, 200);
            deepEqual(body.sandboxes, []);
        } else if (scenario === 'oversize') {
            equal(reply.status, 502);
            match(body.error, /the JSON answer exceeds 32 bytes/);
        } else {
            equal(reply.status, 502);
            match(body.error, new RegExp(`fixture-error:x{18}$`));
        }
        console.log(`${scenario} passed`);
    } finally {
        clearTimeout(timer);
        await service.dispose();
    }
}

(async () => {
    for (const scenario of ['error', 'ok', 'oversize']) await checkReply(scenario);
})().catch(error => {
    console.error(error);
    process.exitCode = 1;
});
