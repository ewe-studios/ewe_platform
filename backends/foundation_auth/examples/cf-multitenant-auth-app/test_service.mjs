// End-to-end service acceptance tests for cf-multitenant-auth-app on Miniflare + D1.
import assert from 'node:assert/strict';
import crypto from 'node:crypto';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const __filename = fileURLToPath(import.meta.url);
const __dirname = path.dirname(__filename);
const BASE_URL = 'http://localhost:8791';
const RP_ID = 'localhost';
const STRONG_PASS = 'ValidPass123!';
const NEW_PASS = 'UpdatedPass456!';
const SETUP_SECRET = 'demo-deployer-secret';

// ===========================================================================
// RFC 4648 Base32 + RFC 6238 TOTP helper (SHA-1, 6 digits, 30-second step)
// ===========================================================================

function decodeBase32(input) {
  const alphabet = 'ABCDEFGHIJKLMNOPQRSTUVWXYZ234567';
  const cleaned = input.toUpperCase().replace(/=+$/g, '').replace(/\s+/g, '');
  let bits = 0;
  let value = 0;
  const out = [];
  for (const ch of cleaned) {
    const idx = alphabet.indexOf(ch);
    assert.ok(idx >= 0, `invalid base32 char: ${ch}`);
    value = (value << 5) | idx;
    bits += 5;
    if (bits >= 8) {
      out.push((value >>> (bits - 8)) & 0xff);
      bits -= 8;
    }
  }
  return Buffer.from(out);
}

function generateTotp(secretBase32, step) {
  const key = decodeBase32(secretBase32);
  const counter = Buffer.alloc(8);
  counter.writeBigUInt64BE(BigInt(step));
  const hmac = crypto.createHmac('sha1', key).update(counter).digest();
  const offset = hmac[hmac.length - 1] & 0x0f;
  const codeInt =
    ((hmac[offset] & 0x7f) << 24) |
    ((hmac[offset + 1] & 0xff) << 16) |
    ((hmac[offset + 2] & 0xff) << 8) |
    (hmac[offset + 3] & 0xff);
  return String(codeInt % 1_000_000).padStart(6, '0');
}

// ===========================================================================
// WebAuthn ES256 CBOR + authenticator helpers
// ===========================================================================

function encodeCborHeader(major, value) {
  if (value < 24) return Buffer.from([(major << 5) | value]);
  if (value <= 0xff) return Buffer.from([(major << 5) | 24, value]);
  if (value <= 0xffff) {
    const out = Buffer.alloc(3);
    out[0] = (major << 5) | 25;
    out.writeUInt16BE(value, 1);
    return out;
  }
  const out = Buffer.alloc(5);
  out[0] = (major << 5) | 26;
  out.writeUInt32BE(value, 1);
  return out;
}

function encodeCbor(value) {
  if (typeof value === 'number') {
    return value >= 0 ? encodeCborHeader(0, value) : encodeCborHeader(1, -1 - value);
  }
  if (Buffer.isBuffer(value) || value instanceof Uint8Array) {
    const bytes = Buffer.from(value);
    return Buffer.concat([encodeCborHeader(2, bytes.length), bytes]);
  }
  if (typeof value === 'string') {
    const bytes = Buffer.from(value, 'utf8');
    return Buffer.concat([encodeCborHeader(3, bytes.length), bytes]);
  }
  if (Array.isArray(value)) {
    return Buffer.concat([encodeCborHeader(4, value.length), ...value.map(encodeCbor)]);
  }
  if (value instanceof Map) {
    const parts = [encodeCborHeader(5, value.size)];
    for (const [k, v] of value.entries()) parts.push(encodeCbor(k), encodeCbor(v));
    return Buffer.concat(parts);
  }
  throw new Error(`Unsupported CBOR type: ${typeof value}`);
}

function toBase64Url(buf) {
  return Buffer.from(buf).toString('base64url');
}

function sha256(data) {
  return crypto.createHash('sha256').update(data).digest();
}

function createEs256Authenticator(credentialId = crypto.randomBytes(32)) {
  const { publicKey, privateKey } = crypto.generateKeyPairSync('ec', { namedCurve: 'P-256' });
  const jwk = publicKey.export({ format: 'jwk' });
  const x = Buffer.from(jwk.x, 'base64url');
  const y = Buffer.from(jwk.y, 'base64url');
  const coseKey = encodeCbor(
    new Map([
      [1, 2],
      [3, -7],
      [-1, 1],
      [-2, x],
      [-3, y],
    ]),
  );
  return {
    credentialId,
    coseKey,
    sign(signedData) {
      return crypto.sign('sha256', signedData, privateKey);
    },
  };
}

function buildRegistrationPayload(auth, session, challenge, name) {
  const clientDataJSON = Buffer.from(
    JSON.stringify({
      type: 'webauthn.create',
      challenge,
      origin: BASE_URL,
      crossOrigin: false,
    }),
    'utf8',
  );
  const rpIdHash = sha256(RP_ID);
  const flags = Buffer.from([0x45]); // UP | UV | AT
  const counterBuf = Buffer.alloc(4);
  counterBuf.writeUInt32BE(0, 0);
  const aaguid = Buffer.alloc(16, 0);
  const credIdLen = Buffer.alloc(2);
  credIdLen.writeUInt16BE(auth.credentialId.length, 0);
  const authData = Buffer.concat([
    rpIdHash,
    flags,
    counterBuf,
    aaguid,
    credIdLen,
    auth.credentialId,
    auth.coseKey,
  ]);
  const attestationObject = encodeCbor(
    new Map([
      ['fmt', 'none'],
      ['attStmt', new Map()],
      ['authData', authData],
    ]),
  );
  const id = toBase64Url(auth.credentialId);
  return {
    session,
    id,
    name,
    response: {
      clientDataJSON: toBase64Url(clientDataJSON),
      attestationObject: toBase64Url(attestationObject),
    },
  };
}

