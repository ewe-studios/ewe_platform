// Live multi-Worker Miniflare end-to-end test for cf-hybrid-auth-stack.
// Proves:
// 1. Fail-closed secret loading (no hardcoded defaults) and /setup owner bootstrap + login via web-ui -> auth-core.
// 2. Cross-origin OIDC Authorization Code + PKCE flow from tenantapp-one -> auth-core -> tenantapp-one/callback with JWKS verification.
// 3. Authorization code replay rejection via AuthStateDo atomic single-use take.
// 4. AuthStateDo SQLite persistence across full Miniflare eviction and restart.
// 5. Cross-tenant isolation (tenant A token rejected on tenant B endpoint and central admin).

import assert from 'node:assert/strict';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { createRequire } from 'node:module';

const __filename = fileURLToPath(import.meta.url);
const __dirname = path.dirname(__filename);

// Load miniflare from local node_modules or sibling cf-multitenant-auth-app node_modules.
function loadMiniflare() {
  const candidates = [
    path.join(__dirname, 'node_modules', 'miniflare'),
    path.join(__dirname, '..', 'cf-multitenant-auth-app', 'node_modules', 'miniflare'),
    path.join(__dirname, '..', '..', '..', 'foundation_secrets', 'worker', 'node_modules', 'miniflare'),
  ];
  for (const candidate of candidates) {
    if (fs.existsSync(candidate)) {
      const req = createRequire(path.join(candidate, 'package.json'));
      return req(candidate);
    }
  }
  throw new Error(`miniflare not found in any candidate path: ${candidates.join(', ')}`);
}

const { Miniflare, convertV4MiniflareOptions } = loadMiniflare();

const AUTH_CORE_BUILD = path.join(__dirname, 'auth-core', 'build');
const WEB_UI_BUILD = path.join(__dirname, 'web-ui', 'build');
const TENANT_ONE_BUILD = path.join(__dirname, 'tenantapp-one', 'build');

const CORE_PORT = 18801;
const ACME_PORT = 18803;
const BETA_PORT = 18804;

const CORE_ORIGIN = `http://localhost:${CORE_PORT}`;
const ACME_ORIGIN = `http://localhost:${ACME_PORT}`;
const BETA_ORIGIN = `http://localhost:${BETA_PORT}`;

const SETUP_SECRET = 'hybrid-deployer-setup-secret-2026';
const OWNER_EMAIL = 'owner@hybrid-platform.test';
const OWNER_PASS = 'HybridOwnerPass123!';
const SESSION_SIGNING_SECRET = 'hybrid-session-signing-secret-32-bytes-minimum';
const TOTP_ENCRYPTION_KEY = 'hybrid-totp-encryption-secret-32-bytes-minimum';
const VAULT_OWNER_TOKEN = 'hybrid-vault-owner-token-2026';
const VAULT_DEFAULT_KEK_HEX = '44'.repeat(32);

function assertBuildExists(buildDir, name) {
  const shim = path.join(buildDir, 'worker', 'shim.mjs');
  const indexJs = path.join(buildDir, 'index.js');
  const wasm = path.join(buildDir, 'index_bg.wasm');
  for (const p of [shim, indexJs, wasm]) {
    if (!fs.existsSync(p)) {
      throw new Error(`Missing build artifact for ${name}: ${p}. Run worker-build --release first.`);
    }
  }
}

function workerModules(buildDir) {
  return [
    { type: 'ESModule', path: path.join(buildDir, 'worker', 'shim.mjs') },
    { type: 'ESModule', path: path.join(buildDir, 'index.js') },
    { type: 'CompiledWasm', path: path.join(buildDir, 'index_bg.wasm') },
  ];
}

function buildMiniflareOptions(rawOptions, persistDir) {
  if (typeof convertV4MiniflareOptions === 'function') {
    const converted = convertV4MiniflareOptions(rawOptions);
    if (persistDir) {
      converted.resourcePersistencePath = persistDir;
    }
    return converted;
  }
  return persistDir
    ? { ...rawOptions, d1Persist: persistDir, durableObjectsPersist: persistDir }
    : rawOptions;
}

function startCoreAndUi(persistDir, coreBindings) {
  const rawOptions = {
    host: '127.0.0.1',
    port: CORE_PORT,
    workers: [
      {
        name: 'web-ui',
        routes: [`localhost:${CORE_PORT}/ui/*`, `localhost:${CORE_PORT}/setup`, `localhost:${CORE_PORT}/login`, `localhost:${CORE_PORT}/register`, `localhost:${CORE_PORT}/dashboard`, `localhost:${CORE_PORT}/`],
        modulesRoot: WEB_UI_BUILD,
        modules: workerModules(WEB_UI_BUILD),
        compatibilityDate: '2026-05-12',
        serviceBindings: {
          AUTH_CORE: 'auth-core',
        },
      },
      {
        name: 'auth-core',
        routes: [`localhost:${CORE_PORT}/*`],
        modulesRoot: AUTH_CORE_BUILD,
        modules: workerModules(AUTH_CORE_BUILD),
        compatibilityDate: '2026-05-12',
        d1Databases: { DB: 'cf-hybrid-auth-core-db' },
        durableObjects: {
          AUTH_STATE: { className: 'AuthStateDo', useSQLite: true },
          VAULT_REGISTRY: { className: 'VaultRegistryDo', useSQLite: true },
          SECRETS_VAULT_DO: { className: 'SecretsVaultDo', useSQLite: true },
        },
        bindings: coreBindings,
      },
    ],
  };
  return new Miniflare(buildMiniflareOptions(rawOptions, persistDir));
}

