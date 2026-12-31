// Multi-Worker Miniflare acceptance test for SQLite Durable Object secret vaults.
// Proves Service-Binding routing, direct External DO Binding access, cross-vault
// isolation, environment locks, bulk upload, owner-only audit, empty-allowlist
// revocation, and independent KEK rotation.
import assert from 'node:assert/strict';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const __filename = fileURLToPath(import.meta.url);
const __dirname = path.dirname(__filename);

const OWNER_TOKEN = 'demo-do-vault-owner-token';
const KEK_DEV_V1 = { kek_id: 'kek-dev-v1', kek_hex: '11'.repeat(32) };
const KEK_PROD_V1 = { kek_id: 'kek-prod-v1', kek_hex: '22'.repeat(32) };
const KEK_PROD_V2 = { kek_id: 'kek-prod-v2', kek_hex: '33'.repeat(32) };

const SECRETS_TOML = `
[shared]
API_URL = "shared/api_url"
SIGNING_KEY = "shared/signing_key"

[dev]
vault = "ewe-studios-dev"
DATABASE_URL = "dev/database_url"
SIGNING_KEY = "dev/signing_key"

[prod]
vault = "ewe-studios-prod"
DATABASE_URL = "prod/database_url"
SIGNING_KEY = "prod/signing_key"
`;

// Sibling caller Worker with BOTH a Service Binding (env.SECRETS) and a direct
// External Durable Object Binding (env.SECRETS_VAULT) to SecretsVaultDo.
const CALLER_WORKER_SCRIPT = `
export default {
  async fetch(request, env) {
    const url = new URL(request.url);

    // 1. Resolve a TOML manifest via Service Binding (env.SECRETS).
    if (url.pathname === '/caller/resolve') {
      const payload = await request.json();
      const headers = { 'Content-Type': 'application/json' };
      if (payload.token) {
        headers.Authorization = 'Bearer ' + payload.token;
      }
      const route = payload.usePull ? 'pull' : 'resolve';
      const target =
        'https://internal/internal/vaults/' +
        encodeURIComponent(payload.vault) +
        '/secrets/' +
        route;
      const res = await env.SECRETS.fetch(target, {
        method: 'POST',
        headers,
        body: JSON.stringify({
          manifest_toml: payload.manifest,
          env: payload.env,
        }),
      });
      return new Response(await res.text(), {
        status: res.status,
        headers: { 'Content-Type': 'application/json' },
      });
    }

    // 2. Call SecretsVaultDo directly via External Durable Object Binding.
    if (url.pathname === '/caller/direct-do') {
      const payload = await request.json();
      const id = env.SECRETS_VAULT.idFromName(payload.vault);
      const stub = env.SECRETS_VAULT.get(id);
      const headers = {};
      if (payload.token) {
        headers.Authorization = 'Bearer ' + payload.token;
      }
      const init = {
        method: payload.method || 'GET',
        headers,
      };
      if (payload.body !== undefined) {
        headers['Content-Type'] = 'application/json';
        init.body = JSON.stringify(payload.body);
      }
      const res = await stub.fetch('https://do' + payload.path, init);
      return new Response(await res.text(), {
        status: res.status,
        headers: { 'Content-Type': 'application/json' },
      });
    }

    // 3. Forward any other path over the private SECRETS Service Binding.
    const targetUrl = 'https://internal' + url.pathname + url.search;
    const init = {
      method: request.method,
      headers: new Headers(request.headers),
    };
    if (request.method !== 'GET' && request.method !== 'HEAD') {
      init.body = await request.text();
    }
    return env.SECRETS.fetch(targetUrl, init);
  },
};
`;

