// Build the WebAssembly worker and run end-to-end tests on Miniflare.
import assert from 'node:assert/strict';
import { execSync } from 'node:child_process';
import crypto from 'node:crypto';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const __filename = fileURLToPath(import.meta.url);
const __dirname = path.dirname(__filename);
const BASE_URL = 'http://localhost:8789';
const RP_ID = 'localhost';

// Build the WebAssembly bundle with worker-build.
execSync('worker-build --release', {
  cwd: __dirname,
  stdio: 'inherit',
});
console.log('PASS: worker-build --release');

// Encode a subset of CBOR types needed for COSE keys and attestation objects.
function encodeCborHeader(major, value) {
  if (value < 24) {
    return Buffer.from([(major << 5) | value]);
  }
  if (value <= 0xff) {
    return Buffer.from([(major << 5) | 24, value]);
  }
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
    assert.ok(Number.isInteger(value), 'CBOR integer must be whole');
    if (value >= 0) {
      return encodeCborHeader(0, value);
    }
    return encodeCborHeader(1, -1 - value);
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
    const parts = [encodeCborHeader(4, value.length)];
    for (const item of value) {
      parts.push(encodeCbor(item));
    }
    return Buffer.concat(parts);
  }
  if (value instanceof Map) {
    const parts = [encodeCborHeader(5, value.size)];
    for (const [k, v] of value.entries()) {
      parts.push(encodeCbor(k), encodeCbor(v));
    }
    return Buffer.concat(parts);
  }
  throw new Error(`Unsupported CBOR value type: ${typeof value}`);
}

function toBase64Url(buf) {
  return Buffer.from(buf).toString('base64url');
}

function sha256(data) {
  return crypto.createHash('sha256').update(data).digest();
}

