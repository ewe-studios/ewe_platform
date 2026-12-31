// UI acceptance tests for cf-multitenant-auth-app on live Miniflare Worker.
// Verifies separated /login, /register, /dashboard routes, zero external CDN
// dependencies, zero innerHTML XSS, light-mode design craft rules, and end-to-end
// UI API flows for all 4 auth methods and all dashboard sections.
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

function assertCleanHtml(html, label) {
  assert.ok(!/<script[^>]+src=["']https?:/i.test(html), `${label} must not depend on external JS CDN`);
  assert.ok(!/<link[^>]+href=["']https?:/i.test(html), `${label} must not depend on external CSS CDN`);
  assert.ok(!html.includes('.innerHTML'), `${label} must avoid innerHTML to prevent XSS`);
  assert.ok(
    html.includes('[hidden] { display: none !important; }'),
    `${label} CSS must enforce [hidden] { display: none !important; }`,
  );
  assert.ok(!/[\u{1F300}-\u{1FAFF}]/u.test(html), `${label} must use SVG icons, never emoji`);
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
      EMAIL_FROM: 'auth@ewetumo.com',
    },
    compatibilityDate: '2026-05-12',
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
    // 1. Unauthenticated route redirects: / -> /login and /dashboard -> /login
    const rootUnauth = await req('GET', '/');
    assert.equal(rootUnauth.status, 302);
    assert.equal(rootUnauth.res.headers.get('location'), '/login');

    const dashUnauth = await req('GET', '/dashboard');
    assert.equal(dashUnauth.status, 302);
    assert.equal(dashUnauth.res.headers.get('location'), '/login');
    pass('1. Unauthenticated / and /dashboard redirect with HTTP 302 to /login');

    // 2. Dedicated /login HTML structure, 4 auth methods, constellation showcase, and zero inbox drawer
    const loginRes = await req('GET', '/login');
    assert.equal(loginRes.status, 200);
    assert.ok((loginRes.res.headers.get('content-type') || '').includes('text/html'));
    assertCleanHtml(loginRes.text, '/login');

    for (const marker of [
      'Sign in to Foundation Auth',
      'data-testid="auth-email"',
      'role="tablist"',
      'data-testid="method-password"',
      'data-testid="method-passkey"',
      'data-testid="method-magic"',
      'data-testid="method-otp"',
      'data-testid="form-login-password"',
      'data-testid="form-login-passkey"',
      'data-testid="form-login-magic-request"',
      'data-testid="form-login-magic-verify"',
      'data-testid="form-login-otp-request"',
      'data-testid="form-login-otp-verify"',
      'data-testid="form-login-mfa"',
      'data-testid="btn-forgot-toggle"',
      'href="/register"',
      'Identity, Multi-Tenancy &amp; Policy.',
      'Cedar RBAC',
    ]) {
      assert.ok(loginRes.text.includes(marker), `Missing /login marker: ${marker}`);
    }
    for (const forbidden of [
      'Captured Email Inbox',
      '/api/demo/outbox',
      'inbox-drawer',
      'btn-toggle-inbox',
    ]) {
      assert.ok(!loginRes.text.includes(forbidden), `/login must not contain ${forbidden}`);
    }
    pass('2. Dedicated /login page renders cleanly with all 4 sign-in methods, constellation, and zero outbox drawer');

    // 3. Dedicated /register HTML structure, independent 4-method forms, and zero inbox drawer
    const regRes = await req('GET', '/register');
    assert.equal(regRes.status, 200);
    assert.ok((regRes.res.headers.get('content-type') || '').includes('text/html'));
    assertCleanHtml(regRes.text, '/register');

    for (const marker of [
      'Create your account',
      'data-testid="auth-email"',
      'role="tablist"',
      'data-testid="method-password"',
      'data-testid="method-passkey"',
      'data-testid="method-magic"',
      'data-testid="method-otp"',
      'data-testid="form-register-password"',
      'data-testid="form-register-passkey"',
      'data-testid="reg-passkey-name"',
      'data-testid="btn-register-passkey"',
      'data-testid="form-register-magic-request"',
      'data-testid="form-register-magic-verify"',
      'data-testid="form-register-otp-request"',
      'data-testid="form-register-otp-verify"',
      'href="/login"',
    ]) {
      assert.ok(regRes.text.includes(marker), `Missing /register marker: ${marker}`);
    }
    for (const forbidden of [
      'Captured Email Inbox',
      '/api/demo/outbox',
      'inbox-drawer',
      'btn-toggle-inbox',
    ]) {
      assert.ok(!regRes.text.includes(forbidden), `/register must not contain ${forbidden}`);
    }
    pass('3. Dedicated /register page renders cleanly with independent forms and zero outbox drawer');

    // 4. Register + sign in, then verify authenticated / -> /dashboard redirect and /dashboard HTML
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

    const rootAuth = await req('GET', '/', undefined, ownerCookie);
    assert.equal(rootAuth.status, 302);
    assert.equal(rootAuth.res.headers.get('location'), '/dashboard');

    const dashRes = await req('GET', '/dashboard', undefined, ownerCookie);
    assert.equal(dashRes.status, 200);
    assert.ok((dashRes.res.headers.get('content-type') || '').includes('text/html'));
    assertCleanHtml(dashRes.text, '/dashboard');

    for (const marker of [
      'data-testid="top-status-bar"',
      'data-testid="health-badge"',
      'data-testid="identity-badge"',
      'data-testid="superadmin-badge"',
      'data-testid="btn-sign-out"',
      'data-testid="nav-overview"',
      'data-testid="nav-ownership"',
      'data-testid="nav-tenants"',
      'data-testid="nav-members"',
      'data-testid="nav-invitations"',
      'data-testid="nav-inbox" hidden',
      'data-testid="btn-bell-inbox" hidden',
      'data-testid="bell-count" hidden',
      'data-testid="kpi-audit-pill"',
      'data-testid="section-inbox" hidden',
      'data-testid="nav-audit"',
      'data-testid="nav-security"',
      'data-testid="kpi-platform"',
      'data-testid="kpi-tenants"',
      'data-testid="kpi-users"',
      'data-testid="kpi-audit"',
      'data-testid="btn-overview-add-tenant"',
      'data-testid="btn-fetch-discovery"',
      'data-testid="btn-fetch-jwks"',
      'data-testid="form-ownership-start"',
      'data-testid="form-ownership-claim"',
      'data-testid="form-tenant-create"',
      'data-testid="form-tenant-owner"',
      'data-testid="form-tenant-role"',
      'data-testid="form-members-list"',
      'data-testid="form-invite-create"',
      'data-testid="form-invite-accept"',
      'data-testid="form-invite-activate"',
      'data-testid="form-cedar-authz"',
      'data-testid="cedar-decision-banner"',
      'data-testid="outbox-list"',
      '<th>Delivery</th>',
      '.pill.coral',
      'dataset.deliveryStatus',
      'em.delivery_error',
      'data-testid="audit-list"',
      'data-testid="form-passkey-register"',
      'data-testid="form-password-set"',
      'data-testid="btn-totp-start"',
      'data-testid="form-totp-confirm"',
    ]) {
      assert.ok(dashRes.text.includes(marker), `Missing /dashboard marker: ${marker}`);
    }
    // Verify mobile topbar non-wrapping layout, atomic Promise.all hydration, and zero conflicting KPI labels.
    assert.ok(
      dashRes.text.includes('min-height: 64px;') && dashRes.text.includes('height: auto;'),
      '/dashboard .topbar must allow auto height with 64px min-height',
    );
    const topbarRightBlock = dashRes.text.match(/\.topbar-right\s*\{[^}]*\}/);
    assert.ok(topbarRightBlock && topbarRightBlock[0].includes('flex-wrap: nowrap;'), '/dashboard .topbar-right must not wrap');
    assert.ok(
      topbarRightBlock && !topbarRightBlock[0].includes('flex-wrap: wrap;'),
      '/dashboard .topbar-right must never set flex-wrap: wrap',
    );
    assert.ok(
      dashRes.text.includes('#btn-sign-out') && dashRes.text.includes('flex-shrink: 0;'),
      '/dashboard Sign out button must never shrink or wrap',
    );
    assert.ok(
      dashRes.text.includes('@media (max-width: 768px)') && dashRes.text.includes('@media (max-width: 480px)'),
      '/dashboard must include mobile responsive topbar breakpoints',
    );
    assert.ok(
      dashRes.text.includes('await Promise.all([') && dashRes.text.includes('renderDashboard();'),
      '/dashboard must hydrate atomically with Promise.all and one renderDashboard() call',
    );
    assert.ok(
      dashRes.text.includes("kpiPill.textContent = 'Registered';") && dashRes.text.includes("auditPill.textContent = 'Recorded';"),
      '/dashboard KPI cards must use stable single-purpose badges',
    );
    for (const stale of [
      '>Unclaimed<',
      '>0 active<',
      '>Directory<',
      '>Loading...<',
      'kpi-inbox-pill',
      "$('kpi-users-pill').textContent = state.me.is_super_admin",
    ]) {
      assert.ok(!dashRes.text.includes(stale), `/dashboard must not contain stale or conflicting placeholder: ${stale}`);
    }
    pass('4. Authenticated /dashboard renders light-mode shell with all 8 sidebar sections, atomic KPIs, and non-wrapping mobile topbar');

    // 5. Verify dashboard boot endpoints, SuperAdmin-only outbox authorization, and D1 regex extraction
    const [
      health,
      me,
      outboxUnauth,
      outboxNonSuper,
      auditUnauth,
      audit,
      usersUnauth,
      users,
      ownership,
      passkeys,
    ] = await Promise.all([
      req('GET', '/api/demo/health'),
      req('GET', '/api/demo/me', undefined, ownerCookie),
      req('GET', '/api/demo/outbox'),
      req('GET', '/api/demo/outbox', undefined, ownerCookie),
      req('GET', '/api/demo/audit'),
      req('GET', '/api/demo/audit', undefined, ownerCookie),
      req('GET', '/api/demo/users'),
      req('GET', '/api/demo/users', undefined, ownerCookie),
      req('GET', '/auth/v1/platform/ownership'),
      req('GET', '/api/demo/passkeys', undefined, ownerCookie),
    ]);
    assert.equal(health.status, 200);
    assert.equal(health.json.email_binding_configured, false);
    assert.equal(health.json.email_from, 'auth@ewetumo.com');
    assert.equal(me.status, 200);
    assert.equal(me.json.authenticated, true);
    assert.equal(me.json.has_password, true);
    assert.equal(me.json.is_super_admin, false);
    assert.equal(outboxUnauth.status, 401);
    assert.equal(outboxNonSuper.status, 403);
    assert.equal(auditUnauth.status, 401);
    assert.equal(audit.status, 200);
    assert.equal(usersUnauth.status, 401);
    assert.equal(users.status, 200);
    assert.equal(ownership.status, 200);
    assert.equal(ownership.json.state, 'open');
    assert.equal(passkeys.status, 200);
    assert.ok(Array.isArray(passkeys.json.passkeys));

    await req('POST', '/auth/v1/platform/ownership/start', { secret: SETUP_SECRET }, ownerCookie);
    await req('POST', '/auth/v1/magic-link/request', { email: 'ui-owner@demo.test' });
    await req('POST', '/auth/v1/email-otp/request', { email: 'ui-owner@demo.test' });
    await req('POST', '/auth/v1/users/request_reset', { email: 'ui-owner@demo.test' });

    // Read pre-SuperAdmin mailbox proof tokens directly from D1 during test setup.
    const db = await mf.getD1Database('DB');
    const { results: d1Emails } = await db
      .prepare('SELECT id, recipient, subject, text_body, delivery_status, delivery_error FROM demo_outbox ORDER BY created_at DESC, id DESC')
      .all();
    assert.ok(Array.isArray(d1Emails) && d1Emails.length >= 4);
    const bodies = d1Emails.map((e) => e.text_body).join('\n---\n');
    const ownMatch = bodies.match(/Platform setup verification token:\s*([A-Za-z0-9_-]+)/);
    const mlMatch = bodies.match(/[?&]token=([A-Za-z0-9_-]+)/);
    const otpMatch = bodies.match(/verification code is:\s*(\d{6})/i);
    const resetCodeMatch = bodies.match(/Code:\s*([A-Za-z0-9_-]+)/);
    const resetUserMatch = bodies.match(/\/auth\/v1\/users\/([^/\s?]+)\/reset/);

    assert.ok(ownMatch, 'UI regex must extract ownership proof token');
    assert.ok(mlMatch, 'UI regex must extract magic link token');
    assert.ok(otpMatch, 'UI regex must extract 6-digit email OTP');
    assert.ok(resetCodeMatch && resetUserMatch, 'UI regex must extract password reset user ID and code');
    pass('5. Dashboard boot endpoints, 401/403 outbox guards, and D1 regex extraction work cleanly');

    // 6. Complete Dashboard Ownership -> SuperAdmin Outbox -> Tenant -> Invitation -> Cedar flow
    const claimed = await req(
      'POST',
      '/auth/v1/platform/ownership/claim',
      { token: ownMatch[1] },
      ownerCookie,
    );
    assert.equal(claimed.status, 200);

    const meOwner = await req('GET', '/api/demo/me', undefined, ownerCookie);
    assert.equal(meOwner.json.is_super_admin, true);

    // SuperAdmin can now read /api/demo/outbox.
    const outboxSuperAdmin = await req('GET', '/api/demo/outbox', undefined, ownerCookie);
    assert.equal(outboxSuperAdmin.status, 200);
    assert.ok(Array.isArray(outboxSuperAdmin.json.emails) && outboxSuperAdmin.json.emails.length >= 4);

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

    const invList = await req('GET', '/api/demo/tenants/acme/invitations', undefined, ownerCookie);
    assert.equal(invList.status, 200);
    assert.equal(invList.json.invitations.length, 1);

    const outboxInv = await req('GET', '/api/demo/outbox', undefined, ownerCookie);
    assert.equal(outboxInv.status, 200);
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

    // Non-SuperAdmin member receives HTTP 403 from /api/demo/outbox.
    const memberOutbox = await req('GET', '/api/demo/outbox', undefined, memberLogin.cookie);
    assert.equal(memberOutbox.status, 403);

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
    pass('6. Complete Dashboard Ownership, Tenant, Invitation, and Cedar Authorization flow');

    console.log(`\nALL UI ACCEPTANCE TESTS PASSED (${passed}/6 groups)`);
  } finally {
    await mf.dispose();
  }
}

runUiTests().catch((err) => {
  console.error('UI TEST FAILED:', err);
  process.exit(1);
});