async function createMiniflare(persistDir, vaultBindings) {
  const { Miniflare, convertV4MiniflareOptions } = await import('miniflare');
  const rawOptions = {
    workers: [
      {
        name: 'caller-worker',
        modules: true,
        script: CALLER_WORKER_SCRIPT,
        compatibilityDate: '2026-05-12',
        serviceBindings: {
          SECRETS: 'foundation-secrets',
        },
        durableObjects: {
          SECRETS_VAULT: {
            className: 'SecretsVaultDo',
            scriptName: 'foundation-secrets',
            useSQLite: true,
          },
        },
      },
      {
        name: 'foundation-secrets',
        modulesRoot: path.join(__dirname, 'build'),
        modules: [
          { type: 'ESModule', path: path.join(__dirname, 'build/worker/shim.mjs') },
          { type: 'ESModule', path: path.join(__dirname, 'build/index.js') },
          { type: 'CompiledWasm', path: path.join(__dirname, 'build/index_bg.wasm') },
        ],
        durableObjects: {
          VAULT_REGISTRY: { className: 'VaultRegistryDo', useSQLite: true },
          SECRETS_VAULT: { className: 'SecretsVaultDo', useSQLite: true },
        },
        bindings: vaultBindings,
        compatibilityDate: '2026-05-12',
      },
    ],
  };
  const options =
    typeof convertV4MiniflareOptions === 'function'
      ? {
          ...convertV4MiniflareOptions(rawOptions),
          resourcePersistencePath: persistDir,
        }
      : { ...rawOptions, durableObjectsPersist: persistDir };
  return new Miniflare(options);
}

async function callWorker(mf, method, urlPath, token = null, body = undefined) {
  const headers = {};
  if (token) {
    headers.Authorization = `Bearer ${token}`;
  }
  const init = { method, headers };
  if (body !== undefined) {
    headers['Content-Type'] = 'application/json';
    init.body = JSON.stringify(body);
  }
  const res = await mf.dispatchFetch(`http://caller.local${urlPath}`, init);
  const text = await res.text();
  let json = {};
  try {
    json = text ? JSON.parse(text) : {};
  } catch {
    json = { raw: text };
  }
  return { status: res.status, json };
}

