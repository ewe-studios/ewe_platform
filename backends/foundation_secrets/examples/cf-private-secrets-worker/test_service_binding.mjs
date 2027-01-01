// Multi-Worker Miniflare Service-Binding acceptance test for isolated named vaults.
import assert from 'node:assert/strict';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const __filename = fileURLToPath(import.meta.url);
const __dirname = path.dirname(__filename);

const OWNER_TOKEN = 'demo-vault-owner-token';
const KEK_DEV_V1 = { kek_id: 'kek-dev-v1', kek_hex: '11'.repeat(32) };
const KEK_PROD_V1 = { kek_id: 'kek-prod-v1', kek_hex: '22'.repeat(32) };
const KEK_PROD_V2 = { kek_id: 'kek-prod-v2', kek_hex: '33'.repeat(32) };

// Inline caller Worker that talks to `secrets-vault` only over `env.SECRETS`.
const CALLER_WORKER_SCRIPT = `
export default {
  async fetch(request, env) {
    const url = new URL(request.url);
    if (url.pathname === '/caller/resolve') {
      const payload = await request.json();
      const body = payload.format === 'toml'
        ? { manifest_toml: payload.manifest, env: payload.env }
        : { manifest_yaml: payload.manifest, env: payload.env };
      const headers = { 'Content-Type': 'application/json' };
      if (payload.token) {
        headers.Authorization = 'Bearer ' + payload.token;
      }
      const target = 'https://internal/internal/vaults/' + encodeURIComponent(payload.vault) + '/secrets/resolve';
      const res = await env.SECRETS.fetch(target, {
        method: 'POST',
        headers,
        body: JSON.stringify(body),
      });
      const text = await res.text();
      return new Response(text, {
        status: res.status,
        headers: { 'Content-Type': 'application/json' },
      });
    }

    // Forward any other path directly over the private SECRETS Service Binding.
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
        compatibilityDate: '2024-01-01',
        serviceBindings: {
          SECRETS: 'secrets-vault',
        },
      },
      {
        name: 'secrets-vault',
        modulesRoot: path.join(__dirname, 'build'),
        modules: [
          { type: 'ESModule', path: path.join(__dirname, 'build/index.js') },
          { type: 'CompiledWasm', path: path.join(__dirname, 'build/index_bg.wasm') },
        ],
        d1Databases: { DB: 'test-secrets-vault-db' },
        bindings: vaultBindings,
        compatibilityDate: '2024-01-01',
      },
    ],
  };
  const options =
    typeof convertV4MiniflareOptions === 'function'
      ? {
          ...convertV4MiniflareOptions(rawOptions),
          resourcePersistencePath: persistDir,
        }
      : { ...rawOptions, d1Persist: persistDir };
  return new Miniflare(options);
}

async function callBinding(mf, method, urlPath, token = null, body = undefined) {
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
  const persistDir = fs.mkdtempSync(path.join(os.tmpdir(), 'cf-private-secrets-d1-'));
  let passed = 0;
  function pass(label) {
    passed += 1;
    console.log(`PASS [${passed}]: ${label}`);
  }

  let mf = null;
  try {
    // -----------------------------------------------------------------------
    // 1. Verify wrangler.toml enforces private Service-Binding-only exposure.
    // -----------------------------------------------------------------------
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
      !activeLines.some((line) => /^(\[\[)?routes\b/.test(line) || /^route\s*=/.test(line)),
      'wrangler.toml must define zero public routes',
    );
    assert.ok(
      !activeLines.some((line) => /^(\[\[)?custom_domains\b/.test(line)),
      'wrangler.toml must define zero custom_domains',
    );
    pass('1. wrangler.toml enforces workers_dev = false with zero public routes or custom domains');

    const secretsToml = fs.readFileSync(path.join(__dirname, 'secrets.toml'), 'utf8');
    const secretsYaml = fs.readFileSync(path.join(__dirname, 'secrets.yaml'), 'utf8');

    // Phase 1: Start secrets-vault with separate KEKs for acme-dev and acme-prod.
    mf = await createMiniflare(persistDir, {
      VAULT_OWNER_TOKEN: OWNER_TOKEN,
      VAULT_KEKS_JSON: JSON.stringify({
        'acme-dev': { active: KEK_DEV_V1, previous: [] },
        'acme-prod': { active: KEK_PROD_V1, previous: [] },
      }),
    });

    // -----------------------------------------------------------------------
    // 2. Owner provisions TWO isolated vaults (`acme-dev` and `acme-prod`)
    //    and confirms two separate D1 tables exist in sqlite_master.
    // -----------------------------------------------------------------------
    const createDev = await callBinding(mf, 'POST', '/internal/vaults', OWNER_TOKEN, {
      name: 'acme-dev',
      environment: 'dev',
      active_kek_id: KEK_DEV_V1.kek_id,
    });
    assert.equal(createDev.status, 201);
    assert.equal(createDev.json.table_name, 'secret_vault_acme_dev');

    const createProd = await callBinding(mf, 'POST', '/internal/vaults', OWNER_TOKEN, {
      name: 'acme-prod',
      environment: 'prod',
      active_kek_id: KEK_PROD_V1.kek_id,
    });
    assert.equal(createProd.status, 201);
    assert.equal(createProd.json.table_name, 'secret_vault_acme_prod');

    const listVaults = await callBinding(mf, 'GET', '/internal/vaults', OWNER_TOKEN);
    assert.equal(listVaults.status, 200);
    assert.deepEqual(
      listVaults.json.vaults.map((v) => v.name),
      ['acme-dev', 'acme-prod'],
    );

    // Inspect D1 directly to verify two physical isolated SQL tables exist.
    const d1 = await mf.getD1Database('DB', 'secrets-vault');
    const master = await d1
      .prepare(
        "SELECT name FROM sqlite_master WHERE type = 'table' AND substr(name, 1, 13) = 'secret_vault_' ORDER BY name ASC",
      )
      .all();
    const vaultTables = master.results.map((row) => row.name);
    assert.deepEqual(vaultTables, ['secret_vault_acme_dev', 'secret_vault_acme_prod']);
    pass(
      '2. Owner provisioned acme-dev and acme-prod with two isolated D1 tables in sqlite_master',
    );

    // -----------------------------------------------------------------------
    // 3. Unauthenticated call over env.SECRETS fails closed with 401;
    //    non-/internal/* routes fail closed with 404.
    // -----------------------------------------------------------------------
    const unauth = await callBinding(mf, 'GET', '/internal/vaults/acme-prod/secrets/prod');
    assert.equal(unauth.status, 401);

    const publicPath = await callBinding(mf, 'GET', '/public/health', OWNER_TOKEN);
    assert.equal(publicPath.status, 404);
    pass('3. Unauthenticated Service-Binding call returns 401 and non-internal path returns 404');

    // Seed isolated secrets into acme-dev and acme-prod.
    const devSeeds = [
      ['shared', 'api_url', 'https://api.dev.internal'],
      ['shared', 'signing_key', 'dev-shared-signing-key'],
      ['dev', 'database_url', 'postgres://dev-db.internal/app'],
      ['dev', 'signing_key', 'dev-signing-override'],
    ];
    for (const [scope, name, value] of devSeeds) {
      const putRes = await callBinding(
        mf,
        'PUT',
        `/internal/vaults/acme-dev/secrets/${scope}/${name}`,
        OWNER_TOKEN,
        { value, tags: ['env:dev'] },
      );
      assert.equal(putRes.status, 200, `failed to seed acme-dev ${scope}/${name}`);
      assert.equal(putRes.json.meta.kek_id, KEK_DEV_V1.kek_id);
    }

    const prodSeeds = [
      ['shared', 'api_url', 'https://api.prod.internal'],
      ['shared', 'signing_key', 'prod-shared-signing-key'],
      ['prod', 'database_url', 'postgres://prod-db.internal/app'],
      ['prod', 'signing_key', 'prod-signing-override'],
    ];
    for (const [scope, name, value] of prodSeeds) {
      const putRes = await callBinding(
        mf,
        'PUT',
        `/internal/vaults/acme-prod/secrets/${scope}/${name}`,
        OWNER_TOKEN,
        { value, tags: ['env:prod', 'tier:critical'] },
      );
      assert.equal(putRes.status, 200, `failed to seed acme-prod ${scope}/${name}`);
      assert.equal(putRes.json.meta.kek_id, KEK_PROD_V1.kek_id);
    }

    // Mint separate vault-scoped tokens for acme-dev and acme-prod.
    const mintDev = await callBinding(mf, 'POST', '/internal/vaults/acme-dev/tokens', OWNER_TOKEN, {
      subject: 'caller-dev',
      access: { mode: 'selected', scopes: ['shared', 'dev'] },
    });
    assert.equal(mintDev.status, 201);
    const devToken = mintDev.json.token;

    const mintProd = await callBinding(
      mf,
      'POST',
      '/internal/vaults/acme-prod/tokens',
      OWNER_TOKEN,
      {
        subject: 'caller-prod',
        access: { mode: 'selected', scopes: ['shared', 'prod'] },
      },
    );
    assert.equal(mintProd.status, 201);
    const prodToken = mintProd.json.token;

    // -----------------------------------------------------------------------
    // 4. Cross-vault isolation: acme-dev token is DENIED on acme-prod!
    // -----------------------------------------------------------------------
    const crossRead = await callBinding(
      mf,
      'GET',
      '/internal/vaults/acme-prod/secrets/prod/database_url',
      devToken,
    );
    assert.equal(crossRead.status, 403);

    const crossResolve = await callBinding(mf, 'POST', '/caller/resolve', null, {
      vault: 'acme-prod',
      format: 'toml',
      manifest: secretsToml,
      env: 'prod',
      token: devToken,
    });
    assert.equal(crossResolve.status, 403);
    pass('4. Cross-vault isolation denied acme-dev token on acme-prod with 403');

    // -----------------------------------------------------------------------
    // 5. Environment lock: resolving acme-prod with env = "dev" FAILS CLOSED (403)!
    // -----------------------------------------------------------------------
    const envLockRes = await callBinding(mf, 'POST', '/caller/resolve', null, {
      vault: 'acme-prod',
      format: 'toml',
      manifest: secretsToml,
      env: 'dev',
      token: prodToken,
    });
    assert.equal(envLockRes.status, 403);
    assert.ok(
      typeof envLockRes.json.error === 'string' &&
        envLockRes.json.error.includes('environment mismatch'),
      `expected environment mismatch error, got: ${JSON.stringify(envLockRes.json)}`,
    );
    pass('5. Vault environment lock rejected env="dev" against acme-prod with 403');

    // -----------------------------------------------------------------------
    // 6. caller-worker resolves BOTH secrets.toml and secrets.yaml for
    //    env=prod against acme-prod and env=dev against acme-dev.
    // -----------------------------------------------------------------------
    const resolveProdToml = await callBinding(mf, 'POST', '/caller/resolve', null, {
      vault: 'acme-prod',
      format: 'toml',
      manifest: secretsToml,
      env: 'prod',
      token: prodToken,
    });
    assert.equal(resolveProdToml.status, 200);
    assert.deepEqual(resolveProdToml.json.env, {
      API_URL: 'https://api.prod.internal',
      DATABASE_URL: 'postgres://prod-db.internal/app',
      SIGNING_KEY: 'prod-signing-override',
    });

    const resolveProdYaml = await callBinding(mf, 'POST', '/caller/resolve', null, {
      vault: 'acme-prod',
      format: 'yaml',
      manifest: secretsYaml,
      env: 'prod',
      token: prodToken,
    });
    assert.equal(resolveProdYaml.status, 200);
    assert.deepEqual(resolveProdYaml.json.env, resolveProdToml.json.env);

    const resolveDevToml = await callBinding(mf, 'POST', '/caller/resolve', null, {
      vault: 'acme-dev',
      format: 'toml',
      manifest: secretsToml,
      env: 'dev',
      token: devToken,
    });
    assert.equal(resolveDevToml.status, 200);
    assert.deepEqual(resolveDevToml.json.env, {
      API_URL: 'https://api.dev.internal',
      DATABASE_URL: 'postgres://dev-db.internal/app',
      SIGNING_KEY: 'dev-signing-override',
    });

    const resolveDevYaml = await callBinding(mf, 'POST', '/caller/resolve', null, {
      vault: 'acme-dev',
      format: 'yaml',
      manifest: secretsYaml,
      env: 'dev',
      token: devToken,
    });
    assert.equal(resolveDevYaml.status, 200);
    assert.deepEqual(resolveDevYaml.json.env, resolveDevToml.json.env);
    pass('6. caller-worker resolved secrets.toml and secrets.yaml for prod (acme-prod) and dev (acme-dev)');

    // -----------------------------------------------------------------------
    // 7. Missing mapped secret in manifest fails closed with zero partial leak.
    // -----------------------------------------------------------------------
    const missingManifestToml = `
