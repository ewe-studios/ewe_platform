// UI acceptance tests for cf-multitenant-auth-app on live Miniflare Worker.
// Verifies Story 00 /setup bootstrap gate, separated /login, /register, /dashboard
// routes after SuperAdmin claim, zero external CDN dependencies, zero innerHTML XSS,
// light-mode design craft rules, and end-to-end UI API flows.
import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const __filename = fileURLToPath(import.meta.url);
const __dirname = path.dirname(__filename);
const BASE_URL = 'http://localhost:8792';
const STRONG_PASS = 'ValidPass123!';
const SETUP_SECRET = 'demo-deployer-secret';
const OWNER_EMAIL = 'ui-owner@demo.test';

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
  assert.ok(!html.includes(SETUP_SECRET), `${label} must never leak or hint the bootstrap secret value`);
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
      PLATFORM_OWNER_EMAIL: OWNER_EMAIL,
      SESSION_SIGNING_SECRET: 'test-ui-session-signing-secret-2026',
      TOTP_ENCRYPTION_KEY: 'test-ui-totp-encryption-key-2026',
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
    // 0. Static check: Sandboxfile must never hold secret values and must define pointer vars.
    const sandboxfileRaw = fs.readFileSync(path.join(__dirname, 'Sandboxfile'), 'utf8');
    assert.ok(!/^\s*(?:ENV|VAR)\s+PLATFORM_SETUP_SECRET\b/m.test(sandboxfileRaw), 'Sandboxfile must not define PLATFORM_SETUP_SECRET');
    assert.ok(!/^\s*(?:ENV|VAR)\s+PLATFORM_OWNER_EMAIL\b/m.test(sandboxfileRaw), 'Sandboxfile must not define PLATFORM_OWNER_EMAIL');
    assert.ok(!sandboxfileRaw.includes(SETUP_SECRET), 'Sandboxfile must not contain hardcoded secret');
    assert.ok(sandboxfileRaw.includes('ENV SECRETS_ENVIRONMENT=prod'));
    assert.ok(sandboxfileRaw.includes('ENV SECRETS_VAULT_NAME=auth-prod'));
    assert.ok(sandboxfileRaw.includes('ENV SECRETS_SETUP_SECRET_KEY=bootstrap/PLATFORM_SETUP_SECRET'));
    assert.ok(sandboxfileRaw.includes('ENV SECRETS_OWNER_EMAIL_KEY=bootstrap/PLATFORM_OWNER_EMAIL'));
    for (const forbiddenSecret of ['GOOGLE_CLIENT_SECRET', 'FACEBOOK_CLIENT_SECRET', 'X_CLIENT_SECRET']) {
      assert.ok(!sandboxfileRaw.includes(forbiddenSecret), `Sandboxfile must not contain ${forbiddenSecret}`);
    }

    // 0b. Health check triggers automatic initial setup email ONCE (idempotent, NO secret).
    const health = await req('GET', '/api/demo/health');
    assert.equal(health.status, 200);
    assert.equal(health.json.email_binding_configured, false);
    assert.equal(health.json.email_from, 'auth@ewetumo.com');
    assert.equal(health.json.setup_secret_configured, true);
    assert.equal(health.json.owner_email_configured, true);

    const healthAlias = await req('GET', '/health');
    assert.equal(healthAlias.status, 200);

    const db = await mf.getD1Database('DB');
    const { results: initialEmails } = await db
      .prepare('SELECT id, recipient, subject, text_body, html_body, delivery_status FROM demo_outbox ORDER BY created_at ASC, id ASC')
      .all();
    assert.equal(initialEmails.length, 1, 'Initial setup email must be sent exactly once automatically');
    assert.equal(initialEmails[0].recipient, OWNER_EMAIL);
    const expectedSetupLink = `${BASE_URL}/setup?email=${encodeURIComponent(OWNER_EMAIL)}`;
    assert.ok(initialEmails[0].text_body.includes(expectedSetupLink), 'Initial setup email must contain /setup?email= link');
    assert.ok(initialEmails[0].text_body.includes(OWNER_EMAIL), 'Initial setup email must state accepted owner email');
    assert.ok(!initialEmails[0].text_body.includes(SETUP_SECRET), 'Initial setup email must NEVER contain SETUP_SECRET');
    assert.ok(!(initialEmails[0].html_body || '').includes(SETUP_SECRET), 'Initial setup email HTML must NEVER contain SETUP_SECRET');

    // 0c. Strict pre-setup lockdown: all other HTML routes redirect 302 -> /setup; all non-setup APIs return 403 platform_setup_required.
    for (const gatedPath of ['/', '/login', '/register', '/dashboard', '/unknown-page']) {
      const gated = await req('GET', gatedPath);
      assert.equal(gated.status, 302, `${gatedPath} must redirect 302 to /setup before SuperAdmin exists`);
      assert.equal(gated.res.headers.get('location'), '/setup');
    }

    for (const [lockedMethod, lockedPath, lockedBody] of [
      ['GET', '/.well-known/openid-configuration', undefined],
      ['GET', '/api/demo/me', undefined],
      ['GET', '/api/demo/outbox', undefined],
      ['GET', '/api/demo/audit', undefined],
      ['GET', '/api/demo/users', undefined],
      ['GET', '/api/demo/passkeys', undefined],
      ['GET', '/auth/v1/social/providers', undefined],
      ['GET', '/auth/v1/magic-link/verify?token=abc', undefined],
      ['POST', '/auth/v1/users/register', { email: OWNER_EMAIL, password: STRONG_PASS }],
    ]) {
      const locked = await req(lockedMethod, lockedPath, lockedBody);
      assert.equal(locked.status, 403, `${lockedMethod} ${lockedPath} must return 403 before setup`);
      assert.equal(locked.json.error, 'platform_setup_required');
    }

    // 0d. Resend setup email works while setup is open and returns 202 with confirmation (NO secret).
    const resendRes = await req('POST', '/auth/v1/platform/ownership/resend-setup-email', {});
    assert.equal(resendRes.status, 202);
    assert.equal(resendRes.json.status, 'setup_email_sent');
    assert.equal(resendRes.json.recipient, OWNER_EMAIL);

    const { results: afterResendEmails } = await db
      .prepare('SELECT id, recipient, text_body, html_body FROM demo_outbox ORDER BY created_at ASC, id ASC')
      .all();
    assert.equal(afterResendEmails.length, 2, 'Resend must emit a second setup email');
    assert.ok(afterResendEmails[1].text_body.includes(expectedSetupLink));
    assert.ok(!afterResendEmails[1].text_body.includes(SETUP_SECRET));

    // 1. /setup renders simplified Platform Owner Setup UI cleanly.
    const setupRes = await req('GET', '/setup');
    assert.equal(setupRes.status, 200);
    assert.ok((setupRes.res.headers.get('content-type') || '').includes('text/html'));
    assertCleanHtml(setupRes.text, '/setup');

    for (const marker of [
      'Platform Owner Setup',
      'data-testid="form-setup-complete"',
      'data-testid="setup-owner-email"',
      'readonly',
      'data-testid="setup-secret-input"',
      'Enter your PLATFORM_SETUP_SECRET',
      'data-testid="btn-complete-setup"',
      'Establish SuperAdmin ownership',
      'data-testid="btn-resend-setup-email"',
      'Resend Setup Email',
      '/auth/v1/platform/ownership/complete',
      '/auth/v1/platform/ownership/resend-setup-email',
      'data-testid="setup-secret-missing-banner"',
      'setup_secret_configured',
      'Establish Sole Platform Ownership.',
      'Cedar RBAC',
    ]) {
      assert.ok(setupRes.text.includes(marker), `Missing /setup marker: ${marker}`);
    }
    for (const forbidden of [
      'Captured Email Inbox',
      '/api/demo/outbox',
      'inbox-drawer',
      'btn-toggle-inbox',
      'href="/login"',
      'href="/register"',
      'setup-stepper',
      'setup-passkey-name',
    ]) {
      assert.ok(!setupRes.text.includes(forbidden), `/setup must not contain ${forbidden}`);
    }
    pass('1. Pre-setup lockdown, automatic setup email (no secret), resend endpoint, and simplified /setup UI');

    // 2. Reject wrong secret / mismatched email; correct secret establishes SuperAdmin and signs in immediately
    const ownershipOpen = await req('GET', '/auth/v1/platform/ownership');
    assert.equal(ownershipOpen.status, 200);
    assert.equal(ownershipOpen.json.state, 'open');
    assert.equal(ownershipOpen.json.owner_email, OWNER_EMAIL);

    const badSecret = await req('POST', '/auth/v1/platform/ownership/complete', {
      secret: 'wrong-secret',
      email: OWNER_EMAIL,
    });
    assert.equal(badSecret.status, 403);

    const badEmail = await req('POST', '/auth/v1/platform/ownership/complete', {
      secret: SETUP_SECRET,
      email: 'intruder@demo.test',
    });
    assert.equal(badEmail.status, 403);

    const completed = await req('POST', '/auth/v1/platform/ownership/complete', {
      secret: SETUP_SECRET,
      email: OWNER_EMAIL,
    });
    assert.equal(completed.status, 200);
    assert.equal(completed.json.status, 'established');
    assert.equal(completed.json.authenticated, true);
    assert.equal(completed.json.email, OWNER_EMAIL);
    const ownerId = completed.json.owner;
    const ownerCookie = completed.cookie;
    assert.ok(ownerId, 'complete must return owner user ID');
    assert.ok(ownerCookie.includes('session_token='), 'complete must set session cookie immediately');

    // Resend and complete are permanently closed (409) after setup finishes.
    const resendClosed = await req('POST', '/auth/v1/platform/ownership/resend-setup-email', {});
    assert.equal(resendClosed.status, 409);
    const completeClosed = await req('POST', '/auth/v1/platform/ownership/complete', { secret: SETUP_SECRET });
    assert.equal(completeClosed.status, 409);

    const [
      meOwner,
      outboxUnauth,
      auditUnauth,
      audit,
      usersUnauth,
      users,
      ownershipClosed,
      passkeys,
      emptyProviders,
    ] = await Promise.all([
      req('GET', '/api/demo/me', undefined, ownerCookie),
      req('GET', '/api/demo/outbox'),
      req('GET', '/api/demo/audit'),
      req('GET', '/api/demo/audit', undefined, ownerCookie),
      req('GET', '/api/demo/users'),
      req('GET', '/api/demo/users', undefined, ownerCookie),
      req('GET', '/auth/v1/platform/ownership'),
      req('GET', '/api/demo/passkeys', undefined, ownerCookie),
      req('GET', '/auth/v1/social/providers'),
    ]);
    assert.equal(meOwner.status, 200);
    assert.equal(meOwner.json.authenticated, true);
    assert.equal(meOwner.json.is_super_admin, true);
    assert.equal(outboxUnauth.status, 401);
    assert.equal(auditUnauth.status, 401);
    assert.equal(audit.status, 200);
    assert.equal(usersUnauth.status, 401);
    assert.equal(users.status, 200);
    assert.equal(ownershipClosed.status, 200);
    assert.equal(ownershipClosed.json.state, 'closed');
    assert.equal(passkeys.status, 200);
    assert.ok(Array.isArray(passkeys.json.passkeys));
    assert.equal(emptyProviders.status, 200);
    assert.deepEqual(emptyProviders.json.providers, []);

    await req('POST', '/auth/v1/magic-link/request', { email: OWNER_EMAIL });
    await req('POST', '/auth/v1/email-otp/request', { email: OWNER_EMAIL });
    await req('POST', '/auth/v1/users/request_reset', { email: OWNER_EMAIL });

    const { results: d1Emails } = await db
      .prepare('SELECT id, recipient, subject, text_body, delivery_status, delivery_error FROM demo_outbox ORDER BY created_at DESC, id DESC')
      .all();
    assert.ok(Array.isArray(d1Emails) && d1Emails.length >= 5);
    const bodies = d1Emails.map((e) => e.text_body).join('\n---\n');
    const mlMatch = bodies.match(/[?&]token=([A-Za-z0-9_-]+)/);
    const otpMatch = bodies.match(/verification code is:\s*(\d{6})/i);
    const resetCodeMatch = bodies.match(/Code:\s*([A-Za-z0-9_-]+)/);
    const resetUserMatch = bodies.match(/\/auth\/v1\/users\/([^/\s?]+)\/reset/);

    assert.ok(mlMatch, 'UI regex must extract magic link token');
    assert.ok(otpMatch, 'UI regex must extract 6-digit email OTP');
    assert.ok(resetCodeMatch && resetUserMatch, 'UI regex must extract password reset user ID and code');
    pass('2. Direct SuperAdmin setup claim, wrong-secret/email rejection, immediate sign-in, and unlocked API checks');

    // 3. After SuperAdmin is claimed: /setup permanently redirects (302 -> /dashboard or /login), normal routing unlocks
    const setupAfterAuth = await req('GET', '/setup', undefined, ownerCookie);
    assert.equal(setupAfterAuth.status, 302);
    assert.equal(setupAfterAuth.res.headers.get('location'), '/dashboard');

    const setupAfterUnauth = await req('GET', '/setup');
    assert.equal(setupAfterUnauth.status, 302);
    assert.equal(setupAfterUnauth.res.headers.get('location'), '/login');

    const rootUnauth = await req('GET', '/');
    assert.equal(rootUnauth.status, 302);
    assert.equal(rootUnauth.res.headers.get('location'), '/login');

    const dashUnauth = await req('GET', '/dashboard');
    assert.equal(dashUnauth.status, 302);
    assert.equal(dashUnauth.res.headers.get('location'), '/login');

    const rootAuth = await req('GET', '/', undefined, ownerCookie);
    assert.equal(rootAuth.status, 302);
    assert.equal(rootAuth.res.headers.get('location'), '/dashboard');

    // Post-claim GET /auth/v1/magic-link/verify?token=abc redirects to /login?magic_token=abc (never 404).
    const postMl = await req('GET', '/auth/v1/magic-link/verify?token=abc');
    assert.equal(postMl.status, 302);
    assert.equal(postMl.res.headers.get('location'), '/login?magic_token=abc');
    pass('3. Post-claim routing closes /setup forever and restores /, /login, /register, /dashboard redirects');

    // 4. Dedicated /login HTML structure, 4 auth methods, constellation showcase, and zero inbox drawer
    const loginRes = await req('GET', '/login');
    assert.equal(loginRes.status, 200);
    assert.ok((loginRes.res.headers.get('content-type') || '').includes('text/html'));
    assertCleanHtml(loginRes.text, '/login');

    for (const marker of [
      'Sign in to Foundation Auth',
      'data-testid="social-auth-section" hidden',
      'data-testid="btn-social-google" hidden',
      'data-testid="btn-social-facebook" hidden',
      'data-testid="btn-social-x" hidden',
      'data-testid="social-divider"',
      '/auth/v1/social/providers',
      'Continue with Google',
      'Continue with Facebook',
      'Continue with X',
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
      'reg-passkey-name',
    ]) {
      assert.ok(!loginRes.text.includes(forbidden), `/login must not contain ${forbidden}`);
    }
    pass('4. Dedicated /login page renders cleanly after setup with all 4 sign-in methods and zero outbox drawer');

    // 5. Dedicated /register HTML structure: invitation-only gate, independent 4-method forms, and zero inbox drawer
    const regRes = await req('GET', '/register');
    assert.equal(regRes.status, 200);
    assert.ok((regRes.res.headers.get('content-type') || '').includes('text/html'));
    assertCleanHtml(regRes.text, '/register');

    for (const marker of [
      'Invitation required',
      'data-testid="invite-gate"',
      'data-testid="form-invite-verify"',
      'data-testid="invite-token-input"',
      'data-testid="btn-invite-continue"',
      'data-testid="register-flow"',
      '/api/demo/invitations/verify',
      'Create your account',
      'data-testid="social-auth-section" hidden',
      'data-testid="btn-social-google" hidden',
      'data-testid="btn-social-facebook" hidden',
      'data-testid="btn-social-x" hidden',
      'data-testid="social-divider"',
      '/auth/v1/social/providers',
      'Continue with Google',
      'Continue with Facebook',
      'Continue with X',
      'data-testid="auth-email"',
      'role="tablist"',
      'data-testid="method-password"',
      'data-testid="method-passkey"',
      'data-testid="method-magic"',
      'data-testid="method-otp"',
      'data-testid="form-register-password"',
      'data-testid="form-register-passkey"',
      'detectPasskeyDeviceName',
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
      'reg-passkey-name',
    ]) {
      assert.ok(!regRes.text.includes(forbidden), `/register must not contain ${forbidden}`);
    }

    // Uninvited public signup on /register endpoints is blocked after SuperAdmin exists.
    const uninvitedUiReg = await req('POST', '/auth/v1/users/register', {
      email: 'uninvited-ui@demo.test',
      password: STRONG_PASS,
    });
    assert.equal(uninvitedUiReg.status, 403);
    assert.equal(uninvitedUiReg.json.error, 'invitation_required');
    pass('5. Dedicated /register renders Invitation required gate, blocks public signup, and keeps 4 independent methods');

    // 6. Authenticated /dashboard light-mode shell, zero secret leak, Delivery column, and mobile topbar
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
      'Enter your PLATFORM_SETUP_SECRET',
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
    pass('6. Authenticated /dashboard renders light-mode shell, zero leaked secret, Delivery column, and atomic KPIs');

    // 7. SuperAdmin Outbox, Tenant, Invitation, Cedar Authorization, and Regular User Inbox Hiding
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
      { account_id: ownerId },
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

    // Regular member opens /dashboard with Email Inbox hidden and receives 403 from /api/demo/outbox.
    const memberDash = await req('GET', '/dashboard', undefined, memberLogin.cookie);
    assert.equal(memberDash.status, 200);
    assert.ok(memberDash.text.includes('data-testid="nav-inbox" hidden'));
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
    pass('7. SuperAdmin outbox, tenant, invitation, Cedar authorization, and regular member inbox hiding');

    console.log(`\nALL UI ACCEPTANCE TESTS PASSED (${passed}/7 groups)`);
  } finally {
    await mf.dispose();
  }
}

runUiTests().catch((err) => {
  console.error('UI TEST FAILED:', err);
  process.exit(1);
});