async function runTests() {
  const persistDir = fs.mkdtempSync(path.join(os.tmpdir(), 'foundation-secrets-do-'));
  let passed = 0;
  function pass(label) {
    passed += 1;
    console.log(`PASS [${passed}]: ${label}`);
  }

  let mf = null;
  try {
    // 1. Validate wrangler.toml and Sandboxfile contracts.
    const wranglerRaw = fs.readFileSync(path.join(__dirname, 'wrangler.toml'), 'utf8');
    const activeLines = wranglerRaw
      .split('\n')
      .map((line) => line.replace(/#.*$/, '').trim())
      .filter((line) => line.length > 0);
    assert.ok(
      activeLines.some((line) => /^workers_dev\s*=\s*false$/.test(line)),
      'wrangler.toml must set workers_dev = false',
    );
    assert.ok(
      !activeLines.some((line) => /\[\[d1_databases\]\]/.test(line)),
      'wrangler.toml must require zero D1 database bindings',
    );
    assert.ok(
      wranglerRaw.includes('new_sqlite_classes = ["VaultRegistryDo", "SecretsVaultDo"]'),
      'wrangler.toml must declare SQLite DO migration for VaultRegistryDo and SecretsVaultDo',
    );
    const sandboxfileRaw = fs.readFileSync(path.join(__dirname, 'Sandboxfile'), 'utf8');
    assert.ok(sandboxfileRaw.includes('FROM ewe/Cloudflare:0.5.0'));
    assert.ok(sandboxfileRaw.includes('MIGRATE v1 sqlite VaultRegistryDo SecretsVaultDo'));
    pass('1. wrangler.toml and Sandboxfile declare private SQLite Durable Objects with zero D1 dependency');

    mf = await createMiniflare(persistDir, {
      VAULT_OWNER_TOKEN: OWNER_TOKEN,
      VAULT_KEKS_JSON: JSON.stringify({
        'ewe-studios-dev': { active: KEK_DEV_V1, previous: [] },
        'ewe-studios-prod': { active: KEK_PROD_V1, previous: [] },
      }),
    });

    // 2. Unauthenticated /healthz returns 200; unknown routes return 404; unauthenticated /internal/* returns 401.
    const health = await callWorker(mf, 'GET', '/healthz');
    assert.equal(health.status, 200);
    assert.deepEqual(health.json, { status: 'ok', mode: 'durable_object_sqlite' });

    const unknownRoute = await callWorker(mf, 'GET', '/public/unknown', OWNER_TOKEN);
    assert.equal(unknownRoute.status, 404);

    const unauth = await callWorker(mf, 'GET', '/internal/vaults');
    assert.equal(unauth.status, 401);
    pass('2. GET /healthz returns 200 durable_object_sqlite, unknown routes return 404, and unauthenticated /internal/* returns 401');

    // 3. Owner creates TWO isolated vaults dynamically after boot.
    const createDev = await callWorker(mf, 'POST', '/internal/vaults', OWNER_TOKEN, {
      name: 'ewe-studios-dev',
      environment: 'dev',
      active_kek_id: KEK_DEV_V1.kek_id,
    });
    assert.equal(createDev.status, 201);
    assert.equal(createDev.json.table_name, 'secret_vault_ewe_studios_dev');

    const createProd = await callWorker(mf, 'POST', '/internal/vaults', OWNER_TOKEN, {
      name: 'ewe-studios-prod',
      environment: 'prod',
      active_kek_id: KEK_PROD_V1.kek_id,
    });
    assert.equal(createProd.status, 201);
    assert.equal(createProd.json.table_name, 'secret_vault_ewe_studios_prod');

    const listVaults = await callWorker(mf, 'GET', '/internal/vaults', OWNER_TOKEN);
    assert.equal(listVaults.status, 200);
    assert.deepEqual(
      listVaults.json.vaults.map((v) => v.name),
      ['ewe-studios-dev', 'ewe-studios-prod'],
    );
    pass('3. Owner provisioned ewe-studios-dev and ewe-studios-prod dynamically in VaultRegistryDo and SecretsVaultDo');

    // Seed ewe-studios-dev using bulk-put endpoint, and ewe-studios-prod using PUT + bulk-put.
    const bulkDevShared = await callWorker(
      mf,
      'POST',
      '/internal/vaults/ewe-studios-dev/secrets/bulk',
      OWNER_TOKEN,
      {
        scope: 'shared',
        tags: ['env:dev'],
        secrets: {
          api_url: 'https://api.dev.internal',
          signing_key: 'dev-shared-signing-key',
        },
      },
    );
    assert.equal(bulkDevShared.status, 200);
    assert.equal(bulkDevShared.json.count, 2);

    const bulkDevEnv = await callWorker(
      mf,
      'POST',
      '/internal/vaults/ewe-studios-dev/secrets/bulk',
      OWNER_TOKEN,
      {
        scope: 'dev',
        tags: ['env:dev'],
        secrets: {
          database_url: 'postgres://dev-db.internal/app',
          signing_key: 'dev-signing-override',
        },
      },
    );
    assert.equal(bulkDevEnv.status, 200);
    assert.equal(bulkDevEnv.json.count, 2);

    const prodSeeds = [
      ['shared', 'api_url', 'https://api.prod.internal'],
      ['shared', 'signing_key', 'prod-shared-signing-key'],
      ['prod', 'database_url', 'postgres://prod-db.internal/app'],
      ['prod', 'signing_key', 'prod-signing-override'],
    ];
    for (const [scope, name, value] of prodSeeds) {
      const putRes = await callWorker(
        mf,
        'PUT',
        `/internal/vaults/ewe-studios-prod/secrets/${scope}/${name}`,
        OWNER_TOKEN,
        { value, tags: ['env:prod', 'tier:critical'] },
      );
      assert.equal(putRes.status, 200);
      assert.equal(putRes.json.meta.kek_id, KEK_PROD_V1.kek_id);
    }

    // Mint separate vault-scoped tokens inside each isolated SecretsVaultDo.
    const mintDev = await callWorker(
      mf,
      'POST',
      '/internal/vaults/ewe-studios-dev/tokens',
      OWNER_TOKEN,
      {
        subject: 'caller-dev',
        access: { mode: 'selected', scopes: ['shared', 'dev'] },
      },
    );
    assert.equal(mintDev.status, 201);
    const devToken = mintDev.json.token;

    const mintProd = await callWorker(
      mf,
      'POST',
      '/internal/vaults/ewe-studios-prod/tokens',
      OWNER_TOKEN,
      {
        subject: 'caller-prod',
        access: { mode: 'selected', scopes: ['shared', 'prod'] },
      },
    );
    assert.equal(mintProd.status, 201);
    const prodToken = mintProd.json.token;

    // 4. Sibling Worker calls foundation-secrets via Service Binding (env.SECRETS) to resolve secrets.toml.
    const resolveDev = await callWorker(mf, 'POST', '/caller/resolve', null, {
      vault: 'ewe-studios-dev',
      manifest: SECRETS_TOML,
      env: 'dev',
      token: devToken,
    });
    assert.equal(resolveDev.status, 200);
    assert.deepEqual(resolveDev.json.env, {
      API_URL: 'https://api.dev.internal',
      DATABASE_URL: 'postgres://dev-db.internal/app',
      SIGNING_KEY: 'dev-signing-override',
    });

    const resolveProd = await callWorker(mf, 'POST', '/caller/resolve', null, {
      vault: 'ewe-studios-prod',
      manifest: SECRETS_TOML,
      env: 'prod',
      token: prodToken,
      usePull: true,
    });
    assert.equal(resolveProd.status, 200);
    assert.deepEqual(resolveProd.json.env, {
      API_URL: 'https://api.prod.internal',
      DATABASE_URL: 'postgres://prod-db.internal/app',
      SIGNING_KEY: 'prod-signing-override',
    });
    pass('4. Sibling Worker resolved secrets.toml via Service Binding for ewe-studios-dev and ewe-studios-prod');

    // 5. Sibling Worker calls SecretsVaultDo directly via External DO Binding.
    const directRead = await callWorker(mf, 'POST', '/caller/direct-do', null, {
      vault: 'ewe-studios-prod',
      method: 'GET',
      path: '/internal/vaults/ewe-studios-prod/secrets/prod/database_url',
      token: prodToken,
    });
    assert.equal(directRead.status, 200);
    assert.equal(directRead.json.value, 'postgres://prod-db.internal/app');
    pass('5. Sibling Worker read ewe-studios-prod secret directly via External DO Binding');

    // 6. Cross-vault isolation: ewe-studios-dev token is DENIED (401/403) on ewe-studios-prod DO!
    const crossService = await callWorker(
      mf,
      'GET',
      '/internal/vaults/ewe-studios-prod/secrets/prod/database_url',
      devToken,
    );
    assert.ok(
      crossService.status === 401 || crossService.status === 403,
      `expected 401 or 403 for cross-vault Service Binding read, got ${crossService.status}`,
    );

    const crossDirectDo = await callWorker(mf, 'POST', '/caller/direct-do', null, {
      vault: 'ewe-studios-prod',
      method: 'GET',
      path: '/internal/vaults/ewe-studios-prod/secrets/prod/database_url',
      token: devToken,
    });
    assert.ok(
      crossDirectDo.status === 401 || crossDirectDo.status === 403,
      `expected 401 or 403 for cross-vault External DO Binding read, got ${crossDirectDo.status}`,
    );
    pass('6. Cross-vault isolation denied ewe-studios-dev token on ewe-studios-prod DO');

    // 7. Environment lock: resolving ewe-studios-prod with env = "dev" fails closed (403)!
    const envLockRes = await callWorker(mf, 'POST', '/caller/resolve', null, {
      vault: 'ewe-studios-prod',
      manifest: SECRETS_TOML,
      env: 'dev',
      token: prodToken,
    });
    assert.equal(envLockRes.status, 403);
    assert.ok(
      typeof envLockRes.json.error === 'string' &&
        envLockRes.json.error.includes('environment mismatch'),
      `expected environment mismatch error, got: ${JSON.stringify(envLockRes.json)}`,
    );
    pass('7. Vault environment lock rejected env="dev" against ewe-studios-prod with 403');

    // 8. Owner-only audit (403 for caller, 200 for owner) and empty-allowlist revocation inside SQLite DO.
    const callerAudit = await callWorker(
      mf,
      'GET',
      '/internal/vaults/ewe-studios-prod/audit',
      prodToken,
    );
    assert.equal(callerAudit.status, 403);

    const ownerAudit = await callWorker(
      mf,
      'GET',
      '/internal/vaults/ewe-studios-prod/audit?since_seq=0&limit=100',
      OWNER_TOKEN,
    );
    assert.equal(ownerAudit.status, 200);
    assert.equal(ownerAudit.json.vault, 'ewe-studios-prod');
    assert.ok(ownerAudit.json.events.length > 0);
    const actions = new Set(ownerAudit.json.events.map((evt) => evt.action));
    assert.ok(actions.has('vault.create'));
    assert.ok(actions.has('secret.put'));
    assert.ok(actions.has('secret.get'));
    assert.ok(actions.has('secret.resolve'));
    assert.ok(actions.has('token.create'));

    // Empty-allowlist revocation in ewe-studios-prod leaves ewe-studios-dev intact.
    assert.equal(
      (
        await callWorker(
          mf,
          'PUT',
          '/internal/vaults/ewe-studios-prod/secrets/ephemeral/temp_key',
          OWNER_TOKEN,
          { value: 'prod-temp-secret' },
        )
      ).status,
      200,
    );
    assert.equal(
      (
        await callWorker(
          mf,
          'PUT',
          '/internal/vaults/ewe-studios-dev/secrets/ephemeral/temp_key',
          OWNER_TOKEN,
          { value: 'dev-temp-secret' },
        )
      ).status,
      200,
    );

    const prodEphMint = await callWorker(
      mf,
      'POST',
      '/internal/vaults/ewe-studios-prod/tokens',
      OWNER_TOKEN,
      { subject: 'prod-ephemeral', access: { mode: 'selected', scopes: ['ephemeral'] } },
    );
    assert.equal(prodEphMint.status, 201);
    const prodEphToken = prodEphMint.json.token;
    const prodEphTokenId = prodEphMint.json.token_id;

    const devEphMint = await callWorker(
      mf,
      'POST',
      '/internal/vaults/ewe-studios-dev/tokens',
      OWNER_TOKEN,
      { subject: 'dev-ephemeral', access: { mode: 'selected', scopes: ['ephemeral'] } },
    );
    assert.equal(devEphMint.status, 201);
    const devEphToken = devEphMint.json.token;

    const delScope = await callWorker(
      mf,
      'DELETE',
      '/internal/vaults/ewe-studios-prod/scopes/ephemeral',
      OWNER_TOKEN,
    );
    assert.equal(delScope.status, 200);
    assert.equal(delScope.json.deleted_secrets, 1);
    assert.deepEqual(delScope.json.revoked_token_ids, [prodEphTokenId]);

    const prodAfterRevoke = await callWorker(
      mf,
      'GET',
      '/internal/vaults/ewe-studios-prod/secrets/ephemeral/temp_key',
      prodEphToken,
    );
    assert.equal(prodAfterRevoke.status, 401);

    const devAfterRevoke = await callWorker(
      mf,
      'GET',
      '/internal/vaults/ewe-studios-dev/secrets/ephemeral/temp_key',
      devEphToken,
    );
    assert.equal(devAfterRevoke.status, 200);
    assert.equal(devAfterRevoke.json.value, 'dev-temp-secret');
    pass('8. Owner-only audit and empty-allowlist revocation enforced inside isolated SQLite DO');

    // 9. Independent KEK rotation: rotate ewe-studios-prod DO while leaving ewe-studios-dev DO untouched.
    await mf.dispose();
    mf = await createMiniflare(persistDir, {
      VAULT_OWNER_TOKEN: OWNER_TOKEN,
      VAULT_KEKS_JSON: JSON.stringify({
        'ewe-studios-dev': { active: KEK_DEV_V1, previous: [] },
        'ewe-studios-prod': { active: KEK_PROD_V2, previous: [KEK_PROD_V1] },
      }),
    });

    const callerMigrate = await callWorker(
      mf,
      'POST',
      '/internal/vaults/ewe-studios-prod/migrate',
      prodToken,
      {},
    );
    assert.equal(callerMigrate.status, 403);

    const migrateRes = await callWorker(
      mf,
      'POST',
      '/internal/vaults/ewe-studios-prod/migrate',
      OWNER_TOKEN,
      { migration_id: 'rot-prod-v1-to-v2', batch_size: 2 },
    );
    assert.equal(migrateRes.status, 200);
    assert.equal(migrateRes.json.migration.status, 'completed');
    assert.equal(migrateRes.json.migration.from_kek_id, KEK_PROD_V1.kek_id);
    assert.equal(migrateRes.json.migration.to_kek_id, KEK_PROD_V2.kek_id);
    assert.equal(migrateRes.json.migration.migrated_count, 4);

    // Restart with kek-prod-v1 completely removed.
    await mf.dispose();
    mf = await createMiniflare(persistDir, {
      VAULT_OWNER_TOKEN: OWNER_TOKEN,
      VAULT_KEKS_JSON: JSON.stringify({
        'ewe-studios-dev': { active: KEK_DEV_V1, previous: [] },
        'ewe-studios-prod': { active: KEK_PROD_V2, previous: [] },
      }),
    });

    const prodAfterRotate = await callWorker(mf, 'POST', '/caller/direct-do', null, {
      vault: 'ewe-studios-prod',
      method: 'GET',
      path: '/internal/vaults/ewe-studios-prod/secrets/prod/database_url',
      token: prodToken,
    });
    assert.equal(prodAfterRotate.status, 200);
    assert.equal(prodAfterRotate.json.value, 'postgres://prod-db.internal/app');

    const devAfterRotate = await callWorker(mf, 'POST', '/caller/resolve', null, {
      vault: 'ewe-studios-dev',
      manifest: SECRETS_TOML,
      env: 'dev',
      token: devToken,
    });
    assert.equal(devAfterRotate.status, 200);
    assert.equal(devAfterRotate.json.env.DATABASE_URL, 'postgres://dev-db.internal/app');

    const vaultsAfterRotate = await callWorker(mf, 'GET', '/internal/vaults', OWNER_TOKEN);
    assert.equal(vaultsAfterRotate.status, 200);
    const byName = Object.fromEntries(vaultsAfterRotate.json.vaults.map((v) => [v.name, v]));
    assert.equal(byName['ewe-studios-prod'].active_kek_id, KEK_PROD_V2.kek_id);
    assert.equal(byName['ewe-studios-dev'].active_kek_id, KEK_DEV_V1.kek_id);
    pass('9. Independent KEK rotation migrated ewe-studios-prod DO to kek-prod-v2 while leaving ewe-studios-dev DO on kek-dev-v1');

    console.log(`\nALL ${passed} SQLITE DURABLE OBJECT VAULT ACCEPTANCE TESTS PASSED`);
  } finally {
    if (mf) {
      await mf.dispose();
    }
    fs.rmSync(persistDir, { recursive: true, force: true });
  }
}

runTests().catch((err) => {
  console.error('TEST FAILED:', err);
  process.exit(1);
});
