// UI acceptance tests for cf-multitenant-auth-app on live Miniflare Worker.
// Verifies rendered HTML structure, zero external CDN dependencies, accessible
// tabs/forms/test-IDs, inbox token extraction patterns, and end-to-end UI API flows.
import assert from 'node:assert/strict';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const __filename = fileURLToPath(import.meta.url);
const __dirname = path.dirname(__filename);
const BASE_URL = 'http://localhost:8792';
const STRONG_PASS = 'ValidPass123!';
const SETUP_SECRET = 'demo-deployer-secret';

function extractCookieHeader(res) {
  const cookies =
    typeof res.headers.getSetCookie === 'function'
      ? res.headers.getSetCookie()
      : [res.headers.get('set-cookie')].filter(Boolean);
  return cookies.map((entry) => entry.split(';', 1)[0]).join('; ');
}

async function runUiTests() {
  const { Miniflare, convertV4MiniflareOptions } = await import('miniflare');

  const rawOptions = {
    modulesRoot: path.join(__dirname, 'build'),
    modules: [
      { type: 'ESModule', path: path.join(__dirname, 'build/index.js') },
      { type: 'CompiledWasm', path: path.join(__dirname, 'build/index_bg.wasm') },
    ],
    d1Databases: { DB: 'test-multitenant-ui-db' },
    bindings: {
      PLATFORM_SETUP_SECRET: SETUP_SECRET,
      EMAIL_FROM: 'auth@demo.local',
    },
    compatibilityDate: '2024-01-01',
  };
  const mf = new Miniflare(
    typeof convertV4MiniflareOptions === 'function'
      ? convertV4MiniflareOptions(rawOptions)
      : rawOptions,
  );

  let passed = 0;
  function pass(label) {
    passed += 1;
    console.log(`PASS [${passed}]: ${label}`);
  }

  async function req(method, urlPath, body = undefined, cookie = '') {
    const headers = { Origin: BASE_URL };
    if (cookie) headers.Cookie = cookie;
    const init = { method, headers, redirect: 'manual' };
    if (body !== undefined) {
      headers['Content-Type'] = 'application/json';
      init.body = JSON.stringify(body);
    }
    const res = await mf.dispatchFetch(`${BASE_URL}${urlPath}`, init);
    const text = await res.text();
    let json = {};
    try {
      json = text ? JSON.parse(text) : {};
    } catch {
      json = { raw: text };
    }
    return { status: res.status, res, text, json, cookie: extractCookieHeader(res) };
  }

  try {
    // 1. Rendered HTML root page checks (offline-safe, zero CDN, zero innerHTML XSS)
    const home = await req('GET', '/');
    assert.equal(home.status, 200);
    assert.ok((home.res.headers.get('content-type') || '').includes('text/html'));
    const html = home.text;

    assert.ok(!/<script[^>]+src=["']https?:/i.test(html), 'UI must not depend on external JS CDN');
    assert.ok(!/<link[^>]+href=["']https?:/i.test(html), 'UI must not depend on external CSS CDN');
    assert.ok(!html.includes('.innerHTML'), 'UI script must avoid innerHTML to prevent XSS');
    assert.ok(
      html.includes('[hidden] { display: none !important; }'),
      'UI CSS must enforce [hidden] { display: none !important; }',
    );
    pass('1. Root HTML serves cleanly with zero external CDN dependencies and no innerHTML');

    // 2. Verify all accessible tabs, panels, status bar, sidebar, and form controls exist
    const requiredIdsAndTestIds = [
      'data-testid="top-status-bar"',
      'data-testid="health-badge"',
      'data-testid="identity-badge"',
      'data-testid="superadmin-badge"',
      'data-testid="btn-sign-out"',
      'role="tablist"',
      'id="tab-auth"',
      'id="tab-ownership"',
      'id="tab-tenants"',
      'id="tab-invitations"',
      'id="panel-auth"',
      'id="panel-ownership"',
      'id="panel-tenants"',
      'id="panel-invitations"',
      'id="form-register"',
      'id="form-login"',
      'id="form-reset-request"',
      'id="form-reset-complete"',
      'id="form-passkey-register"',
      'id="form-passkey-login"',
      'id="form-magic-request"',
      'id="form-magic-verify"',
      'id="form-otp-request"',
      'id="form-otp-verify"',
      'id="btn-totp-start"',
      'id="form-totp-confirm"',
      'id="form-mfa-challenge"',
      'id="btn-fetch-discovery"',
      'id="btn-fetch-jwks"',
      'id="form-ownership-start"',
      'id="form-ownership-claim"',
      'id="form-tenant-create"',
      'id="tenants-list"',
      'id="form-tenant-owner"',
      'id="form-tenant-role"',
      'id="form-invite-create"',
      'id="form-invite-accept"',
      'id="form-invite-activate"',
      'id="form-members-list"',
      'id="form-cedar-authz"',
      'id="cedar-decision-banner"',
      'id="cedar-decision-json"',
      'id="outbox-list"',
      'id="audit-list"',
    ];
    for (const marker of requiredIdsAndTestIds) {
      assert.ok(html.includes(marker), `Missing required UI marker: ${marker}`);
    }
    pass('2. All 4 tabs, forms, Cedar tester, outbox panel, and audit panel markers present');

    // 3. Verify UI boot calls (/api/demo/health, /api/demo/me, /api/demo/outbox, /api/demo/audit, /api/demo/users, ownership)
    const [health, me, outbox, audit, users, ownership] = await Promise.all([
      req('GET', '/api/demo/health'),
      req('GET', '/api/demo/me'),
      req('GET', '/api/demo/outbox'),
      req('GET', '/api/demo/audit'),
      req('GET', '/api/demo/users'),
      req('GET', '/auth/v1/platform/ownership'),
    ]);
    assert.equal(health.status, 200);
    assert.equal(me.status, 200);
    assert.equal(me.json.authenticated, false);
    assert.equal(outbox.status, 200);
    assert.ok(Array.isArray(outbox.json.emails));
    assert.equal(audit.status, 200);
    assert.ok(Array.isArray(audit.json.logs));
    assert.equal(users.status, 200);
    assert.ok(Array.isArray(users.json.users));
    assert.equal(ownership.status, 200);
    assert.equal(ownership.json.state, 'open');
    pass('3. Initial UI boot endpoints all return valid JSON');

    // 4. Exercise exact UI quick-fill regexes against real D1 outbox emails
    const reg = await req('POST', '/auth/v1/users/register', {
      email: 'ui-owner@demo.test',
      password: STRONG_PASS,
      preferred_username: 'ui_owner',
    });
    assert.equal(reg.status, 200);

    const login = await req('POST', '/auth/v1/oidc/authorize', {
      email: 'ui-owner@demo.test',
      password: STRONG_PASS,
    });
    assert.equal(login.status, 202);
    const ownerCookie = login.cookie;

    // Verify /api/demo/users shows the registered user for quick-fill chips.
    const usersAfter = await req('GET', '/api/demo/users');
    assert.ok(usersAfter.json.users.some((u) => u.email === 'ui-owner@demo.test'));

    // Trigger ownership start, magic link, OTP, and password reset emails and verify UI regexes parse every one.
    await req('POST', '/auth/v1/platform/ownership/start', { secret: SETUP_SECRET }, ownerCookie);
    await req('POST', '/auth/v1/magic-link/request', { email: 'ui-owner@demo.test' });
    await req('POST', '/auth/v1/email-otp/request', { email: 'ui-owner@demo.test' });
    await req('POST', '/auth/v1/users/request_reset', { email: 'ui-owner@demo.test' });

    const outboxAfter = await req('GET', '/api/demo/outbox');
    const bodies = outboxAfter.json.emails.map((e) => e.text_body).join('\n---\n');
    const ownMatch = bodies.match(/Platform setup verification token:\s*([A-Za-z0-9_-]+)/);
    const mlMatch = bodies.match(/[?&]token=([A-Za-z0-9_-]+)/);
    const otpMatch = bodies.match(/verification code is:\s*(\d{6})/i);
    const resetCodeMatch = bodies.match(/Code:\s*([A-Za-z0-9_-]+)/);
    const resetUserMatch = bodies.match(/\/auth\/v1\/users\/([^/\s?]+)\/reset/);

    assert.ok(ownMatch, 'UI regex must extract ownership proof token');
    assert.ok(mlMatch, 'UI regex must extract magic link token');
    assert.ok(otpMatch, 'UI regex must extract 6-digit email OTP');
    assert.ok(resetCodeMatch && resetUserMatch, 'UI regex must extract password reset user ID and code');
    pass('4. UI Captured Email Inbox quick-fill regexes extract every token type cleanly');

    // 5. Complete UI Ownership -> Tenant -> Invitation -> Cedar Tester flow
    const claimed = await req(
      'POST',
      '/auth/v1/platform/ownership/claim',
      { token: ownMatch[1] },
      ownerCookie,
    );
    assert.equal(claimed.status, 200);

    const meOwner = await req('GET', '/api/demo/me', undefined, ownerCookie);
    assert.equal(meOwner.json.is_super_admin, true);

    const createdTenant = await req(
      'POST',
      '/auth/v1/tenants',
      { id: 'acme', subdomain: 'acme', name: 'Acme Demo' },
      ownerCookie,
    );
    assert.equal(createdTenant.status, 200);

    const appointed = await req(
      'POST',
      '/auth/v1/tenants/acme/owner',
      { account_id: reg.json.id },
      ownerCookie,
    );
    assert.equal(appointed.status, 200);

    const invited = await req(
      'POST',
      '/auth/v1/tenants/acme/invitations',
      { email: 'member@acme.test', role: 'ordinary_member' },
      ownerCookie,
    );
    assert.equal(invited.status, 200);

    const outboxInv = await req('GET', '/api/demo/outbox');
    const invMail = outboxInv.json.emails.find((e) => e.recipient === 'member@acme.test');
    assert.ok(invMail);
    const invTenantMatch = invMail.text_body.match(/invited to tenant\s+(\S+)\s+as/i);
    const invIdMatch = invMail.text_body.match(/Invitation ID:\s*(\S+)/i);
    const invProofMatch = invMail.text_body.match(/Mailbox proof:\s*(\S+)/i);
    assert.equal(invTenantMatch?.[1], 'acme');
    assert.ok(invIdMatch?.[1] && invProofMatch?.[1]);

    const accepted = await req('POST', '/auth/v1/tenants/acme/invitations/accept', {
      invitation_id: invIdMatch[1],
      proof: invProofMatch[1],
    });
    assert.equal(accepted.status, 200);

    const activated = await req('POST', '/auth/v1/tenants/acme/invitations/activate', {
      account_id: accepted.json.account_id,
      password: STRONG_PASS,
    });
    assert.equal(activated.status, 200);

    const grantSales = await req(
      'POST',
      '/api/demo/tenants/acme/grant-report',
      { account_id: accepted.json.account_id, report: 'sales' },
      ownerCookie,
    );
    assert.equal(grantSales.status, 200);

    const memberLogin = await req('POST', '/auth/v1/oidc/authorize', {
      email: 'member@acme.test',
      password: STRONG_PASS,
    });
    assert.equal(memberLogin.status, 202);

    const cedarSales = await req(
      'POST',
      '/auth/v1/tenants/acme/authorize',
      { report: 'sales' },
      memberLogin.cookie,
    );
    assert.equal(cedarSales.json.decision, 'allowed');

    const cedarPayroll = await req(
      'POST',
      '/auth/v1/tenants/acme/authorize',
      { report: 'payroll' },
      memberLogin.cookie,
    );
    assert.equal(cedarPayroll.json.decision, 'denied');

    const cedarCentral = await req(
      'POST',
      '/auth/v1/tenants/acme/authorize',
      { service: 'central_administration' },
      memberLogin.cookie,
    );
    assert.equal(cedarCentral.json.decision, 'denied');
    pass('5. Complete UI Ownership, Tenant, Invitation, and Cedar Authorization Tester flow');

    console.log(`\nALL UI ACCEPTANCE TESTS PASSED (${passed}/5 groups)`);
  } finally {
    await mf.dispose();
  }
}

runUiTests().catch((err) => {
  console.error('UI TEST FAILED:', err);
  process.exit(1);
});