function buildAssertionPayload(auth, session, challenge, signCount) {
  const clientDataJSON = Buffer.from(
    JSON.stringify({
      type: 'webauthn.get',
      challenge,
      origin: BASE_URL,
      crossOrigin: false,
    }),
    'utf8',
  );
  const rpIdHash = sha256(RP_ID);
  const flags = Buffer.from([0x05]); // UP | UV
  const counterBuf = Buffer.alloc(4);
  counterBuf.writeUInt32BE(signCount, 0);
  const authData = Buffer.concat([rpIdHash, flags, counterBuf]);
  const signedData = Buffer.concat([authData, sha256(clientDataJSON)]);
  const signature = Buffer.from(auth.sign(signedData));
  const id = toBase64Url(auth.credentialId);
  return {
    session,
    id,
    response: {
      clientDataJSON: toBase64Url(clientDataJSON),
      authenticatorData: toBase64Url(authData),
      signature: toBase64Url(signature),
      userHandle: null,
    },
  };
}

function extractCookieHeader(res) {
  const cookies =
    typeof res.headers.getSetCookie === 'function'
      ? res.headers.getSetCookie()
      : [res.headers.get('set-cookie')].filter(Boolean);
  return cookies.map((entry) => entry.split(';', 1)[0]).join('; ');
}