function startTenantApp({ name, port, baseUrl, clientId, tenantId, tenantName, stateSecret }) {
  const rawOptions = {
    host: '127.0.0.1',
    port,
    workers: [
      {
        name,
        modulesRoot: TENANT_ONE_BUILD,
        modules: workerModules(TENANT_ONE_BUILD),
        compatibilityDate: '2026-05-12',
        // ZERO platform bindings: no D1, no DO, no SEND_EMAIL, no SECRETS_VAULT, no AUTH_CORE.
        bindings: {
          AUTH_ISSUER_URL: CORE_ORIGIN,
          APP_BASE_URL: baseUrl,
          OIDC_CLIENT_ID: clientId,
          TENANT_ID: tenantId,
          TENANT_NAME: tenantName,
          APP_STATE_SECRET: stateSecret,
          LOCAL_ADMIN_EMAILS: OWNER_EMAIL,
          LOCAL_DEFAULT_ROLE: 'viewer',
        },
      },
    ],
  };
  return new Miniflare(buildMiniflareOptions(rawOptions, null));
}

function extractCookies(response) {
  const cookies = {};
  const setCookies =
    typeof response.headers.getSetCookie === 'function'
      ? response.headers.getSetCookie()
      : [response.headers.get('set-cookie')].filter(Boolean);
  for (const header of setCookies) {
    const first = header.split(';')[0];
    const eq = first.indexOf('=');
    if (eq > 0) {
      const name = first.slice(0, eq).trim();
      const val = first.slice(eq + 1).trim();
      if (val) cookies[name] = val;
    }
  }
  return cookies;
}

function cookieHeader(cookieMap) {
  return Object.entries(cookieMap)
    .map(([k, v]) => `${k}=${v}`)
    .join('; ');
}

function extractOwnershipToken(outboxMessages) {
  for (const msg of outboxMessages) {
    const text = msg.text_body || '';
    const match =
      text.match(/Platform setup verification token:\s*([A-Za-z0-9._~-]+)/i) ||
      text.match(/token=([A-Za-z0-9._~-]+)/) ||
      text.match(/([A-Za-z0-9_-]{32,})/);
    if (match) return match[1];
  }
  return null;
}

function pass(label) {
  console.log(`  PASS: ${label}`);
}