function createEs256Authenticator(credentialId = crypto.randomBytes(32)) {
  const { publicKey, privateKey } = crypto.generateKeyPairSync('ec', {
    namedCurve: 'P-256',
  });
  const jwk = publicKey.export({ format: 'jwk' });
  const x = Buffer.from(jwk.x, 'base64url');
  const y = Buffer.from(jwk.y, 'base64url');
  assert.equal(x.length, 32);
  assert.equal(y.length, 32);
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

function createEdDsaAuthenticator(credentialId = crypto.randomBytes(32)) {
  const { publicKey, privateKey } = crypto.generateKeyPairSync('ed25519');
  const jwk = publicKey.export({ format: 'jwk' });
  const x = Buffer.from(jwk.x, 'base64url');
  assert.equal(x.length, 32);
  const coseKey = encodeCbor(
    new Map([
      [1, 1],
      [3, -8],
      [-1, 6],
      [-2, x],
    ]),
  );
  return {
    credentialId,
    coseKey,
    sign(signedData) {
      return crypto.sign(null, signedData, privateKey);
    },
  };
}

function buildRegistrationResponse(auth, challenge, origin = BASE_URL, rpId = RP_ID, signCount = 0) {
  const clientDataJSON = Buffer.from(
    JSON.stringify({
      type: 'webauthn.create',
      challenge,
      origin,
      crossOrigin: false,
    }),
    'utf8',
  );
  const rpIdHash = sha256(rpId);
  const flags = Buffer.from([0x45]); // UP | UV | AT
  const counterBuf = Buffer.alloc(4);
  counterBuf.writeUInt32BE(signCount, 0);
  const aaguid = Buffer.alloc(16, 0);
  const credIdLen = Buffer.alloc(2);
  credIdLen.writeUInt16BE(auth.credentialId.length, 0);
  const authData = Buffer.concat([rpIdHash, flags, counterBuf, aaguid, credIdLen, auth.credentialId, auth.coseKey]);
  const attestationObject = encodeCbor(
    new Map([
      ['fmt', 'none'],
      ['attStmt', new Map()],
      ['authData', authData],
    ]),
  );
  const id = toBase64Url(auth.credentialId);
  return {
    id,
    rawId: id,
    type: 'public-key',
    response: {
      clientDataJSON: toBase64Url(clientDataJSON),
      attestationObject: toBase64Url(attestationObject),
    },
  };
}

function buildAssertionResponse(auth, challenge, signCount, options = {}) {
  const origin = options.origin ?? BASE_URL;
  const rpId = options.rpId ?? RP_ID;
  const clientDataJSON = Buffer.from(
    JSON.stringify({
      type: 'webauthn.get',
      challenge,
      origin,
      crossOrigin: false,
    }),
    'utf8',
  );
  const rpIdHash = sha256(rpId);
  const flags = Buffer.from([0x05]); // UP | UV
  const counterBuf = Buffer.alloc(4);
  counterBuf.writeUInt32BE(signCount, 0);
  const authData = Buffer.concat([rpIdHash, flags, counterBuf]);
  const signedData = Buffer.concat([authData, sha256(clientDataJSON)]);
  const signature = Buffer.from(auth.sign(signedData));
  if (options.tamperSignature) {
    signature[signature.length - 1] ^= 0xff;
  }
  const id = toBase64Url(auth.credentialId);
  return {
    id,
    rawId: id,
    type: 'public-key',
    response: {
      clientDataJSON: toBase64Url(clientDataJSON),
      authenticatorData: toBase64Url(authData),
      signature: toBase64Url(signature),
      userHandle: null,
    },
  };
}

function extractCookieHeader(res) {
  const cookies = typeof res.headers.getSetCookie === 'function'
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
    d1Databases: { DB: 'test-db' },
    compatibilityDate: '2024-01-01',
  };
  const mf = new Miniflare(
    typeof convertV4MiniflareOptions === 'function'
      ? convertV4MiniflareOptions(rawOptions)
      : rawOptions,
  );

  async function postJson(urlPath, body, cookie = '') {
    const headers = { 'Content-Type': 'application/json' };
    if (cookie) {
      headers.Cookie = cookie;
    }
    return mf.dispatchFetch(`${BASE_URL}${urlPath}`, {
      method: 'POST',
      headers,
      body: JSON.stringify(body),
      redirect: 'manual',
    });
  }

  try {
    console.log('\n--- Basic page routes ---');
    const homeRes = await mf.dispatchFetch(`${BASE_URL}/`, { redirect: 'manual' });
    assert.equal(homeRes.status, 302);
    assert.equal(homeRes.headers.get('location'), '/register');

    const loginPageRes = await mf.dispatchFetch(`${BASE_URL}/login`);
    assert.equal(loginPageRes.status, 200);
    const loginHtml = await loginPageRes.text();
    assert.ok(loginHtml.includes('Login'));
    assert.ok(loginHtml.includes('Sign in with Passkey'));
    assert.ok(loginHtml.includes('role="tablist"'));
    assert.ok(loginHtml.includes('id="passkey-login-form"'));
    assert.ok(loginHtml.includes('id="passkey-email"'));
    assert.ok(loginHtml.includes('id="tab-passkey" class="tab-btn" aria-selected="true"'));
    assert.ok(loginHtml.includes('id="panel-password" role="tabpanel" aria-labelledby="tab-password" hidden'));

    const registerPageRes = await mf.dispatchFetch(`${BASE_URL}/register`);
    assert.equal(registerPageRes.status, 200);
    const registerHtml = await registerPageRes.text();
    assert.ok(registerHtml.includes('Register'));
    assert.ok(registerHtml.includes('Register with Passkey'));
    assert.ok(registerHtml.includes('role="tablist"'));
    assert.ok(registerHtml.includes('id="passkey-register-form"'));
    assert.ok(registerHtml.includes('id="passkey-email"'));
    assert.ok(registerHtml.includes('id="tab-passkey" class="tab-btn" aria-selected="true"'));
    assert.ok(registerHtml.includes('id="panel-password" role="tabpanel" aria-labelledby="tab-password" hidden'));
    console.log('PASS: basic page routes');

    console.log('\n--- Password registration, login, note, logout ---');
    const shortPwRes = await mf.dispatchFetch(`${BASE_URL}/register`, {
      method: 'POST',
      headers: { 'Content-Type': 'application/x-www-form-urlencoded' },
      body: new URLSearchParams({ email: 'short@example.com', password: '123' }).toString(),
      redirect: 'manual',
    });
    assert.equal(shortPwRes.status, 400);
    const shortPwHtml = await shortPwRes.text();
    assert.ok(shortPwHtml.includes('Password must be at least 6 characters'));
    assert.ok(shortPwHtml.includes('id="tab-password" class="tab-btn" aria-selected="true"'));
    assert.ok(shortPwHtml.includes('id="panel-passkey" role="tabpanel" aria-labelledby="tab-passkey" hidden'));

    const pwEmail = 'password-user@example.com';
    const pwRegRes = await mf.dispatchFetch(`${BASE_URL}/register`, {
      method: 'POST',
      headers: { 'Content-Type': 'application/x-www-form-urlencoded' },
      body: new URLSearchParams({ email: pwEmail, password: 'correct-horse-battery' }).toString(),
      redirect: 'manual',
    });
    assert.equal(pwRegRes.status, 302);
    assert.equal(pwRegRes.headers.get('location'), '/login?tab=password&registered=1');

    const pwLoginQueryRes = await mf.dispatchFetch(`${BASE_URL}/login?tab=password&registered=1`);
    assert.equal(pwLoginQueryRes.status, 200);
    const pwLoginQueryHtml = await pwLoginQueryRes.text();
    assert.ok(pwLoginQueryHtml.includes('id="tab-password" class="tab-btn" aria-selected="true"'));
    assert.ok(pwLoginQueryHtml.includes('id="panel-passkey" role="tabpanel" aria-labelledby="tab-passkey" hidden'));
    assert.ok(pwLoginQueryHtml.includes('Account created. Sign in with your email and password.'));

    const regTabQueryRes = await mf.dispatchFetch(`${BASE_URL}/register?tab=password`);
    assert.equal(regTabQueryRes.status, 200);
    const regTabQueryHtml = await regTabQueryRes.text();
    assert.ok(regTabQueryHtml.includes('id="tab-password" class="tab-btn" aria-selected="true"'));
    assert.ok(regTabQueryHtml.includes('id="panel-passkey" role="tabpanel" aria-labelledby="tab-passkey" hidden'));

    // Duplicate password registration must reject and keep existing password.
    const dupRegRes = await mf.dispatchFetch(`${BASE_URL}/register`, {
      method: 'POST',
      headers: { 'Content-Type': 'application/x-www-form-urlencoded' },
      body: new URLSearchParams({ email: pwEmail, password: 'attacker-password' }).toString(),
      redirect: 'manual',
    });
    assert.equal(dupRegRes.status, 400);
    const dupRegHtml = await dupRegRes.text();
    assert.ok(
      dupRegHtml.includes(
        'An account with this email already exists. Sign in first, then add a password or passkey on your dashboard.',
      ),
    );

    const pwLoginRes = await mf.dispatchFetch(`${BASE_URL}/login`, {
      method: 'POST',
      headers: { 'Content-Type': 'application/x-www-form-urlencoded' },
      body: new URLSearchParams({ email: pwEmail, password: 'correct-horse-battery' }).toString(),
      redirect: 'manual',
    });
    assert.equal(pwLoginRes.status, 302);
    const pwCookie = extractCookieHeader(pwLoginRes);
    assert.ok(pwCookie.length > 0);

    const pwDashRes = await mf.dispatchFetch(`${BASE_URL}/dashboard`, {
      headers: { Cookie: pwCookie },
      redirect: 'manual',
    });
    assert.equal(pwDashRes.status, 200);
    assert.ok((await pwDashRes.text()).includes(pwEmail));

    const pwNoteSave = await postJson('/api/note', { note: 'hello from password' }, pwCookie);
    assert.equal(pwNoteSave.status, 200);
    const pwNoteGet = await mf.dispatchFetch(`${BASE_URL}/api/note`, {
      headers: { Cookie: pwCookie },
    });
    assert.equal(pwNoteGet.status, 200);
    assert.equal((await pwNoteGet.json()).note, 'hello from password');

    const noPasskeyStart = await postJson('/api/passkey/login/start', { email: pwEmail });
    assert.equal(noPasskeyStart.status, 404);

    const pwLogout = await mf.dispatchFetch(`${BASE_URL}/logout`, {
      headers: { Cookie: pwCookie },
      redirect: 'manual',
    });
    assert.equal(pwLogout.status, 302);
    const loggedOutDash = await mf.dispatchFetch(`${BASE_URL}/dashboard`, {
      headers: { Cookie: pwCookie },
      redirect: 'manual',
    });
    assert.equal(loggedOutDash.status, 302);
    console.log('PASS: password flow and logout');

    console.log('\n--- Unauthenticated passkey list ---');
    const unauthPasskeys = await mf.dispatchFetch(`${BASE_URL}/api/passkeys`);
    assert.equal(unauthPasskeys.status, 401);
    console.log('PASS: unauthenticated /api/passkeys returns 401');

    console.log('\n--- P-256 (ES256) passkey registration and login ---');
    const esEmail = 'alice-es256@example.com';
    const esAuth = createEs256Authenticator();

    const esRegStartRes = await postJson('/api/passkey/register/start', {
      email: esEmail,
      name: 'Alice Laptop',
    });
    assert.equal(esRegStartRes.status, 200);
    const esRegStart = await esRegStartRes.json();
    assert.ok(esRegStart.challenge_id);
    assert.equal(esRegStart.options.rp.id, RP_ID);
    const algs = esRegStart.options.pubKeyCredParams.map((p) => p.alg);
    assert.ok(algs.includes(-7) && algs.includes(-8));

    const esRegCred = buildRegistrationResponse(esAuth, esRegStart.options.challenge);
    const esRegFinishRes = await postJson('/api/passkey/register/finish', {
      challenge_id: esRegStart.challenge_id,
      credential: esRegCred,
    });
    assert.equal(esRegFinishRes.status, 200);
    const esRegCookie = extractCookieHeader(esRegFinishRes);
    assert.ok(esRegCookie.length > 0);
    const esRegFinish = await esRegFinishRes.json();
    assert.equal(esRegFinish.status, 'ok');
    assert.equal(esRegFinish.email, esEmail);
    assert.equal(esRegFinish.credential_id, toBase64Url(esAuth.credentialId));
    assert.ok(esRegFinish.session_id);

    // Replaying the consumed registration challenge must return 401.
    const esRegReplay = await postJson('/api/passkey/register/finish', {
      challenge_id: esRegStart.challenge_id,
      credential: esRegCred,
    });
    assert.equal(esRegReplay.status, 401);

    // A passkey-only user must not authenticate with password login.
    const pwAttempt = await mf.dispatchFetch(`${BASE_URL}/login`, {
      method: 'POST',
      headers: { 'Content-Type': 'application/x-www-form-urlencoded' },
      body: new URLSearchParams({ email: esEmail, password: 'any-password' }).toString(),
      redirect: 'manual',
    });
    assert.equal(pwAttempt.status, 401);
    const pwAttemptHtml = await pwAttempt.text();
    assert.ok(pwAttemptHtml.includes('Invalid credentials'));
    assert.ok(pwAttemptHtml.includes('This account does not have a password yet. Sign in with your passkey and set a password on your dashboard.'));
    assert.ok(pwAttemptHtml.includes('id="tab-password" class="tab-btn" aria-selected="true"'));
    assert.ok(pwAttemptHtml.includes('id="panel-passkey" role="tabpanel" aria-labelledby="tab-passkey" hidden'));

    const esDashRes = await mf.dispatchFetch(`${BASE_URL}/dashboard`, {
      headers: { Cookie: esRegCookie },
    });
    assert.equal(esDashRes.status, 200);
    assert.ok((await esDashRes.text()).includes(esEmail));

    const esListRes = await mf.dispatchFetch(`${BASE_URL}/api/passkeys`, {
      headers: { Cookie: esRegCookie },
    });
    assert.equal(esListRes.status, 200);
    const esList = await esListRes.json();
    assert.equal(esList.passkeys.length, 1);
    assert.equal(esList.passkeys[0].name, 'Alice Laptop');
    assert.equal(esList.passkeys[0].counter, 0);
    assert.equal(esList.passkeys[0].last_used_at, null);

    await mf.dispatchFetch(`${BASE_URL}/logout`, {
      headers: { Cookie: esRegCookie },
      redirect: 'manual',
    });

    // First ES256 login with signCount = 1.
    const esLoginStartRes = await postJson('/api/passkey/login/start', { email: esEmail });
    assert.equal(esLoginStartRes.status, 200);
    const esLoginStart = await esLoginStartRes.json();
    assert.equal(esLoginStart.options.allowCredentials.length, 1);
    assert.equal(esLoginStart.options.allowCredentials[0].id, toBase64Url(esAuth.credentialId));

    const esAssertion1 = buildAssertionResponse(esAuth, esLoginStart.options.challenge, 1);
    const esLoginFinishRes = await postJson('/api/passkey/login/finish', {
      challenge_id: esLoginStart.challenge_id,
      credential: esAssertion1,
    });
    assert.equal(esLoginFinishRes.status, 200);
    const esLoginCookie = extractCookieHeader(esLoginFinishRes);
    assert.ok(esLoginCookie.length > 0);
    const esLoginFinish = await esLoginFinishRes.json();
    assert.equal(esLoginFinish.status, 'ok');
    assert.equal(esLoginFinish.email, esEmail);
    assert.equal(esLoginFinish.sign_count, 1);

    // Verify dashboard and note endpoints work with the passkey session.
    const esDash2 = await mf.dispatchFetch(`${BASE_URL}/dashboard`, {
      headers: { Cookie: esLoginCookie },
    });
    assert.equal(esDash2.status, 200);
    assert.ok((await esDash2.text()).includes(esEmail));

    const esNoteSave = await postJson('/api/note', { note: 'hello from ES256 passkey' }, esLoginCookie);
    assert.equal(esNoteSave.status, 200);
    const esNoteGet = await mf.dispatchFetch(`${BASE_URL}/api/note`, {
      headers: { Cookie: esLoginCookie },
    });
    assert.equal(esNoteGet.status, 200);
    assert.equal((await esNoteGet.json()).note, 'hello from ES256 passkey');

    // Second ES256 login with incremented signCount = 2 succeeds.
    const esLoginStart2 = await (await postJson('/api/passkey/login/start', { email: esEmail })).json();
    const esAssertion2 = buildAssertionResponse(esAuth, esLoginStart2.options.challenge, 2);
    const esLoginFinish2 = await postJson('/api/passkey/login/finish', {
      challenge_id: esLoginStart2.challenge_id,
      credential: esAssertion2,
    });
    assert.equal(esLoginFinish2.status, 200);
    assert.equal((await esLoginFinish2.json()).sign_count, 2);

    const esListAfter = await (await mf.dispatchFetch(`${BASE_URL}/api/passkeys`, {
      headers: { Cookie: esLoginCookie },
    })).json();
    assert.equal(esListAfter.passkeys[0].counter, 2);
    assert.notEqual(esListAfter.passkeys[0].last_used_at, null);

    // Equal signCount (2) must return 401.
    const replayEqStart = await (await postJson('/api/passkey/login/start', { email: esEmail })).json();
    const replayEqRes = await postJson('/api/passkey/login/finish', {
      challenge_id: replayEqStart.challenge_id,
      credential: buildAssertionResponse(esAuth, replayEqStart.options.challenge, 2),
    });
    assert.equal(replayEqRes.status, 401);

    // Lower signCount (1) must return 401.
    const replayLowStart = await (await postJson('/api/passkey/login/start', { email: esEmail })).json();
    const replayLowRes = await postJson('/api/passkey/login/finish', {
      challenge_id: replayLowStart.challenge_id,
      credential: buildAssertionResponse(esAuth, replayLowStart.options.challenge, 1),
    });
    assert.equal(replayLowRes.status, 401);
    console.log('PASS: ES256 registration, login, notes, counter update, and replay rejection');

    console.log('\n--- Second passkey excludeCredentials ---');
    const secondStartRes = await postJson('/api/passkey/register/start', {
      email: esEmail,
      name: 'Alice Phone',
    });
    assert.equal(secondStartRes.status, 200);
    const secondStart = await secondStartRes.json();
    assert.equal(secondStart.options.excludeCredentials.length, 1);
    assert.equal(secondStart.options.excludeCredentials[0].id, toBase64Url(esAuth.credentialId));
    console.log('PASS: excludeCredentials includes existing passkey');

    console.log('\n--- Negative security checks ---');
    // Tampered signature must return 401.
    const tamperStart = await (await postJson('/api/passkey/login/start', { email: esEmail })).json();
    const tamperRes = await postJson('/api/passkey/login/finish', {
      challenge_id: tamperStart.challenge_id,
      credential: buildAssertionResponse(esAuth, tamperStart.options.challenge, 10, {
        tamperSignature: true,
      }),
    });
    assert.equal(tamperRes.status, 401);

    // Replayed login challenge_id must return 401.
    const replayChallengeRes = await postJson('/api/passkey/login/finish', {
      challenge_id: tamperStart.challenge_id,
      credential: buildAssertionResponse(esAuth, tamperStart.options.challenge, 11),
    });
    assert.equal(replayChallengeRes.status, 401);

    // Wrong origin on registration and login must return 401.
    const wrongOriginRegStart = await (await postJson('/api/passkey/register/start', {
      email: 'evil-origin@example.com',
      name: 'Evil',
    })).json();
    const wrongOriginRegCred = buildRegistrationResponse(
      createEs256Authenticator(),
      wrongOriginRegStart.options.challenge,
      'https://evil.example.com',
    );
    const wrongOriginRegRes = await postJson('/api/passkey/register/finish', {
      challenge_id: wrongOriginRegStart.challenge_id,
      credential: wrongOriginRegCred,
    });
    assert.equal(wrongOriginRegRes.status, 401);

    const wrongOriginLoginStart = await (await postJson('/api/passkey/login/start', { email: esEmail })).json();
    const wrongOriginLoginRes = await postJson('/api/passkey/login/finish', {
      challenge_id: wrongOriginLoginStart.challenge_id,
      credential: buildAssertionResponse(esAuth, wrongOriginLoginStart.options.challenge, 12, {
        origin: 'https://evil.example.com',
      }),
    });
    assert.equal(wrongOriginLoginRes.status, 401);

    // Unknown email on login/start must return 404.
    const unknownRes = await postJson('/api/passkey/login/start', { email: 'nobody@example.com' });
    assert.equal(unknownRes.status, 404);
    console.log('PASS: tampered signature, challenge replay, wrong origin, and unknown email');

    console.log('\n--- Ed25519 (EdDSA) passkey registration and login ---');
    const edEmail = 'bob-ed25519@example.com';
    const edAuth = createEdDsaAuthenticator();
    const edRegStart = await (await postJson('/api/passkey/register/start', {
      email: edEmail,
      name: 'Bob Key',
    })).json();
    const edRegFinishRes = await postJson('/api/passkey/register/finish', {
      challenge_id: edRegStart.challenge_id,
      credential: buildRegistrationResponse(edAuth, edRegStart.options.challenge),
    });
    assert.equal(edRegFinishRes.status, 200);
    const edRegCookie = extractCookieHeader(edRegFinishRes);
    await mf.dispatchFetch(`${BASE_URL}/logout`, {
      headers: { Cookie: edRegCookie },
      redirect: 'manual',
    });

    const edLoginStart = await (await postJson('/api/passkey/login/start', { email: edEmail })).json();
    const edLoginFinishRes = await postJson('/api/passkey/login/finish', {
      challenge_id: edLoginStart.challenge_id,
      credential: buildAssertionResponse(edAuth, edLoginStart.options.challenge, 5),
    });
    assert.equal(edLoginFinishRes.status, 200);
    const edLoginCookie = extractCookieHeader(edLoginFinishRes);
    const edLoginFinish = await edLoginFinishRes.json();
    assert.equal(edLoginFinish.email, edEmail);
    assert.equal(edLoginFinish.sign_count, 5);

    const edDash = await mf.dispatchFetch(`${BASE_URL}/dashboard`, {
      headers: { Cookie: edLoginCookie },
    });
    assert.equal(edDash.status, 200);
    assert.ok((await edDash.text()).includes(edEmail));
    console.log('PASS: Ed25519 registration and login');

    console.log('\n--- Passkey-first user sets and changes password on dashboard ---');
    // Unauthenticated POST /account/password must be rejected.
    const unauthSetPw = await mf.dispatchFetch(`${BASE_URL}/account/password`, {
      method: 'POST',
      headers: { 'Content-Type': 'application/x-www-form-urlencoded' },
      body: new URLSearchParams({
        password: 'new-pass-123',
        confirm_password: 'new-pass-123',
      }).toString(),
      redirect: 'manual',
    });
    assert.equal(unauthSetPw.status, 401);

    // Cross-origin Origin or Referer header must be rejected with 403.
    const crossOriginSetPw = await mf.dispatchFetch(`${BASE_URL}/account/password`, {
      method: 'POST',
      headers: {
        'Content-Type': 'application/x-www-form-urlencoded',
        Cookie: edLoginCookie,
        Origin: 'https://evil.example.com',
      },
      body: new URLSearchParams({
        password: 'new-pass-123',
        confirm_password: 'new-pass-123',
      }).toString(),
      redirect: 'manual',
    });
    assert.equal(crossOriginSetPw.status, 403);

    const crossRefererSetPw = await mf.dispatchFetch(`${BASE_URL}/account/password`, {
      method: 'POST',
      headers: {
        'Content-Type': 'application/x-www-form-urlencoded',
        Cookie: edLoginCookie,
        Referer: 'https://evil.example.com/attack',
      },
      body: new URLSearchParams({
        password: 'new-pass-123',
        confirm_password: 'new-pass-123',
      }).toString(),
      redirect: 'manual',
    });
    assert.equal(crossRefererSetPw.status, 403);

    // Passkey-only dashboard must show Set Password form without current_password.
    const edDashBeforePw = await (await mf.dispatchFetch(`${BASE_URL}/dashboard`, {
      headers: { Cookie: edLoginCookie },
    })).text();
    assert.ok(edDashBeforePw.includes('No password set yet. Add one to also sign in with email and password.'));
    assert.ok(edDashBeforePw.includes('id="set-password-form"'));
    assert.ok(!edDashBeforePw.includes('id="change-password-form"'));

    // Mismatched confirmation must fail with 400.
    const mismatchSetPw = await mf.dispatchFetch(`${BASE_URL}/account/password`, {
      method: 'POST',
      headers: {
        'Content-Type': 'application/x-www-form-urlencoded',
        Cookie: edLoginCookie,
        Origin: BASE_URL,
      },
      body: new URLSearchParams({
        password: 'new-pass-123',
        confirm_password: 'different-pass',
      }).toString(),
      redirect: 'manual',
    });
    assert.equal(mismatchSetPw.status, 400);
    assert.ok((await mismatchSetPw.text()).includes('Passwords do not match.'));

    // Short password must fail with 400.
    const shortSetPw = await mf.dispatchFetch(`${BASE_URL}/account/password`, {
      method: 'POST',
      headers: {
        'Content-Type': 'application/x-www-form-urlencoded',
        Cookie: edLoginCookie,
        Origin: BASE_URL,
      },
      body: new URLSearchParams({
        password: '123',
        confirm_password: '123',
      }).toString(),
      redirect: 'manual',
    });
    assert.equal(shortSetPw.status, 400);
    assert.ok((await shortSetPw.text()).includes('Password must be at least 6 characters.'));

    // Valid initial password set succeeds and redirects to /dashboard?notice=password_saved.
    const edInitialPassword = 'passkey-then-password-1';
    const validSetPw = await mf.dispatchFetch(`${BASE_URL}/account/password`, {
      method: 'POST',
      headers: {
        'Content-Type': 'application/x-www-form-urlencoded',
        Cookie: edLoginCookie,
        Origin: BASE_URL,
      },
      body: new URLSearchParams({
        password: edInitialPassword,
        confirm_password: edInitialPassword,
      }).toString(),
      redirect: 'manual',
    });
    assert.equal(validSetPw.status, 302);
    assert.equal(validSetPw.headers.get('location'), '/dashboard?notice=password_saved');

    const edDashAfterPw = await (await mf.dispatchFetch(`${BASE_URL}/dashboard?notice=password_saved`, {
      headers: { Cookie: edLoginCookie },
    })).text();
    assert.ok(edDashAfterPw.includes('Password sign-in is enabled.'));
    assert.ok(edDashAfterPw.includes('Password saved. You can sign in with email and password.'));
    assert.ok(edDashAfterPw.includes('id="change-password-form"'));

    // Wrong current_password on change must fail with 400.
    const wrongCurrentPw = await mf.dispatchFetch(`${BASE_URL}/account/password`, {
      method: 'POST',
      headers: {
        'Content-Type': 'application/x-www-form-urlencoded',
        Cookie: edLoginCookie,
        Origin: BASE_URL,
      },
      body: new URLSearchParams({
        current_password: 'wrong-password',
        password: 'updated-password-2',
        confirm_password: 'updated-password-2',
      }).toString(),
      redirect: 'manual',
    });
    assert.equal(wrongCurrentPw.status, 400);
    assert.ok((await wrongCurrentPw.text()).includes('Current password is incorrect.'));

    // Valid password change with current_password succeeds.
    const edUpdatedPassword = 'updated-password-2';
    const validChangePw = await mf.dispatchFetch(`${BASE_URL}/account/password`, {
      method: 'POST',
      headers: {
        'Content-Type': 'application/x-www-form-urlencoded',
        Cookie: edLoginCookie,
        Origin: BASE_URL,
      },
      body: new URLSearchParams({
        current_password: edInitialPassword,
        password: edUpdatedPassword,
        confirm_password: edUpdatedPassword,
      }).toString(),
      redirect: 'manual',
    });
    assert.equal(validChangePw.status, 302);
    assert.equal(validChangePw.headers.get('location'), '/dashboard?notice=password_saved');

    // Passkey-first user can now sign in with email+password AND email+passkey.
    const edPwLoginRes = await mf.dispatchFetch(`${BASE_URL}/login`, {
      method: 'POST',
      headers: { 'Content-Type': 'application/x-www-form-urlencoded' },
      body: new URLSearchParams({ email: edEmail, password: edUpdatedPassword }).toString(),
      redirect: 'manual',
    });
    assert.equal(edPwLoginRes.status, 302);
    const edPwSessionCookie = extractCookieHeader(edPwLoginRes);
    assert.ok(edPwSessionCookie.length > 0);
    const edPwDash = await mf.dispatchFetch(`${BASE_URL}/dashboard`, {
      headers: { Cookie: edPwSessionCookie },
    });
    assert.equal(edPwDash.status, 200);
    assert.ok((await edPwDash.text()).includes(edEmail));

    const edPasskeyLogin2Start = await (await postJson('/api/passkey/login/start', { email: edEmail })).json();
    const edPasskeyLogin2Finish = await postJson('/api/passkey/login/finish', {
      challenge_id: edPasskeyLogin2Start.challenge_id,
      credential: buildAssertionResponse(edAuth, edPasskeyLogin2Start.options.challenge, 6),
    });
    assert.equal(edPasskeyLogin2Finish.status, 200);
    assert.equal((await edPasskeyLogin2Finish.json()).email, edEmail);
    console.log('PASS: passkey-first user set/changed password and signed in both ways');

    console.log('\n--- Password-first user adds passkey on dashboard and signs in both ways ---');
    const dualEmail = 'dual-pw-first@example.com';
    const dualPassword = 'pw-first-secret-123';
    const dualRegRes = await mf.dispatchFetch(`${BASE_URL}/register`, {
      method: 'POST',
      headers: { 'Content-Type': 'application/x-www-form-urlencoded' },
      body: new URLSearchParams({ email: dualEmail, password: dualPassword }).toString(),
      redirect: 'manual',
    });
    assert.equal(dualRegRes.status, 302);
    assert.equal(dualRegRes.headers.get('location'), '/login?tab=password&registered=1');

    // Unauthenticated caller must not attach a passkey to an existing password account.
    const unauthAttachPasskey = await postJson('/api/passkey/register/start', {
      email: dualEmail,
      name: 'Attacker Key',
    });
    assert.equal(unauthAttachPasskey.status, 401);

    // Sign in with password first.
    const dualPwLoginRes = await mf.dispatchFetch(`${BASE_URL}/login`, {
      method: 'POST',
      headers: { 'Content-Type': 'application/x-www-form-urlencoded' },
      body: new URLSearchParams({ email: dualEmail, password: dualPassword }).toString(),
      redirect: 'manual',
    });
    assert.equal(dualPwLoginRes.status, 302);
    const dualCookie = extractCookieHeader(dualPwLoginRes);
    assert.ok(dualCookie.length > 0);

    const dualDashHtml = await (await mf.dispatchFetch(`${BASE_URL}/dashboard`, {
      headers: { Cookie: dualCookie },
    })).text();
    assert.ok(dualDashHtml.includes('Password sign-in is enabled.'));
    assert.ok(dualDashHtml.includes('id="change-password-form"'));

    // Add a passkey while logged in.
    const dualAuth = createEs256Authenticator();
    const dualPkStartRes = await postJson(
      '/api/passkey/register/start',
      { email: dualEmail, name: 'Dual Passkey' },
      dualCookie,
    );
    assert.equal(dualPkStartRes.status, 200);
    const dualPkStart = await dualPkStartRes.json();
    const dualPkFinishRes = await postJson(
      '/api/passkey/register/finish',
      {
        challenge_id: dualPkStart.challenge_id,
        credential: buildRegistrationResponse(dualAuth, dualPkStart.options.challenge),
      },
      dualCookie,
    );
    assert.equal(dualPkFinishRes.status, 200);

    const dualList = await (await mf.dispatchFetch(`${BASE_URL}/api/passkeys`, {
      headers: { Cookie: dualCookie },
    })).json();
    assert.equal(dualList.passkeys.length, 1);
    assert.equal(dualList.passkeys[0].name, 'Dual Passkey');

    // Sign out and verify both passkey login and password login work.
    await mf.dispatchFetch(`${BASE_URL}/logout`, {
      headers: { Cookie: dualCookie },
      redirect: 'manual',
    });

    const dualPkLoginStart = await (await postJson('/api/passkey/login/start', { email: dualEmail })).json();
    const dualPkLoginFinish = await postJson('/api/passkey/login/finish', {
      challenge_id: dualPkLoginStart.challenge_id,
      credential: buildAssertionResponse(dualAuth, dualPkLoginStart.options.challenge, 1),
    });
    assert.equal(dualPkLoginFinish.status, 200);
    assert.equal((await dualPkLoginFinish.json()).email, dualEmail);

    const dualPwLogin2Res = await mf.dispatchFetch(`${BASE_URL}/login`, {
      method: 'POST',
      headers: { 'Content-Type': 'application/x-www-form-urlencoded' },
      body: new URLSearchParams({ email: dualEmail, password: dualPassword }).toString(),
      redirect: 'manual',
    });
    assert.equal(dualPwLogin2Res.status, 302);
    assert.ok(extractCookieHeader(dualPwLogin2Res).length > 0);
    console.log('PASS: password-first user added passkey and signed in both ways');

    console.log('\nAll password and WebAuthn passkey tests passed.');
  } catch (err) {
    console.error('Test failed:', err.message);
    console.error(err.stack);
    process.exitCode = 1;
  } finally {
    await mf.dispose();
  }
}

runTests();