async function runTests() {
  const { Miniflare, convertV4MiniflareOptions } = await import('miniflare');

  const rawOptions = {
    modulesRoot: path.join(__dirname, 'build'),
    modules: [
      { type: 'ESModule', path: path.join(__dirname, 'build/index.js') },
      { type: 'CompiledWasm', path: path.join(__dirname, 'build/index_bg.wasm') },
    ],
    d1Databases: { DB: 'test-multitenant-db' },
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

  async function reqJson(method, urlPath, body = undefined, cookie = '') {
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
    return { status: res.status, res, json, cookie: extractCookieHeader(res) };
  }

  async function latestEmailFromD1(recipient, subjectSubstring = '') {
    const db = await mf.getD1Database('DB');
    const { results } = await db
      .prepare(
        'SELECT id, recipient, subject, text_body, html_body, delivery_status, delivery_error, created_at ' +
          'FROM demo_outbox ORDER BY created_at DESC, id DESC LIMIT 50',
      )
      .all();
    const found = (results || []).find(
      (e) =>
        e.recipient.toLowerCase().includes(recipient.toLowerCase()) &&
        (!subjectSubstring || e.subject.toLowerCase().includes(subjectSubstring.toLowerCase())),
    );
    assert.ok(found, `Expected D1 captured email for ${recipient} (${subjectSubstring})`);
    return found;
  }

  async function latestEmailForSuperAdmin(cookie, recipient, subjectSubstring = '') {
    const out = await reqJson('GET', '/api/demo/outbox', undefined, cookie);
    assert.equal(out.status, 200);
    const found = out.json.emails.find(
      (e) =>
        e.recipient.toLowerCase().includes(recipient.toLowerCase()) &&
        (!subjectSubstring || e.subject.toLowerCase().includes(subjectSubstring.toLowerCase())),
    );
    assert.ok(found, `Expected SuperAdmin outbox email for ${recipient} (${subjectSubstring})`);
    return found;
  }

  try {
    // -----------------------------------------------------------------------
    // 1. Health check, OIDC discovery, and JWKS
    // -----------------------------------------------------------------------
    const health = await reqJson('GET', '/api/demo/health');
    assert.equal(health.status, 200);
    assert.equal(health.json.status, 'ok');
    assert.equal(health.json.database, 'd1');
    assert.equal(health.json.email_binding_configured, false);
    assert.equal(health.json.email_from, 'auth@ewetumo.com');
    assert.ok(health.json.migrations_applied >= 31, `expected >= 31 migrations, got ${health.json.migrations_applied}`);

    const discovery = await reqJson('GET', '/.well-known/openid-configuration');
    assert.equal(discovery.status, 200);
    assert.equal(discovery.json.issuer, BASE_URL);
    assert.ok(discovery.json.jwks_uri.endsWith('/.well-known/jwks.json'));

    const jwks = await reqJson('GET', '/.well-known/jwks.json');
    assert.equal(jwks.status, 200);
    assert.ok(Array.isArray(jwks.json.keys) && jwks.json.keys.length >= 1);
    assert.equal(jwks.json.keys[0].alg, 'EdDSA');

    // Unauthenticated demo endpoints must be rejected with HTTP 401.
    const unauthOutbox = await reqJson('GET', '/api/demo/outbox');
    assert.equal(unauthOutbox.status, 401);
    assert.equal(unauthOutbox.json.error, 'invalid_token');

    const unauthAudit = await reqJson('GET', '/api/demo/audit');
    assert.equal(unauthAudit.status, 401);

    const unauthUsers = await reqJson('GET', '/api/demo/users');
    assert.equal(unauthUsers.status, 401);
    pass('1. Health check, OIDC discovery, JWKS, and unauthenticated 401 guards');

    // -----------------------------------------------------------------------
    // 2. Password registration, login, /api/demo/me, logout, password reset
    // -----------------------------------------------------------------------
    const aliceEmail = 'alice@example.com';
    const regAlice = await reqJson('POST', '/auth/v1/users/register', {
      email: aliceEmail,
      password: STRONG_PASS,
      preferred_username: 'alice',
    });
    assert.equal(regAlice.status, 200);
    const aliceId = regAlice.json.id;
    assert.ok(aliceId);

    const loginAlice = await reqJson('POST', '/auth/v1/oidc/authorize', {
      email: aliceEmail,
      password: STRONG_PASS,
    });
    assert.equal(loginAlice.status, 202);
    assert.equal(loginAlice.json.status, 'authenticated');
    assert.ok(loginAlice.cookie.includes('session_token='));

    const meAlice = await reqJson('GET', '/api/demo/me', undefined, loginAlice.cookie);
    assert.equal(meAlice.status, 200);
    assert.equal(meAlice.json.authenticated, true);
    assert.equal(meAlice.json.email, aliceEmail);
    assert.equal(meAlice.json.user_id, aliceId);
    assert.equal(meAlice.json.is_super_admin, false);

    // Authenticated non-SuperAdmin must receive HTTP 403 from /api/demo/outbox.
    const aliceOutbox = await reqJson('GET', '/api/demo/outbox', undefined, loginAlice.cookie);
    assert.equal(aliceOutbox.status, 403);
    assert.equal(aliceOutbox.json.error, 'forbidden');

    const logoutAlice = await reqJson('POST', '/auth/v1/oidc/logout', {}, loginAlice.cookie);
    assert.equal(logoutAlice.status, 200);
    const meAfterLogout = await reqJson('GET', '/api/demo/me', undefined, loginAlice.cookie);
    assert.equal(meAfterLogout.json.authenticated, false);

    const reqReset = await reqJson('POST', '/auth/v1/users/request_reset', { email: aliceEmail });
    assert.equal(reqReset.status, 202);
    const resetEmail = await latestEmailFromD1(aliceEmail, 'reset');
    assert.equal(resetEmail.delivery_status, 'captured');
    assert.equal(resetEmail.delivery_error, null);
    const codeMatch = resetEmail.text_body.match(/Code:\s*([A-Za-z0-9_-]+)/);
    assert.ok(codeMatch, `reset code not found in: ${resetEmail.text_body}`);
    const resetCode = codeMatch[1];

    const doReset = await reqJson('PUT', `/auth/v1/users/${aliceId}/reset`, {
      code: resetCode,
      password: NEW_PASS,
    });
    assert.equal(doReset.status, 200);
    assert.equal(doReset.json.status, 'password_updated');

    const oldPwLogin = await reqJson('POST', '/auth/v1/oidc/authorize', {
      email: aliceEmail,
      password: STRONG_PASS,
    });
    assert.equal(oldPwLogin.json.status, 'invalid_credentials');

    const newPwLogin = await reqJson('POST', '/auth/v1/oidc/authorize', {
      email: aliceEmail,
      password: NEW_PASS,
    });
    assert.equal(newPwLogin.status, 202);
    assert.equal(newPwLogin.json.status, 'authenticated');
    pass('2. Password register, login, /api/demo/me, logout, and reset via outbox');

    // -----------------------------------------------------------------------
    // 3. Magic link request -> outbox -> verify -> session -> replay fails
    // -----------------------------------------------------------------------
    const mlReq = await reqJson('POST', '/auth/v1/magic-link/request', { email: aliceEmail });
    assert.equal(mlReq.status, 202);
    const mlEmail = await latestEmailFromD1(aliceEmail, 'sign-in link');
    const mlMatch = mlEmail.text_body.match(/[?&]token=([A-Za-z0-9_-]+)/);
    assert.ok(mlMatch, `magic token not found in: ${mlEmail.text_body}`);
    const magicToken = decodeURIComponent(mlMatch[1]);

    const mlVerify = await reqJson('POST', '/auth/v1/magic-link/verify', { token: magicToken });
    assert.equal(mlVerify.status, 202);
    assert.ok(mlVerify.cookie.includes('session_token='));
    const meMl = await reqJson('GET', '/api/demo/me', undefined, mlVerify.cookie);
    assert.equal(meMl.json.authenticated, true);
    assert.equal(meMl.json.email, aliceEmail);

    const mlReplay = await reqJson('POST', '/auth/v1/magic-link/verify', { token: magicToken });
    assert.equal(mlReplay.status, 401);
    pass('3. Magic link flow and single-use replay rejection');

    // -----------------------------------------------------------------------
    // 4. Email OTP request -> outbox -> wrong fails -> valid succeeds -> replay fails
    // -----------------------------------------------------------------------
    const otpReq = await reqJson('POST', '/auth/v1/email-otp/request', { email: aliceEmail });
    assert.equal(otpReq.status, 202);
    const otpEmail = await latestEmailFromD1(aliceEmail, 'verification code');
    const otpMatch = otpEmail.text_body.match(/verification code is:\s*(\d{6})/i);
    assert.ok(otpMatch, `OTP code not found in: ${otpEmail.text_body}`);
    const otpCode = otpMatch[1];

    const wrongCode = otpCode === '000000' ? '111111' : '000000';
    const otpWrong = await reqJson('POST', '/auth/v1/email-otp/verify', {
      email: aliceEmail,
      code: wrongCode,
    });
    assert.equal(otpWrong.status, 401);

    const otpValid = await reqJson('POST', '/auth/v1/email-otp/verify', {
      email: aliceEmail,
      code: otpCode,
    });
    assert.equal(otpValid.status, 202);
    assert.ok(otpValid.cookie.includes('session_token='));

    const otpReplay = await reqJson('POST', '/auth/v1/email-otp/verify', {
      email: aliceEmail,
      code: otpCode,
    });
    assert.equal(otpReplay.status, 401);
    pass('4. Email OTP flow, wrong-code rejection, and replay rejection');

    // -----------------------------------------------------------------------
    // 5. TOTP MFA enroll start -> RFC 6238 confirm -> login mfa_required -> /auth/v1/mfa
    // -----------------------------------------------------------------------
    const totpStart = await reqJson('POST', '/auth/v1/mfa/totp/enroll/start', {}, otpValid.cookie);
    assert.equal(totpStart.status, 200);
    assert.ok(totpStart.json.secret);
    assert.ok(totpStart.json.otpauth_uri.startsWith('otpauth://totp/'));

    const nowStep = Math.floor(Date.now() / 1000 / 30);
    // Use step - 1 (within tolerance=1) to confirm so current step stays unspent for login!
    const enrollCode = generateTotp(totpStart.json.secret, nowStep - 1);
    const totpConfirm = await reqJson(
      'POST',
      '/auth/v1/mfa/totp/enroll/confirm',
      { code: enrollCode },
      otpValid.cookie,
    );
    assert.equal(totpConfirm.status, 200);
    assert.equal(totpConfirm.json.status, 'enrolled');

    const mfaLogin = await reqJson('POST', '/auth/v1/oidc/authorize', {
      email: aliceEmail,
      password: NEW_PASS,
    });
    assert.equal(mfaLogin.status, 200);
    assert.equal(mfaLogin.json.status, 'mfa_required');
    assert.ok(mfaLogin.json.challenge_id);

    const loginCode = generateTotp(totpStart.json.secret, nowStep);
    const mfaFinish = await reqJson('POST', '/auth/v1/mfa', {
      challenge_id: mfaLogin.json.challenge_id,
      code: loginCode,
    });
    assert.equal(mfaFinish.status, 202);
    assert.equal(mfaFinish.json.status, 'authenticated');
    assert.ok(mfaFinish.cookie.includes('session_token='));
    pass('5. TOTP MFA enrollment, RFC 6238 verification, and login challenge');

    // -----------------------------------------------------------------------
    // 6. WebAuthn Passkey ES256 register + passwordless login + counter replay rejection
    // -----------------------------------------------------------------------
    const esAuth = createEs256Authenticator();
    const waRegStart = await reqJson(
      'POST',
      '/auth/v1/webauthn/register/start',
      { user_id: aliceId, email: aliceEmail },
      mfaFinish.cookie,
    );
    assert.equal(waRegStart.status, 200);
    assert.ok(waRegStart.json.session);
    assert.equal(waRegStart.json.publicKey.rp.id, RP_ID);

    const waRegFin = await reqJson(
      'POST',
      '/auth/v1/webauthn/register/finish',
      buildRegistrationPayload(esAuth, waRegStart.json.session, waRegStart.json.publicKey.challenge, 'Alice ES256 Key'),
      mfaFinish.cookie,
    );
    assert.equal(waRegFin.status, 200);
    assert.equal(waRegFin.json.name, 'Alice ES256 Key');

    const pkLoginStart1 = await reqJson('POST', '/auth/v1/passkey/login/start', { email: aliceEmail });
    assert.equal(pkLoginStart1.status, 200);
    const pkLoginFin1 = await reqJson(
      'POST',
      '/auth/v1/passkey/login/finish',
      buildAssertionPayload(esAuth, pkLoginStart1.json.session, pkLoginStart1.json.publicKey.challenge, 1),
    );
    assert.equal(pkLoginFin1.status, 202);
    assert.ok(pkLoginFin1.cookie.includes('session_token='));

    // Counter replay (equal counter = 1) must be rejected.
    const pkReplayStart = await reqJson('POST', '/auth/v1/passkey/login/start', { email: aliceEmail });
    assert.equal(pkReplayStart.status, 200);
    const pkReplayFin = await reqJson(
      'POST',
      '/auth/v1/passkey/login/finish',
      buildAssertionPayload(esAuth, pkReplayStart.json.session, pkReplayStart.json.publicKey.challenge, 1),
    );
    assert.notEqual(pkReplayFin.status, 202);
    assert.ok(pkReplayFin.status >= 400, `expected error on counter replay, got ${pkReplayFin.status}`);
    pass('6. WebAuthn ES256 passkey registration, passwordless login, and counter replay rejection');

    // -----------------------------------------------------------------------
    // 7. Story 00 Platform Ownership: Open -> wrong secret -> mailbox proof -> Closed
    // -----------------------------------------------------------------------
    const ownInitial = await reqJson('GET', '/auth/v1/platform/ownership');
    assert.equal(ownInitial.status, 200);
    assert.equal(ownInitial.json.state, 'open');
    assert.equal(ownInitial.json.owner, null);

    const ownerEmail = 'owner@platform.test';
    const regOwner = await reqJson('POST', '/auth/v1/users/register', {
      email: ownerEmail,
      password: STRONG_PASS,
      preferred_username: 'platform_owner',
    });
    assert.equal(regOwner.status, 200);
    const ownerId = regOwner.json.id;

    const loginOwner = await reqJson('POST', '/auth/v1/oidc/authorize', {
      email: ownerEmail,
      password: STRONG_PASS,
    });
    assert.equal(loginOwner.status, 202);
    const ownerCookie = loginOwner.cookie;

    const badSecret = await reqJson(
      'POST',
      '/auth/v1/platform/ownership/start',
      { secret: 'wrong-secret' },
      ownerCookie,
    );
    assert.equal(badSecret.status, 403);

    const startOwn = await reqJson(
      'POST',
      '/auth/v1/platform/ownership/start',
      { secret: SETUP_SECRET },
      ownerCookie,
    );
    assert.equal(startOwn.status, 200);
    assert.equal(startOwn.json.status, 'verification_sent');

    // Before claiming SuperAdmin, owner cannot access /api/demo/outbox (HTTP 403).
    const preClaimOutbox = await reqJson('GET', '/api/demo/outbox', undefined, ownerCookie);
    assert.equal(preClaimOutbox.status, 403);
    assert.equal(preClaimOutbox.json.error, 'forbidden');

    const ownEmail = await latestEmailFromD1(ownerEmail, 'platform owner');
    const ownTokenMatch = ownEmail.text_body.match(/Platform setup verification token:\s*([A-Za-z0-9_-]+)/);
    assert.ok(ownTokenMatch, `ownership token not found in: ${ownEmail.text_body}`);
    const ownToken = ownTokenMatch[1];

    const claimOwn = await reqJson(
      'POST',
      '/auth/v1/platform/ownership/claim',
      { token: ownToken },
      ownerCookie,
    );
    assert.equal(claimOwn.status, 200);
    assert.equal(claimOwn.json.owner, ownerId);

    const ownClosed = await reqJson('GET', '/auth/v1/platform/ownership');
    assert.equal(ownClosed.status, 200);
    assert.equal(ownClosed.json.state, 'closed');
    assert.equal(ownClosed.json.owner, ownerId);

    const secondClaim = await reqJson(
      'POST',
      '/auth/v1/platform/ownership/start',
      { secret: SETUP_SECRET },
      ownerCookie,
    );
    assert.equal(secondClaim.status, 409);

    const meOwner = await reqJson('GET', '/api/demo/me', undefined, ownerCookie);
    assert.equal(meOwner.json.is_super_admin, true);
    assert.equal(meOwner.json.role, 'super_admin');

    // Once SuperAdmin ownership is claimed, /api/demo/outbox returns HTTP 200.
    const superAdminOutbox = await reqJson('GET', '/api/demo/outbox', undefined, ownerCookie);
    assert.equal(superAdminOutbox.status, 200);
    assert.ok(Array.isArray(superAdminOutbox.json.emails) && superAdminOutbox.json.emails.length >= 4);
    assert.equal(superAdminOutbox.json.emails[0].delivery_status, 'captured');
    assert.equal(superAdminOutbox.json.emails[0].delivery_error, null);
    pass('7. Story 00 Platform Ownership setup, claim, closed gate, and SuperAdmin outbox access');

    // -----------------------------------------------------------------------
    // 8. Story 02 Multi-Tenancy: create tenants, appoint & transfer TenantOwner,
    //    invite -> outbox -> accept -> activate -> members -> suspend beta
    // -----------------------------------------------------------------------
    const createAcme = await reqJson(
      'POST',
      '/auth/v1/tenants',
      { id: 'acme', subdomain: 'acme', name: 'Acme Corp' },
      ownerCookie,
    );
    assert.equal(createAcme.status, 200);
    assert.equal(createAcme.json.id, 'acme');

    const createBeta = await reqJson(
      'POST',
      '/auth/v1/tenants',
      { id: 'beta', subdomain: 'beta', name: 'Beta LLC' },
      ownerCookie,
    );
    assert.equal(createBeta.status, 200);
    assert.equal(createBeta.json.id, 'beta');

    const listTenants = await reqJson('GET', '/auth/v1/tenants', undefined, ownerCookie);
    assert.equal(listTenants.status, 200);
    assert.equal(listTenants.json.tenants.length, 2);

    // Register Sam and Pat for TenantOwner appointment + atomic transfer.
    const regSam = await reqJson('POST', '/auth/v1/users/register', {
      email: 'sam@acme.test',
      password: STRONG_PASS,
      preferred_username: 'sam',
    });
    assert.equal(regSam.status, 200);
    const samId = regSam.json.id;

    const regPat = await reqJson('POST', '/auth/v1/users/register', {
      email: 'pat@acme.test',
      password: STRONG_PASS,
      preferred_username: 'pat',
    });
    assert.equal(regPat.status, 200);
    const patId = regPat.json.id;

    const appointSam = await reqJson(
      'POST',
      '/auth/v1/tenants/acme/owner',
      { account_id: samId },
      ownerCookie,
    );
    assert.equal(appointSam.status, 200);
    assert.equal(appointSam.json.operation, 'appointed');

    // Grant Pat active Administrator role in acme so Pat can receive ownership transfer.
    const grantPat = await reqJson(
      'POST',
      '/auth/v1/tenants/acme/roles',
      { action: 'grant', account_id: patId, role: 'administrator' },
      ownerCookie,
    );
    assert.equal(grantPat.status, 200);

    const transferOwner = await reqJson(
      'POST',
      '/auth/v1/tenants/acme/owner',
      { from_account_id: samId, to_account_id: patId },
      ownerCookie,
    );
    assert.equal(transferOwner.status, 200);
    assert.equal(transferOwner.json.operation, 'transferred');
    assert.equal(transferOwner.json.owner, patId);

    // Pat (now sole TenantOwner) signs in and invites Alex.
    const loginPat = await reqJson('POST', '/auth/v1/oidc/authorize', {
      email: 'pat@acme.test',
      password: STRONG_PASS,
    });
    assert.equal(loginPat.status, 202);
    const patCookie = loginPat.cookie;

    const alexEmail = 'alex@acme.test';
    const inviteAlex = await reqJson(
      'POST',
      '/auth/v1/tenants/acme/invitations',
      { email: alexEmail, role: 'ordinary_member' },
      patCookie,
    );
    assert.equal(inviteAlex.status, 200);
    const invitationId = inviteAlex.json.id;
    assert.ok(invitationId);

    // Non-SuperAdmin TenantOwner Pat still cannot access /api/demo/outbox (HTTP 403).
    const patOutbox = await reqJson('GET', '/api/demo/outbox', undefined, patCookie);
    assert.equal(patOutbox.status, 403);

    const invEmail = await latestEmailForSuperAdmin(ownerCookie, alexEmail, 'Invitation to join acme');
    const proofMatch = invEmail.text_body.match(/Mailbox proof:\s*([A-Za-z0-9_-]+)/i);
    assert.ok(proofMatch, `invitation proof not found in: ${invEmail.text_body}`);
    const invProof = proofMatch[1];

    // Missing proof must fail with 400.
    const acceptNoProof = await reqJson('POST', '/auth/v1/tenants/acme/invitations/accept', {
      invitation_id: invitationId,
    });
    assert.equal(acceptNoProof.status, 400);

    // Accept with mailbox proof -> inactive.
    const acceptOk = await reqJson('POST', '/auth/v1/tenants/acme/invitations/accept', {
      invitation_id: invitationId,
      proof: invProof,
    });
    assert.equal(acceptOk.status, 200);
    assert.equal(acceptOk.json.account_state, 'inactive');
    const alexAccountId = acceptOk.json.account_id;
    assert.ok(alexAccountId);

    // Activate with password -> active.
    const activateOk = await reqJson('POST', '/auth/v1/tenants/acme/invitations/activate', {
      account_id: alexAccountId,
      password: STRONG_PASS,
    });
    assert.equal(activateOk.status, 200);
    assert.equal(activateOk.json.account_state, 'active');

    // Pat lists tenant members and sees Alex with linked username_password.
    const membersRes = await reqJson('GET', '/auth/v1/tenants/acme/members', undefined, patCookie);
    assert.equal(membersRes.status, 200);
    const alexMember = membersRes.json.members.find((m) => m.account_id === alexAccountId);
    assert.ok(alexMember, 'Alex must appear in acme members list');
    assert.equal(alexMember.state, 'active');
    assert.deepEqual(alexMember.linked_methods, ['username_password']);

    // SuperAdmin suspends beta.
    const suspendBeta = await reqJson('POST', '/auth/v1/tenants/beta/suspend', {}, ownerCookie);
    assert.equal(suspendBeta.status, 200);
    assert.equal(suspendBeta.json.status, 'suspended');
    pass('8. Story 02 Multi-Tenancy: tenants, owner appointment/transfer, invitation lifecycle, members, and suspend');

    // -----------------------------------------------------------------------
    // 9. Story 03 Cedar & Boundaries: sales vs payroll, cross-tenant beta,
    //    central admin denied, suspended tenant denied
    // -----------------------------------------------------------------------
    const grantSales = await reqJson(
      'POST',
      '/api/demo/tenants/acme/grant-report',
      { account_id: alexAccountId, report: 'sales' },
      patCookie,
    );
    assert.equal(grantSales.status, 200);

    const loginAlex = await reqJson('POST', '/auth/v1/oidc/authorize', {
      email: alexEmail,
      password: STRONG_PASS,
    });
    assert.equal(loginAlex.status, 202);
    const alexCookie = loginAlex.cookie;

    const authSales = await reqJson(
      'POST',
      '/auth/v1/tenants/acme/authorize',
      { report: 'sales' },
      alexCookie,
    );
    assert.equal(authSales.status, 200);
    assert.equal(authSales.json.decision, 'allowed');

    const authPayroll = await reqJson(
      'POST',
      '/auth/v1/tenants/acme/authorize',
      { report: 'payroll' },
      alexCookie,
    );
    assert.equal(authPayroll.status, 200);
    assert.equal(authPayroll.json.decision, 'denied');

    const authAcmeApp = await reqJson(
      'POST',
      '/auth/v1/tenants/acme/authorize',
      { service: 'acme' },
      alexCookie,
    );
    assert.equal(authAcmeApp.status, 200);
    assert.equal(authAcmeApp.json.decision, 'allowed');

    const authCrossTenant = await reqJson(
      'POST',
      '/auth/v1/tenants/acme/authorize',
      { service: 'beta' },
      alexCookie,
    );
    assert.equal(authCrossTenant.status, 200);
    assert.equal(authCrossTenant.json.decision, 'denied');

    const authBetaSuspended = await reqJson(
      'POST',
      '/auth/v1/tenants/beta/authorize',
      { service: 'beta' },
      alexCookie,
    );
    assert.equal(authBetaSuspended.status, 200);
    assert.equal(authBetaSuspended.json.decision, 'denied');

    const authCentralAdmin = await reqJson(
      'POST',
      '/auth/v1/tenants/acme/authorize',
      { service: 'central_administration' },
      alexCookie,
    );
    assert.equal(authCentralAdmin.status, 200);
    assert.equal(authCentralAdmin.json.decision, 'denied');

    // Suspend acme and verify Cedar immediately denies Alex's sales report and app access.
    const suspendAcme = await reqJson('POST', '/auth/v1/tenants/acme/suspend', {}, ownerCookie);
    assert.equal(suspendAcme.status, 200);

    const authAcmeAfterSuspend = await reqJson(
      'POST',
      '/auth/v1/tenants/acme/authorize',
      { report: 'sales' },
      alexCookie,
    );
    assert.equal(authAcmeAfterSuspend.status, 200);
    assert.equal(authAcmeAfterSuspend.json.decision, 'denied');
    pass('9. Story 03 Cedar policies and tenant/central-admin/suspended boundaries');

    // -----------------------------------------------------------------------
    // 10. Fail-closed Audit Log verification
    // -----------------------------------------------------------------------
    const auditRes = await reqJson('GET', '/api/demo/audit', undefined, ownerCookie);
    assert.equal(auditRes.status, 200);
    const actions = new Set(auditRes.json.logs.map((l) => l.action));
    for (const expectedAction of [
      'platform.ownership_start',
      'platform.ownership_claim',
      'tenant.create',
      'tenant.owner',
      'tenant.roles',
      'tenant.invitation_create',
      'tenant.invitation_accept',
      'tenant.invitation_activate',
      'tenant.suspend',
      'magic_link.verify',
      'email_otp.verify',
      'mfa.totp_enroll_confirm',
      'passkey.register_finish',
    ]) {
      assert.ok(actions.has(expectedAction), `Missing expected audit action: ${expectedAction}`);
    }
    pass('10. Fail-closed audit log recorded all expected mutations');

    // -----------------------------------------------------------------------
    // 11. Separated routes, passkey-first registration, email-first registration,
    //     /api/demo/password/set, /api/demo/passkeys, and /api/demo/tenants/{id}/invitations
    // -----------------------------------------------------------------------
    const rootUnauth = await reqJson('GET', '/');
    assert.equal(rootUnauth.status, 302);
    assert.equal(rootUnauth.res.headers.get('location'), '/login');

    const dashUnauth = await reqJson('GET', '/dashboard');
    assert.equal(dashUnauth.status, 302);
    assert.equal(dashUnauth.res.headers.get('location'), '/login');

    const loginPage = await reqJson('GET', '/login');
    assert.equal(loginPage.status, 200);
    assert.ok((loginPage.res.headers.get('content-type') || '').includes('text/html'));
    assert.ok(!loginPage.json.raw.includes('Captured Email Inbox'), '/login must not include Captured Email Inbox');
    assert.ok(!loginPage.json.raw.includes('/api/demo/outbox'), '/login must not call /api/demo/outbox');

    const registerPage = await reqJson('GET', '/register');
    assert.equal(registerPage.status, 200);
    assert.ok((registerPage.res.headers.get('content-type') || '').includes('text/html'));
    assert.ok(!registerPage.json.raw.includes('Captured Email Inbox'), '/register must not include Captured Email Inbox');
    assert.ok(!registerPage.json.raw.includes('/api/demo/outbox'), '/register must not call /api/demo/outbox');

    // Passkey-first registration for a brand-new user (no password required).
    const pkFirstEmail = 'pkfirst@example.com';
    const pkFirstAuth = createEs256Authenticator();
    const pkFirstStart = await reqJson('POST', '/api/demo/passkey-register/start', {
      email: pkFirstEmail,
      name: 'MacBook Touch ID',
    });
    assert.equal(pkFirstStart.status, 200);
    assert.ok(pkFirstStart.json.session);
    assert.equal(pkFirstStart.json.publicKey.rp.id, RP_ID);

    const pkFirstFin = await reqJson(
      'POST',
      '/api/demo/passkey-register/finish',
      buildRegistrationPayload(
        pkFirstAuth,
        pkFirstStart.json.session,
        pkFirstStart.json.publicKey.challenge,
        'MacBook Touch ID',
      ),
    );
    assert.equal(pkFirstFin.status, 200);
    assert.equal(pkFirstFin.json.status, 'authenticated');
    assert.ok(pkFirstFin.cookie.includes('session_token='));

    const rootAuth = await reqJson('GET', '/', undefined, pkFirstFin.cookie);
    assert.equal(rootAuth.status, 302);
    assert.equal(rootAuth.res.headers.get('location'), '/dashboard');

    const dashAuth = await reqJson('GET', '/dashboard', undefined, pkFirstFin.cookie);
    assert.equal(dashAuth.status, 200);
    assert.ok((dashAuth.res.headers.get('content-type') || '').includes('text/html'));

    const mePkFirst = await reqJson('GET', '/api/demo/me', undefined, pkFirstFin.cookie);
    assert.equal(mePkFirst.status, 200);
    assert.equal(mePkFirst.json.authenticated, true);
    assert.equal(mePkFirst.json.email, pkFirstEmail);
    assert.equal(mePkFirst.json.has_password, false);

    const listPk = await reqJson('GET', '/api/demo/passkeys', undefined, pkFirstFin.cookie);
    assert.equal(listPk.status, 200);
    assert.equal(listPk.json.passkeys.length, 1);
    assert.equal(listPk.json.passkeys[0].name, 'MacBook Touch ID');

    // Duplicate passkey-first registration by another unauthenticated caller must fail with 409.
    const dupPkStart = await reqJson('POST', '/api/demo/passkey-register/start', {
      email: pkFirstEmail,
    });
    assert.equal(dupPkStart.status, 409);

    // Sign in with the passkey-first credential via standard /auth/v1/passkey/login/*.
    const pkFirstLoginStart = await reqJson('POST', '/auth/v1/passkey/login/start', {
      email: pkFirstEmail,
    });
    assert.equal(pkFirstLoginStart.status, 200);
    const pkFirstLoginFin = await reqJson(
      'POST',
      '/auth/v1/passkey/login/finish',
      buildAssertionPayload(
        pkFirstAuth,
        pkFirstLoginStart.json.session,
        pkFirstLoginStart.json.publicKey.challenge,
        1,
      ),
    );
    assert.equal(pkFirstLoginFin.status, 202);
    assert.ok(pkFirstLoginFin.cookie.includes('session_token='));

    // Passkey-first user sets a password from Security via /api/demo/password/set.
    const setPw = await reqJson(
      'POST',
      '/api/demo/password/set',
      { password: STRONG_PASS, confirm_password: STRONG_PASS },
      pkFirstLoginFin.cookie,
    );
    assert.equal(setPw.status, 200);
    assert.equal(setPw.json.has_password, true);

    const meAfterPw = await reqJson('GET', '/api/demo/me', undefined, pkFirstLoginFin.cookie);
    assert.equal(meAfterPw.json.has_password, true);

    // Changing password now requires current_password.
    const changePwMissing = await reqJson(
      'POST',
      '/api/demo/password/set',
      { password: NEW_PASS, confirm_password: NEW_PASS },
      pkFirstLoginFin.cookie,
    );
    assert.equal(changePwMissing.status, 400);

    const changePwOk = await reqJson(
      'POST',
      '/api/demo/password/set',
      { current_password: STRONG_PASS, password: NEW_PASS, confirm_password: NEW_PASS },
      pkFirstLoginFin.cookie,
    );
    assert.equal(changePwOk.status, 200);

    const pwLoginAfterSet = await reqJson('POST', '/auth/v1/oidc/authorize', {
      email: pkFirstEmail,
      password: NEW_PASS,
    });
    assert.equal(pwLoginAfterSet.status, 202);

    // Email-first registration with Magic Link and 6-digit OTP.
    const mlRegEmail = 'magic-new@example.com';
    const ensureMl = await reqJson('POST', '/api/demo/email-register', { email: mlRegEmail });
    assert.equal(ensureMl.status, 200);
    const reqMlNew = await reqJson('POST', '/auth/v1/magic-link/request', { email: mlRegEmail });
    assert.equal(reqMlNew.status, 202);
    const mlNewMail = await latestEmailForSuperAdmin(ownerCookie, mlRegEmail, 'sign-in link');
    const mlNewToken = decodeURIComponent(mlNewMail.text_body.match(/[?&]token=([A-Za-z0-9_-]+)/)[1]);
    const verMlNew = await reqJson('POST', '/auth/v1/magic-link/verify', { token: mlNewToken });
    assert.equal(verMlNew.status, 202);
    assert.ok(verMlNew.cookie.includes('session_token='));

    const otpRegEmail = 'otp-new@example.com';
    const ensureOtp = await reqJson('POST', '/api/demo/email-register', { email: otpRegEmail });
    assert.equal(ensureOtp.status, 200);
    const reqOtpNew = await reqJson('POST', '/auth/v1/email-otp/request', { email: otpRegEmail });
    assert.equal(reqOtpNew.status, 202);
    const otpNewMail = await latestEmailForSuperAdmin(ownerCookie, otpRegEmail, 'verification code');
    const otpNewCode = otpNewMail.text_body.match(/verification code is:\s*(\d{6})/i)[1];
    const verOtpNew = await reqJson('POST', '/auth/v1/email-otp/verify', {
      email: otpRegEmail,
      code: otpNewCode,
    });
    assert.equal(verOtpNew.status, 202);
    assert.ok(verOtpNew.cookie.includes('session_token='));

    // Invitations list demo endpoint works for SuperAdmin.
    const invList = await reqJson('GET', '/api/demo/tenants/acme/invitations', undefined, ownerCookie);
    assert.equal(invList.status, 200);
    assert.ok(Array.isArray(invList.json.invitations) && invList.json.invitations.length >= 1);

    pass('11. Separated routes, passkey-first & email-first registration, password/set, and invitations list');

    // -----------------------------------------------------------------------
    // 12. Per-request Cloudflare SEND_EMAIL binding forwarding & address format
    // -----------------------------------------------------------------------
    const mockWrapperSource = `
      import InnerWorker from './index.js';
      const sentPayloads = [];
      let callCount = 0;
      export default {
        async fetch(request, env, ctx) {
          const url = new URL(request.url);
          if (url.pathname === '/__test_sent_emails') {
            return new Response(JSON.stringify({ sent: sentPayloads, callCount }), {
              headers: { 'Content-Type': 'application/json' },
            });
          }
          const shouldFail = request.headers.get('x-mock-email-fail') === '1';
          const requestSeq = ++callCount;
          const patchedEnv = {
            ...env,
            SEND_EMAIL: {
              async send(message) {
                sentPayloads.push({ requestSeq, message });
                if (shouldFail) {
                  throw new Error('mock send failure #' + requestSeq);
                }
                return { messageId: 'cf-mock-msg-' + requestSeq };
              },
            },
          };
          const inner = new InnerWorker(ctx, patchedEnv);
          return inner.fetch(request);
        },
      };
    `;
    const mockRawOptions = {
      modulesRoot: path.join(__dirname, 'build'),
      modules: [
        {
          type: 'ESModule',
          path: path.join(__dirname, 'build/__mock_email_wrapper.mjs'),
          contents: mockWrapperSource,
        },
        { type: 'ESModule', path: path.join(__dirname, 'build/index.js') },
        { type: 'CompiledWasm', path: path.join(__dirname, 'build/index_bg.wasm') },
      ],
      d1Databases: { DB: 'test-multitenant-email-db' },
      bindings: {
        PLATFORM_SETUP_SECRET: SETUP_SECRET,
        EMAIL_FROM: 'auth@ewetumo.com',
      },
      compatibilityDate: '2026-05-12',
    };
    const mfEmail = new Miniflare(
      typeof convertV4MiniflareOptions === 'function'
        ? convertV4MiniflareOptions(mockRawOptions)
        : mockRawOptions,
    );
    try {
      const emailHealthRes = await mfEmail.dispatchFetch(`${BASE_URL}/api/demo/health`);
      assert.equal(emailHealthRes.status, 200);
      const emailHealth = await emailHealthRes.json();
      assert.equal(emailHealth.email_binding_configured, true);
      assert.equal(emailHealth.email_from, 'auth@ewetumo.com');

      const mockEmailAddr = 'cf-binding-user@example.com';
      const ensureRes = await mfEmail.dispatchFetch(`${BASE_URL}/api/demo/email-register`, {
        method: 'POST',
        headers: { 'Content-Type': 'application/json', Origin: BASE_URL },
        body: JSON.stringify({ email: mockEmailAddr }),
      });
      assert.equal(ensureRes.status, 200);

      // Request 1: SEND_EMAIL succeeds -> delivery_status = 'sent', plain string addresses.
      const mlRes = await mfEmail.dispatchFetch(`${BASE_URL}/auth/v1/magic-link/request`, {
        method: 'POST',
        headers: { 'Content-Type': 'application/json', Origin: BASE_URL },
        body: JSON.stringify({ email: mockEmailAddr }),
      });
      assert.equal(mlRes.status, 202);

      // Request 2: Per-request SEND_EMAIL rejects -> delivery_status = 'failed' + delivery_error.
      const otpFailRes = await mfEmail.dispatchFetch(`${BASE_URL}/auth/v1/email-otp/request`, {
        method: 'POST',
        headers: {
          'Content-Type': 'application/json',
          Origin: BASE_URL,
          'x-mock-email-fail': '1',
        },
        body: JSON.stringify({ email: mockEmailAddr }),
      });
      assert.equal(otpFailRes.status, 202);

      const capturedRes = await mfEmail.dispatchFetch(`${BASE_URL}/__test_sent_emails`);
      assert.equal(capturedRes.status, 200);
      const { sent } = await capturedRes.json();
      assert.equal(sent.length, 2, `expected 2 forwarded emails, got ${sent.length}`);
      assert.notEqual(sent[0].requestSeq, sent[1].requestSeq, 'must use per-request SEND_EMAIL binding');

      // Plain string addresses when display name is absent (Cloudflare EmailMessageBuilder schema).
      assert.equal(typeof sent[0].message.from, 'string');
      assert.equal(sent[0].message.from, 'auth@ewetumo.com');
      assert.ok(Array.isArray(sent[0].message.to));
      assert.equal(typeof sent[0].message.to[0], 'string');
      assert.equal(sent[0].message.to[0], mockEmailAddr);

      const emailDb = await mfEmail.getD1Database('DB');
      const { results: emailRows } = await emailDb
        .prepare('SELECT subject, delivery_status, delivery_error FROM demo_outbox ORDER BY created_at ASC, id ASC')
        .all();
      assert.equal(emailRows.length, 2);
      const sentRow = emailRows.find((r) => r.subject.toLowerCase().includes('sign-in link'));
      const failedRow = emailRows.find((r) => r.subject.toLowerCase().includes('verification code'));
      assert.ok(sentRow && failedRow, 'expected both magic link and OTP rows in demo_outbox');
      assert.equal(sentRow.delivery_status, 'sent');
      assert.equal(sentRow.delivery_error, null);
      assert.equal(failedRow.delivery_status, 'failed');
      assert.ok(
        typeof failedRow.delivery_error === 'string' && failedRow.delivery_error.includes('mock send failure'),
        `expected failure message in delivery_error, got ${failedRow.delivery_error}`,
      );
    } finally {
      await mfEmail.dispose();
    }
    pass('12. Per-request Cloudflare SEND_EMAIL forwards plain string addresses and records sent/failed status');

    console.log(`\nALL SERVICE ACCEPTANCE TESTS PASSED (${passed}/12 groups)`);
  } finally {
    await mf.dispose();
  }
}

runTests().catch((err) => {
  console.error('SERVICE TEST FAILED:', err);
  process.exit(1);
});