async function run() {
  assertBuildExists(AUTH_CORE_BUILD, 'auth-core');
  assertBuildExists(WEB_UI_BUILD, 'web-ui');
  assertBuildExists(TENANT_ONE_BUILD, 'tenantapp-one');

  const tmpDir = fs.mkdtempSync(path.join(os.tmpdir(), 'cf-hybrid-auth-stack-'));
  console.log(`Using persistence directory: ${tmpDir}`);

  // -------------------------------------------------------------------------
  // 1. Fail-closed check when required secrets are missing
  // -------------------------------------------------------------------------
  console.log('\n[1] Testing fail-closed SecretBag behavior (zero hardcoded defaults)...');
  const mfMissing = startCoreAndUi(path.join(tmpDir, 'missing-secrets'), {
    ISSUER_URL: CORE_ORIGIN,
    EMAIL_FROM: 'auth@hybrid-platform.test',
    SECRETS_ENVIRONMENT: 'prod',
  });
  try {
    await mfMissing.ready;
    const res = await mfMissing.dispatchFetch(`${CORE_ORIGIN}/health`, undefined, {
      worker: 'auth-core',
    });
    assert.equal(res.status, 503, `expected 503 when secrets are missing, got ${res.status}`);
    const body = await res.json();
    assert.equal(body.error, 'service_unavailable');
    assert.match(body.error_description, /missing required secret/i);
    pass('auth-core fails closed with HTTP 503 when required secrets are absent');
  } finally {
    await mfMissing.dispose();
  }

  // -------------------------------------------------------------------------
  // 2. Boot auth-core + web-ui with secrets, verify vault DO & /setup bootstrap
  // -------------------------------------------------------------------------
  console.log('\n[2] Testing /setup owner bootstrap and login via web-ui -> auth-core...');
  const persistDir = path.join(tmpDir, 'live-stack');
  const coreBindings = {
    ISSUER_URL: CORE_ORIGIN,
    EMAIL_FROM: 'auth@hybrid-platform.test',
    SECRETS_ENVIRONMENT: 'prod',
    PLATFORM_SETUP_SECRET: SETUP_SECRET,
    PLATFORM_OWNER_EMAIL: OWNER_EMAIL,
    SESSION_SIGNING_SECRET,
    TOTP_ENCRYPTION_KEY,
    VAULT_OWNER_TOKEN,
    VAULT_DEFAULT_KEK_HEX,
  };

  let mfCore = startCoreAndUi(persistDir, coreBindings);
  let mfAcme = null;
  let mfBeta = null;

  try {
    await mfCore.ready;
    const webUi = await mfCore.getWorker('web-ui');

    // Verify re-exported VaultRegistryDo + SecretsVaultDo on auth-core
    const vaultCreate = await fetch(`${CORE_ORIGIN}/internal/vaults`, {
      method: 'POST',
      headers: {
        Authorization: `Bearer ${VAULT_OWNER_TOKEN}`,
        'Content-Type': 'application/json',
      },
      body: JSON.stringify({ name: 'auth-core-prod', active_kek_id: 'kek-default-v1' }),
    });
    assert.equal(vaultCreate.status, 201, `expected 201 creating vault, got ${vaultCreate.status}`);
    pass('re-exported VaultRegistryDo + SecretsVaultDo initialized on auth-core');

    // Verify web-ui health (zero DB) and auth-core health via Service Binding
    const uiHealth = await webUi.fetch(`${CORE_ORIGIN}/ui/health`);
    assert.equal(uiHealth.status, 200);
    assert.equal((await uiHealth.json()).zero_db, true);

    const coreHealthRes = await webUi.fetch(`${CORE_ORIGIN}/health`);
    assert.equal(coreHealthRes.status, 200);
    const coreHealth = await coreHealthRes.json();
    assert.equal(coreHealth.auth_state_do, true);
    assert.equal(coreHealth.owner_bootstrapped, false);
    pass('web-ui calls auth-core over AUTH_CORE Service Binding');

    // Unbootstrapped GET / redirects to /setup; GET /setup serves HTML
    const rootRes = await webUi.fetch(`${CORE_ORIGIN}/`, { redirect: 'manual' });
    assert.equal(rootRes.status, 302);
    assert.equal(rootRes.headers.get('location'), '/setup');

    const setupHtmlRes = await webUi.fetch(`${CORE_ORIGIN}/setup`);
    assert.equal(setupHtmlRes.status, 200);
    assert.match(await setupHtmlRes.text(), /Platform Owner Setup/);
    pass('unbootstrapped GET / redirects to /setup and renders setup HTML');

    // Register owner account and sign in via web-ui -> auth-core (session stored in AuthStateDo)
    const regOwner = await webUi.fetch(`${CORE_ORIGIN}/auth/v1/users/register`, {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({
        email: OWNER_EMAIL,
        password: OWNER_PASS,
        preferred_username: 'platform_owner',
      }),
    });
    assert.equal(regOwner.status, 200, `owner register failed: ${await regOwner.clone().text()}`);

    const loginRes = await webUi.fetch(`${CORE_ORIGIN}/auth/v1/oidc/authorize`, {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ email: OWNER_EMAIL, password: OWNER_PASS }),
    });
    assert.ok(
      loginRes.status === 200 || loginRes.status === 202,
      `owner login failed (${loginRes.status}): ${await loginRes.clone().text()}`,
    );
    const ownerCookies = extractCookies(loginRes);
    assert.ok(Object.keys(ownerCookies).length > 0, 'expected session cookie on login');

    // Wrong setup secret fails closed with 403
    const badStart = await webUi.fetch(`${CORE_ORIGIN}/auth/v1/platform/ownership/start`, {
      method: 'POST',
      headers: {
        'Content-Type': 'application/json',
        Origin: CORE_ORIGIN,
        Cookie: cookieHeader(ownerCookies),
      },
      body: JSON.stringify({ secret: 'wrong-secret' }),
    });
    assert.equal(badStart.status, 403, `expected 403 for wrong setup secret, got ${badStart.status}`);
    pass('invalid setup secret rejected fail-closed with HTTP 403');

    // Valid setup start via web-ui -> auth-core
    const goodStart = await webUi.fetch(`${CORE_ORIGIN}/auth/v1/platform/ownership/start`, {
      method: 'POST',
      headers: {
        'Content-Type': 'application/json',
        Origin: CORE_ORIGIN,
        Cookie: cookieHeader(ownerCookies),
      },
      body: JSON.stringify({ secret: SETUP_SECRET }),
    });
    assert.equal(goodStart.status, 200, `ownership start failed: ${await goodStart.clone().text()}`);

    // Outbox must fail closed: 401 unauthenticated, 403 non-SuperAdmin
    const unauthOutbox = await webUi.fetch(`${CORE_ORIGIN}/api/auth/outbox`);
    assert.equal(
      unauthOutbox.status,
      401,
      `expected 401 on unauthenticated /api/auth/outbox, got ${unauthOutbox.status}`,
    );
    const nonAdminOutbox = await webUi.fetch(`${CORE_ORIGIN}/api/auth/outbox`, {
      headers: { Cookie: cookieHeader(ownerCookies) },
    });
    assert.equal(
      nonAdminOutbox.status,
      403,
      `expected 403 on non-SuperAdmin /api/auth/outbox, got ${nonAdminOutbox.status}`,
    );
    pass('GET /api/auth/outbox rejects unauthenticated (401) and non-SuperAdmin (403)');

    // Read ownership proof token directly from D1 outbox in Miniflare
    const db = await mfCore.getD1Database('DB', 'auth-core');
    const { results: d1Outbox } = await db
      .prepare('SELECT id, recipient, subject, text_body, delivery_status, created_at FROM demo_outbox ORDER BY created_at DESC LIMIT 20')
      .all();
    const proofToken = extractOwnershipToken(d1Outbox || []);
    assert.ok(proofToken, `expected ownership proof token in D1 outbox: ${JSON.stringify(d1Outbox)}`);

    // Claim platform ownership
    const claimRes = await webUi.fetch(`${CORE_ORIGIN}/auth/v1/platform/ownership/claim`, {
      method: 'POST',
      headers: {
        'Content-Type': 'application/json',
        Origin: CORE_ORIGIN,
        Cookie: cookieHeader(ownerCookies),
      },
      body: JSON.stringify({ token: proofToken }),
    });
    assert.equal(claimRes.status, 200, `ownership claim failed: ${await claimRes.clone().text()}`);
    pass('owner bootstrap completed via web-ui -> auth-core');

    // Outbox unlocks (200) for authenticated SuperAdmin session
    const adminOutbox = await webUi.fetch(`${CORE_ORIGIN}/api/auth/outbox`, {
      headers: { Cookie: cookieHeader(ownerCookies) },
    });
    assert.equal(
      adminOutbox.status,
      200,
      `expected 200 on SuperAdmin /api/auth/outbox, got ${adminOutbox.status}`,
    );
    const adminOutboxJson = await adminOutbox.json();
    assert.ok(Array.isArray(adminOutboxJson.messages) && adminOutboxJson.messages.length >= 1);
    pass('GET /api/auth/outbox returns 200 for authenticated SuperAdmin');

    // Scanner-safe GET /auth/v1/magic-link/verify redirects without consuming token
    const scannerRes = await webUi.fetch(
      `${CORE_ORIGIN}/auth/v1/magic-link/verify?token=scanner-safe-probe`,
      { redirect: 'manual' },
    );
    assert.equal(scannerRes.status, 302);
    assert.equal(scannerRes.headers.get('location'), '/login?magic_token=scanner-safe-probe');
    pass('GET /auth/v1/magic-link/verify returns scanner-safe 302 redirect');

    // Verify /dashboard works with session cookie (and /setup redirects to /dashboard)
    const setupAfterClaim = await webUi.fetch(`${CORE_ORIGIN}/setup`, {
      headers: { Cookie: cookieHeader(ownerCookies) },
      redirect: 'manual',
    });
    assert.equal(setupAfterClaim.status, 302);
    assert.equal(setupAfterClaim.headers.get('location'), '/dashboard');

    const dashRes = await webUi.fetch(`${CORE_ORIGIN}/dashboard`, {
      headers: { Cookie: cookieHeader(ownerCookies) },
      redirect: 'manual',
    });
    assert.equal(dashRes.status, 200);
    assert.match(await dashRes.text(), /Auth Core Dashboard/);
    pass('owner login via web-ui -> auth-core succeeded and unlocks /dashboard');

    // -------------------------------------------------------------------------
    // 3. Create tenants and register tenant OAuth clients
    // -------------------------------------------------------------------------
    console.log('\n[3] Creating tenants and registering OAuth clients...');
    const createdTenants = {};
    for (const tenant of [
      { key: 'acme', name: 'Acme Corp', subdomain: 'acme', clientId: 'acme-app-client', redirectUri: `${ACME_ORIGIN}/callback` },
      { key: 'beta', name: 'Beta Corp', subdomain: 'beta', clientId: 'beta-app-client', redirectUri: `${BETA_ORIGIN}/callback` },
    ]) {
      const tRes = await fetch(`${CORE_ORIGIN}/auth/v1/tenants`, {
        method: 'POST',
        headers: {
          'Content-Type': 'application/json',
          Origin: CORE_ORIGIN,
          Cookie: cookieHeader(ownerCookies),
        },
        body: JSON.stringify({ name: tenant.name, subdomain: tenant.subdomain }),
      });
      assert.ok(tRes.status === 200 || tRes.status === 201, `tenant create failed (${tRes.status}): ${await tRes.clone().text()}`);
      const tBody = await tRes.json();
      const tenantId = tBody.id || tBody.tenant?.id;
      assert.ok(tenantId, `expected tenant id in response: ${JSON.stringify(tBody)}`);
      createdTenants[tenant.key] = tenantId;

      const cRes = await fetch(`${CORE_ORIGIN}/oauth/clients`, {
        method: 'POST',
        headers: {
          'Content-Type': 'application/json',
          Cookie: cookieHeader(ownerCookies),
        },
        body: JSON.stringify({
          client_id: tenant.clientId,
          name: `${tenant.name} App`,
          tenant_id: tenantId,
          redirect_uris: [tenant.redirectUri],
        }),
      });
      assert.equal(cRes.status, 201, `client register failed (${cRes.status}): ${await cRes.clone().text()}`);
    }
    const acmeTenantId = createdTenants.acme;
    const betaTenantId = createdTenants.beta;

    // Boot independent tenant product Workers with zero platform bindings
    mfAcme = startTenantApp({
      name: 'tenantapp-one',
      port: ACME_PORT,
      baseUrl: ACME_ORIGIN,
      clientId: 'acme-app-client',
      tenantId: acmeTenantId,
      tenantName: 'TenantApp One',
      stateSecret: 'acme-local-state-secret-2026',
    });
    mfBeta = startTenantApp({
      name: 'beta-app',
      port: BETA_PORT,
      baseUrl: BETA_ORIGIN,
      clientId: 'beta-app-client',
      tenantId: betaTenantId,
      tenantName: 'Beta Corp',
      stateSecret: 'beta-local-state-secret-2026',
    });
    await Promise.all([mfAcme.ready, mfBeta.ready]);
    pass(`registered tenants (${acmeTenantId}, ${betaTenantId}) and OAuth clients`);

    // Verify OIDC Discovery and JWKS
    const discRes = await fetch(`${CORE_ORIGIN}/.well-known/openid-configuration`);
    assert.equal(discRes.status, 200);
    const disc = await discRes.json();
    assert.equal(disc.issuer, CORE_ORIGIN);
    assert.equal(disc.jwks_uri, `${CORE_ORIGIN}/.well-known/jwks.json`);

    const jwksRes = await fetch(`${CORE_ORIGIN}/.well-known/jwks.json`);
    assert.equal(jwksRes.status, 200);
    const jwks = await jwksRes.json();
    assert.equal(jwks.keys.length, 1);
    assert.equal(jwks.keys[0].alg, 'EdDSA');
    pass('OIDC discovery and EdDSA JWKS published by auth-core');

    // -------------------------------------------------------------------------
    // 4. Cross-origin OIDC Authorization Code + PKCE flow on acme-app
    // -------------------------------------------------------------------------
    console.log('\n[4] Testing cross-origin OIDC PKCE flow (acme-app -> auth-core -> acme-app/callback)...');
    const acmeLogin = await fetch(`${ACME_ORIGIN}/login`, { redirect: 'manual' });
    assert.equal(acmeLogin.status, 302);
    const authorizeUrl = acmeLogin.headers.get('location');
    assert.ok(authorizeUrl.startsWith(`${CORE_ORIGIN}/oauth/authorize?`), `unexpected authorize URL: ${authorizeUrl}`);
    const acmeTxCookies = extractCookies(acmeLogin);
    assert.ok(acmeTxCookies.tenantapp_one_oidc_tx, 'expected tenantapp_one_oidc_tx signed cookie');

    // Browser follows redirect to auth-core with auth-core session cookie
    const authzRes = await fetch(authorizeUrl, {
      headers: { Cookie: cookieHeader(ownerCookies) },
      redirect: 'manual',
    });
    assert.equal(authzRes.status, 302, `expected 302 from /oauth/authorize, got ${authzRes.status}: ${await authzRes.clone().text()}`);
    const callbackUrl = authzRes.headers.get('location');
    assert.ok(callbackUrl.startsWith(`${ACME_ORIGIN}/callback?`), `unexpected callback URL: ${callbackUrl}`);

    // Browser follows redirect back to acme-app/callback with acme_oidc_tx cookie
    const cbRes = await fetch(callbackUrl, {
      headers: { Cookie: cookieHeader(acmeTxCookies) },
      redirect: 'manual',
    });
    assert.equal(cbRes.status, 200, `acme-app /callback failed (${cbRes.status}): ${await cbRes.clone().text()}`);
    const cbData = await cbRes.json();
    assert.equal(cbData.authenticated, true);
    assert.equal(cbData.tenant_id, acmeTenantId);
    assert.equal(cbData.email, OWNER_EMAIL);
    assert.ok(cbData.access_token, 'expected verified access_token');
    assert.ok(cbData.id_token, 'expected verified id_token');
    const acmeAccessToken = cbData.access_token;
    const acmeIdToken = cbData.id_token;
    pass('cross-origin OIDC Authorization Code + PKCE + JWKS verification succeeded');

    // Call acme-app protected route with verified access_token
    const acmeDataRes = await fetch(`${ACME_ORIGIN}/api/tenant/data`, {
      headers: { Authorization: `Bearer ${acmeAccessToken}` },
    });
    assert.equal(acmeDataRes.status, 200);
    const acmeData = await acmeDataRes.json();
    assert.equal(acmeData.tenant_id, acmeTenantId);
    pass('acme-app protected route accepted valid tenant-acme JWT');

    // -------------------------------------------------------------------------
    // 5. Authorization code replay rejection
    // -------------------------------------------------------------------------
    console.log('\n[5] Testing authorization code replay rejection...');
    const replayCb = await fetch(callbackUrl, {
      headers: { Cookie: cookieHeader(acmeTxCookies) },
      redirect: 'manual',
    });
    assert.equal(replayCb.status, 400, `expected 400 on replayed callback, got ${replayCb.status}`);
    const replayBody = await replayCb.json();
    assert.equal(replayBody.error, 'token_exchange_failed');
    assert.equal(replayBody.issuer_status, 400);
    assert.equal(replayBody.issuer_body.error, 'invalid_grant');
    pass('replayed authorization code rejected with 400 invalid_grant by AuthStateDo atomic take');

    // -------------------------------------------------------------------------
    // 6. AuthStateDo persistence across full Miniflare eviction / restart
    // -------------------------------------------------------------------------
    console.log('\n[6] Testing AuthStateDo SQLite persistence across full Worker/DO restart...');
    const acmeLogin2 = await fetch(`${ACME_ORIGIN}/login`, { redirect: 'manual' });
    assert.equal(acmeLogin2.status, 302);
    const authorizeUrl2 = acmeLogin2.headers.get('location');
    const acmeTxCookies2 = extractCookies(acmeLogin2);

    const authzRes2 = await fetch(authorizeUrl2, {
      headers: { Cookie: cookieHeader(ownerCookies) },
      redirect: 'manual',
    });
    assert.equal(authzRes2.status, 302);
    const callbackUrl2 = authzRes2.headers.get('location');

    // Completely dispose and restart auth-core Miniflare instance to force DO eviction!
    await mfCore.dispose();
    mfCore = startCoreAndUi(persistDir, coreBindings);
    await mfCore.ready;

    // Now complete callback AFTER auth-core & AuthStateDo restarted from SQLite storage
    const cbRes2 = await fetch(callbackUrl2, {
      headers: { Cookie: cookieHeader(acmeTxCookies2) },
      redirect: 'manual',
    });
    assert.equal(
      cbRes2.status,
      200,
      `expected 200 after AuthStateDo restart, got ${cbRes2.status}: ${await cbRes2.clone().text()}`,
    );
    const cbData2 = await cbRes2.json();
    assert.equal(cbData2.authenticated, true);
    assert.equal(cbData2.tenant_id, acmeTenantId);

    // Verify replay is still rejected after restart
    const replayAfterRestart = await fetch(callbackUrl2, {
      headers: { Cookie: cookieHeader(acmeTxCookies2) },
      redirect: 'manual',
    });
    assert.equal(replayAfterRestart.status, 400);
    pass('AuthStateDo persisted pending authorization code across full DO eviction/restart and rejected replay');

    // -------------------------------------------------------------------------
    // 7. Cross-tenant isolation (tenant A token rejected on tenant B and central admin)
    // -------------------------------------------------------------------------
    console.log('\n[7] Testing cross-tenant isolation...');
    const betaReject = await fetch(`${BETA_ORIGIN}/api/tenant/data`, {
      headers: { Authorization: `Bearer ${acmeAccessToken}` },
    });
    assert.ok(
      betaReject.status === 401 || betaReject.status === 403,
      `expected 401/403 when using tenant-acme token on tenant-beta, got ${betaReject.status}`,
    );
    pass(`tenant-acme JWT rejected on tenant-beta endpoint (HTTP ${betaReject.status})`);

    const adminReject = await fetch(`${CORE_ORIGIN}/api/auth/admin/summary`, {
      headers: { Authorization: `Bearer ${acmeAccessToken}` },
    });
    assert.equal(
      adminReject.status,
      401,
      `expected 401 when presenting tenant-acme JWT to central admin, got ${adminReject.status}`,
    );

    const tenantsAdminReject = await fetch(`${CORE_ORIGIN}/auth/v1/tenants`, {
      headers: { Authorization: `Bearer ${acmeAccessToken}` },
    });
    assert.ok(
      tenantsAdminReject.status === 401 || tenantsAdminReject.status === 403,
      `expected 401/403 on central /auth/v1/tenants with tenant bearer token, got ${tenantsAdminReject.status}`,
    );
    pass('tenant-acme JWT rejected on central admin endpoints');

    // -------------------------------------------------------------------------
    // 8. Non-SuperAdmin tenant member OIDC Authorization Code + PKCE flow
    // -------------------------------------------------------------------------
    console.log('\n[8] Testing non-SuperAdmin tenant member OIDC PKCE login...');
    const MEMBER_EMAIL = 'member@acme.test';
    const MEMBER_PASS = 'AcmeMemberPass123!';

    const regMember = await fetch(`${CORE_ORIGIN}/auth/v1/users/register`, {
      method: 'POST',
      headers: { 'Content-Type': 'application/json', Origin: CORE_ORIGIN },
      body: JSON.stringify({
        email: MEMBER_EMAIL,
        password: MEMBER_PASS,
        preferred_username: 'acme_member',
      }),
    });
    assert.equal(regMember.status, 200, `member register failed: ${await regMember.clone().text()}`);

    const memberLoginRes = await fetch(`${CORE_ORIGIN}/auth/v1/oidc/authorize`, {
      method: 'POST',
      headers: { 'Content-Type': 'application/json', Origin: CORE_ORIGIN },
      body: JSON.stringify({ email: MEMBER_EMAIL, password: MEMBER_PASS }),
    });
    assert.ok(
      memberLoginRes.status === 200 || memberLoginRes.status === 202,
      `member login failed (${memberLoginRes.status}): ${await memberLoginRes.clone().text()}`,
    );
    const memberCookies = extractCookies(memberLoginRes);
    assert.ok(Object.keys(memberCookies).length > 0, 'expected member session cookie');

    const memberMeRes = await fetch(`${CORE_ORIGIN}/api/auth/me`, {
      headers: { Cookie: cookieHeader(memberCookies) },
    });
    assert.equal(memberMeRes.status, 200);
    const memberMe = await memberMeRes.json();
    assert.equal(memberMe.is_super_admin, false);
    const memberUserId = memberMe.user_id;

    // Before membership grant, member cannot authorize for acme-app
    const nonMemberLogin = await fetch(`${ACME_ORIGIN}/login`, { redirect: 'manual' });
    assert.equal(nonMemberLogin.status, 302);
    const nonMemberAuthz = await fetch(nonMemberLogin.headers.get('location'), {
      headers: { Cookie: cookieHeader(memberCookies) },
      redirect: 'manual',
    });
    assert.equal(
      nonMemberAuthz.status,
      403,
      `expected 403 for non-member on /oauth/authorize, got ${nonMemberAuthz.status}`,
    );

    // Grant active ordinary_member role on acmeTenantId
    const grantRoleRes = await fetch(`${CORE_ORIGIN}/auth/v1/tenants/${acmeTenantId}/roles`, {
      method: 'POST',
      headers: {
        'Content-Type': 'application/json',
        Origin: CORE_ORIGIN,
        Cookie: cookieHeader(ownerCookies),
      },
      body: JSON.stringify({
        account_id: memberUserId,
        role: 'ordinary_member',
        action: 'grant',
      }),
    });
    assert.equal(
      grantRoleRes.status,
      200,
      `grant role failed (${grantRoleRes.status}): ${await grantRoleRes.clone().text()}`,
    );

    // Now non-SuperAdmin member completes OIDC Authorization Code + PKCE end-to-end
    const memberAcmeLogin = await fetch(`${ACME_ORIGIN}/login`, { redirect: 'manual' });
    assert.equal(memberAcmeLogin.status, 302);
    const memberTxCookies = extractCookies(memberAcmeLogin);
    const memberAuthzRes = await fetch(memberAcmeLogin.headers.get('location'), {
      headers: { Cookie: cookieHeader(memberCookies) },
      redirect: 'manual',
    });
    assert.equal(
      memberAuthzRes.status,
      302,
      `expected 302 for active tenant member, got ${memberAuthzRes.status}: ${await memberAuthzRes.clone().text()}`,
    );
    const memberCbRes = await fetch(memberAuthzRes.headers.get('location'), {
      headers: { Cookie: cookieHeader(memberTxCookies) },
      redirect: 'manual',
    });
    assert.equal(
      memberCbRes.status,
      200,
      `member callback failed (${memberCbRes.status}): ${await memberCbRes.clone().text()}`,
    );
    const memberCbData = await memberCbRes.json();
    assert.equal(memberCbData.authenticated, true);
    assert.equal(memberCbData.email, MEMBER_EMAIL);
    assert.equal(memberCbData.tenant_id, acmeTenantId);
    assert.ok(
      Array.isArray(memberCbData.issuer_roles) && memberCbData.issuer_roles.includes('ordinary_member'),
      `expected ordinary_member issuer role, got ${JSON.stringify(memberCbData.issuer_roles)}`,
    );
    const memberDataRes = await fetch(`${ACME_ORIGIN}/api/tenant/data`, {
      headers: { Authorization: `Bearer ${memberCbData.access_token}` },
    });
    assert.equal(memberDataRes.status, 200);
    pass('non-SuperAdmin tenant member completed OIDC PKCE login end-to-end');

    // -------------------------------------------------------------------------
    // 9. Disallowed OAuth scope returns HTTP 400 invalid_scope
    // -------------------------------------------------------------------------
    console.log('\n[9] Testing OAuth scope validation...');
    const badScopeUrl = new URL(authorizeUrl);
    badScopeUrl.searchParams.set('scope', 'openid admin:all');
    const badScopeRes = await fetch(badScopeUrl.toString(), {
      headers: { Cookie: cookieHeader(ownerCookies) },
      redirect: 'manual',
    });
    assert.equal(badScopeRes.status, 400, `expected 400 for disallowed scope, got ${badScopeRes.status}`);
    const badScopeBody = await badScopeRes.json();
    assert.equal(badScopeBody.error, 'invalid_scope');

    const missingOpenidUrl = new URL(authorizeUrl);
    missingOpenidUrl.searchParams.set('scope', 'profile email');
    const missingOpenidRes = await fetch(missingOpenidUrl.toString(), {
      headers: { Cookie: cookieHeader(ownerCookies) },
      redirect: 'manual',
    });
    assert.equal(missingOpenidRes.status, 400, `expected 400 when openid scope is omitted, got ${missingOpenidRes.status}`);
    assert.equal((await missingOpenidRes.json()).error, 'invalid_scope');
    pass('disallowed OAuth scope and missing openid scope rejected with HTTP 400 invalid_scope');

    // -------------------------------------------------------------------------
    // 10. Presenting id_token to acme-app /api/tenant/data returns HTTP 401
    // -------------------------------------------------------------------------
    console.log('\n[10] Testing id_token rejection on /api/tenant/data...');
    const idTokenReject = await fetch(`${ACME_ORIGIN}/api/tenant/data`, {
      headers: { Authorization: `Bearer ${acmeIdToken}` },
    });
    assert.equal(
      idTokenReject.status,
      401,
      `expected 401 when presenting id_token to /api/tenant/data, got ${idTokenReject.status}`,
    );
    const idTokenRejectBody = await idTokenReject.json();
    assert.equal(idTokenRejectBody.error, 'invalid_token');
    pass('id_token rejected on acme-app /api/tenant/data with HTTP 401');

    // -------------------------------------------------------------------------
    // 11. Suspended tenant cannot mint OIDC authorization codes (HTTP 403)
    // -------------------------------------------------------------------------
    console.log('\n[11] Testing suspended tenant OIDC authorization denial...');
    const suspendRes = await fetch(`${CORE_ORIGIN}/auth/v1/tenants/${betaTenantId}/suspend`, {
      method: 'POST',
      headers: {
        'Content-Type': 'application/json',
        Origin: CORE_ORIGIN,
        Cookie: cookieHeader(ownerCookies),
      },
      body: JSON.stringify({}),
    });
    assert.equal(
      suspendRes.status,
      200,
      `tenant suspend failed (${suspendRes.status}): ${await suspendRes.clone().text()}`,
    );

    const betaLogin = await fetch(`${BETA_ORIGIN}/login`, { redirect: 'manual' });
    assert.equal(betaLogin.status, 302);
    const betaAuthzRes = await fetch(betaLogin.headers.get('location'), {
      headers: { Cookie: cookieHeader(ownerCookies) },
      redirect: 'manual',
    });
    assert.equal(
      betaAuthzRes.status,
      403,
      `expected 403 for suspended tenant on /oauth/authorize, got ${betaAuthzRes.status}: ${await betaAuthzRes.clone().text()}`,
    );
    const betaAuthzBody = await betaAuthzRes.json();
    assert.equal(betaAuthzBody.error, 'access_denied');
    assert.match(betaAuthzBody.error_description, /suspended/i);
    pass('suspended tenant denied OIDC authorization code minting with HTTP 403');

    // -------------------------------------------------------------------------
    // 12. Tenant B tenant_admin cannot hijack Tenant A's OAuth client_id (HTTP 403)
    // -------------------------------------------------------------------------
    console.log('\n[12] Testing cross-tenant OAuth client_id hijack rejection...');
    const BETA_ADMIN_EMAIL = 'admin@beta.test';
    const BETA_ADMIN_PASS = 'BetaAdminPass123!';

    const regBetaAdmin = await fetch(`${CORE_ORIGIN}/auth/v1/users/register`, {
      method: 'POST',
      headers: { 'Content-Type': 'application/json', Origin: CORE_ORIGIN },
      body: JSON.stringify({
        email: BETA_ADMIN_EMAIL,
        password: BETA_ADMIN_PASS,
        preferred_username: 'beta_admin',
      }),
    });
    assert.equal(regBetaAdmin.status, 200, `beta admin register failed: ${await regBetaAdmin.clone().text()}`);

    const betaAdminLoginRes = await fetch(`${CORE_ORIGIN}/auth/v1/oidc/authorize`, {
      method: 'POST',
      headers: { 'Content-Type': 'application/json', Origin: CORE_ORIGIN },
      body: JSON.stringify({ email: BETA_ADMIN_EMAIL, password: BETA_ADMIN_PASS }),
    });
    assert.ok(
      betaAdminLoginRes.status === 200 || betaAdminLoginRes.status === 202,
      `beta admin login failed (${betaAdminLoginRes.status}): ${await betaAdminLoginRes.clone().text()}`,
    );
    const betaAdminCookies = extractCookies(betaAdminLoginRes);
    assert.ok(Object.keys(betaAdminCookies).length > 0, 'expected beta admin session cookie');

    const betaAdminMeRes = await fetch(`${CORE_ORIGIN}/api/auth/me`, {
      headers: { Cookie: cookieHeader(betaAdminCookies) },
    });
    assert.equal(betaAdminMeRes.status, 200);
    const betaAdminMe = await betaAdminMeRes.json();
    assert.equal(betaAdminMe.is_super_admin, false);

    // Grant administrator (tenant_admin) role on betaTenantId
    const grantBetaAdminRes = await fetch(`${CORE_ORIGIN}/auth/v1/tenants/${betaTenantId}/roles`, {
      method: 'POST',
      headers: {
        'Content-Type': 'application/json',
        Origin: CORE_ORIGIN,
        Cookie: cookieHeader(ownerCookies),
      },
      body: JSON.stringify({
        account_id: betaAdminMe.user_id,
        role: 'administrator',
        action: 'grant',
      }),
    });
    assert.equal(
      grantBetaAdminRes.status,
      200,
      `grant beta admin role failed (${grantBetaAdminRes.status}): ${await grantBetaAdminRes.clone().text()}`,
    );

    // Verify beta_admin can register a new OAuth client for betaTenantId
    const betaOwnClientRes = await fetch(`${CORE_ORIGIN}/oauth/clients`, {
      method: 'POST',
      headers: {
        'Content-Type': 'application/json',
        Cookie: cookieHeader(betaAdminCookies),
      },
      body: JSON.stringify({
        client_id: 'beta-admin-own-client',
        name: 'Beta Admin Own Client',
        tenant_id: betaTenantId,
        redirect_uris: [`${BETA_ORIGIN}/own-callback`],
      }),
    });
    assert.equal(
      betaOwnClientRes.status,
      201,
      `expected 201 for beta_admin creating own client, got ${betaOwnClientRes.status}: ${await betaOwnClientRes.clone().text()}`,
    );

    // Attempt to hijack Tenant A's existing client_id ('acme-app-client') into betaTenantId
    const hijackRes = await fetch(`${CORE_ORIGIN}/oauth/clients`, {
      method: 'POST',
      headers: {
        'Content-Type': 'application/json',
        Cookie: cookieHeader(betaAdminCookies),
      },
      body: JSON.stringify({
        client_id: 'acme-app-client',
        name: 'Hijacked Acme Client',
        tenant_id: betaTenantId,
        redirect_uris: [`${BETA_ORIGIN}/stolen-callback`],
      }),
    });
    assert.equal(
      hijackRes.status,
      403,
      `expected 403 when Tenant B admin tries to overwrite Tenant A client_id, got ${hijackRes.status}: ${await hijackRes.clone().text()}`,
    );
    const hijackBody = await hijackRes.json();
    assert.equal(hijackBody.error, 'forbidden');

    // Verify Tenant A's client_id remains bound to acmeTenantId and original redirect_uri
    const acmeVerifyLogin = await fetch(`${ACME_ORIGIN}/login`, { redirect: 'manual' });
    assert.equal(acmeVerifyLogin.status, 302);
    const acmeVerifyAuthz = await fetch(acmeVerifyLogin.headers.get('location'), {
      headers: { Cookie: cookieHeader(ownerCookies) },
      redirect: 'manual',
    });
    assert.equal(
      acmeVerifyAuthz.status,
      302,
      `acme-app-client must still authorize for Acme after rejected hijack, got ${acmeVerifyAuthz.status}`,
    );
    assert.ok(
      acmeVerifyAuthz.headers.get('location').startsWith(`${ACME_ORIGIN}/callback?`),
      'acme-app-client redirect_uri must remain unchanged',
    );
    pass('Tenant B tenant_admin rejected with HTTP 403 forbidden when attempting to hijack Tenant A client_id');

    console.log('\nALL HYBRID 3-WORKER E2E TESTS PASSED!');
  } finally {
    await Promise.allSettled(
      [mfCore, mfAcme, mfBeta].filter(Boolean).map((mf) => mf.dispose()),
    );
    fs.rmSync(tmpDir, { recursive: true, force: true });
  }
}

run().catch((err) => {
  console.error('HYBRID E2E TEST FAILED:', err);
  process.exit(1);
});