[shared]
API_URL = "shared/api_url"

[prod]
vault = "acme-prod"
DATABASE_URL = "prod/database_url"
MISSING_KEY = "prod/does_not_exist"
`;
    const missingRes = await callBinding(mf, 'POST', '/caller/resolve', null, {
      vault: 'acme-prod',
      format: 'toml',
      manifest: missingManifestToml,
      env: 'prod',
      token: prodToken,
    });
    assert.equal(missingRes.status, 404);
    assert.equal(missingRes.json.env, undefined, 'failed resolve must leak zero partial secrets');
    assert.ok(
      typeof missingRes.json.error === 'string' && missingRes.json.error.includes('MISSING_KEY'),
      `expected missing mapped secret error, got: ${JSON.stringify(missingRes.json)}`,
    );
    pass('7. Missing mapped secret fails closed with 404 and zero partial leak');

    // -----------------------------------------------------------------------
    // 8. Owner-only audit: caller-worker gets 403; owner gets 200 with
    //    vault-tagged audit events for acme-prod.
    // -----------------------------------------------------------------------
    const callerAudit = await callBinding(
      mf,
      'GET',
      '/internal/vaults/acme-prod/audit',
      prodToken,
    );
    assert.equal(callerAudit.status, 403);

    const ownerAudit = await callBinding(
      mf,
      'GET',
      '/internal/vaults/acme-prod/audit?since_seq=0&limit=100',
      OWNER_TOKEN,
    );
    assert.equal(ownerAudit.status, 200);
    assert.equal(ownerAudit.json.vault, 'acme-prod');
    assert.ok(ownerAudit.json.events.length > 0);
    assert.ok(
      ownerAudit.json.events.every((evt) => evt.vault === 'acme-prod'),
      'every audit event must belong to acme-prod',
    );
    const actions = new Set(ownerAudit.json.events.map((evt) => evt.action));
    assert.ok(actions.has('vault.create'), 'audit stream must record vault.create');
    assert.ok(actions.has('secret.put'), 'audit stream must record secret.put');
    assert.ok(actions.has('secret.get'), 'audit stream must record secret.get');
    assert.ok(actions.has('secret.resolve'), 'audit stream must record secret.resolve');
    assert.ok(actions.has('token.create'), 'audit stream must record token.create');
    pass('8. Owner-only audit denied caller-worker (403) and returned vault-tagged events to owner (200)');

    // -----------------------------------------------------------------------
    // 9. Empty-allowlist automatic token revocation on
    //    DELETE /internal/vaults/acme-prod/scopes/ephemeral.
    // -----------------------------------------------------------------------
    const putProdEph = await callBinding(
      mf,
      'PUT',
      '/internal/vaults/acme-prod/secrets/ephemeral/temp_key',
      OWNER_TOKEN,
      { value: 'temporary-prod-secret' },
    );
    assert.equal(putProdEph.status, 200);

    const putDevEph = await callBinding(
      mf,
      'PUT',
      '/internal/vaults/acme-dev/secrets/ephemeral/temp_key',
      OWNER_TOKEN,
      { value: 'temporary-dev-secret' },
    );
    assert.equal(putDevEph.status, 200);

    const mintProdEph = await callBinding(
      mf,
      'POST',
      '/internal/vaults/acme-prod/tokens',
      OWNER_TOKEN,
      {
        subject: 'ephemeral-prod-worker',
        access: { mode: 'selected', scopes: ['ephemeral'] },
      },
    );
    assert.equal(mintProdEph.status, 201);
    const prodEphToken = mintProdEph.json.token;
    const prodEphTokenId = mintProdEph.json.token_id;

    const mintDevEph = await callBinding(
      mf,
      'POST',
      '/internal/vaults/acme-dev/tokens',
      OWNER_TOKEN,
      {
        subject: 'ephemeral-dev-worker',
        access: { mode: 'selected', scopes: ['ephemeral'] },
      },
    );
    assert.equal(mintDevEph.status, 201);
    const devEphToken = mintDevEph.json.token;

    const delScope = await callBinding(
      mf,
      'DELETE',
      '/internal/vaults/acme-prod/scopes/ephemeral',
      OWNER_TOKEN,
    );
    assert.equal(delScope.status, 200);
    assert.equal(delScope.json.deleted_secrets, 1);
    assert.deepEqual(delScope.json.revoked_token_ids, [prodEphTokenId]);

    const prodEphAfter = await callBinding(
      mf,
      'GET',
      '/internal/vaults/acme-prod/secrets/ephemeral/temp_key',
      prodEphToken,
    );
    assert.equal(prodEphAfter.status, 401);

    // Sibling acme-dev ephemeral token and secret are completely unaffected!
    const devEphAfter = await callBinding(
      mf,
      'GET',
      '/internal/vaults/acme-dev/secrets/ephemeral/temp_key',
      devEphToken,
    );
    assert.equal(devEphAfter.status, 200);
    assert.equal(devEphAfter.json.value, 'temporary-dev-secret');
    pass('9. Deleting ephemeral scope in acme-prod revoked only the acme-prod token and kept acme-dev intact');

    // -----------------------------------------------------------------------
    // 10. Independent KEK rotation: rotate ONLY acme-prod (kek-prod-v1 -> kek-prod-v2)
    //     while leaving acme-dev completely untouched on kek-dev-v1!
    // -----------------------------------------------------------------------
    await mf.dispose();
    mf = await createMiniflare(persistDir, {
      VAULT_OWNER_TOKEN: OWNER_TOKEN,
      VAULT_KEKS_JSON: JSON.stringify({
        'acme-dev': { active: KEK_DEV_V1, previous: [] },
        'acme-prod': { active: KEK_PROD_V2, previous: [KEK_PROD_V1] },
      }),
    });

    // Service caller cannot invoke POST /internal/vaults/acme-prod/migrate.
    const callerMigrate = await callBinding(
      mf,
      'POST',
      '/internal/vaults/acme-prod/migrate',
      prodToken,
      {},
    );
    assert.equal(callerMigrate.status, 403);

    // Owner runs crash-resumable VaultMigration across all 4 secrets in acme-prod.
    const migrateRes = await callBinding(
      mf,
      'POST',
      '/internal/vaults/acme-prod/migrate',
      OWNER_TOKEN,
      {
        migration_id: 'rot-prod-v1-to-v2',
        batch_size: 2,
      },
    );
    assert.equal(migrateRes.status, 200);
    assert.equal(migrateRes.json.vault, 'acme-prod');
    assert.equal(migrateRes.json.migration.status, 'completed');
    assert.equal(migrateRes.json.migration.from_kek_id, KEK_PROD_V1.kek_id);
    assert.equal(migrateRes.json.migration.to_kek_id, KEK_PROD_V2.kek_id);
    assert.equal(migrateRes.json.migration.migrated_count, 4);

    // Restart with kek-prod-v1 COMPLETELY REMOVED (acme-prod has ONLY kek-prod-v2;
    // acme-dev still has ONLY kek-dev-v1).
    await mf.dispose();
    mf = await createMiniflare(persistDir, {
      VAULT_OWNER_TOKEN: OWNER_TOKEN,
      VAULT_KEKS_JSON: JSON.stringify({
        'acme-dev': { active: KEK_DEV_V1, previous: [] },
        'acme-prod': { active: KEK_PROD_V2, previous: [] },
      }),
    });

    const prodAfterRotate = await callBinding(mf, 'POST', '/caller/resolve', null, {
      vault: 'acme-prod',
      format: 'toml',
      manifest: secretsToml,
      env: 'prod',
      token: prodToken,
    });
    assert.equal(prodAfterRotate.status, 200);
    assert.deepEqual(prodAfterRotate.json.env, {
      API_URL: 'https://api.prod.internal',
      DATABASE_URL: 'postgres://prod-db.internal/app',
      SIGNING_KEY: 'prod-signing-override',
    });

    const devAfterRotate = await callBinding(mf, 'POST', '/caller/resolve', null, {
      vault: 'acme-dev',
      format: 'toml',
      manifest: secretsToml,
      env: 'dev',
      token: devToken,
    });
    assert.equal(devAfterRotate.status, 200);
    assert.deepEqual(devAfterRotate.json.env, {
      API_URL: 'https://api.dev.internal',
      DATABASE_URL: 'postgres://dev-db.internal/app',
      SIGNING_KEY: 'dev-signing-override',
    });

    const vaultsAfterRotate = await callBinding(mf, 'GET', '/internal/vaults', OWNER_TOKEN);
    assert.equal(vaultsAfterRotate.status, 200);
    const byName = Object.fromEntries(vaultsAfterRotate.json.vaults.map((v) => [v.name, v]));
    assert.equal(byName['acme-prod'].active_kek_id, KEK_PROD_V2.kek_id);
    assert.equal(byName['acme-dev'].active_kek_id, KEK_DEV_V1.kek_id);

    const auditAfterRotate = await callBinding(
      mf,
      'GET',
      '/internal/vaults/acme-prod/audit?since_seq=0&limit=100',
      OWNER_TOKEN,
    );
    assert.equal(auditAfterRotate.status, 200);
    assert.ok(
      auditAfterRotate.json.events.some((evt) => evt.action === 'vault.migrate'),
      'audit stream must record vault.migrate',
    );
    pass(
      '10. Independent KEK rotation migrated acme-prod to kek-prod-v2 while leaving acme-dev untouched on kek-dev-v1',
    );

    console.log(`\nALL ${passed} NAMED-VAULT SERVICE-BINDING ACCEPTANCE TESTS PASSED`);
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
