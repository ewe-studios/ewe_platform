//! HTML templates for TenantApp Two using Quiet Precision Paper tokens.
//!
//! Renders the embedded sign-in showcase with three strategy tabs
//! (`Inline Component`, `Hosted Popup`, `Sandboxed Iframe`), the popup
//! `postMessage` completion relay, and the local Admin Panel page.

use crate::config::AppConfig;
use crate::embed::js_string_literal;
use crate::local_authz::AuthorizedMember;

fn escape_html(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    for ch in raw.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            _ => out.push(ch),
        }
    }
    out
}

const SHARED_CSS: &str = r#"
:root {
  --surface-pure: #FFFFFF;
  --canvas-workspace: #F7F8FA;
  --surface-track: #F3F4F6;
  --border-subtle: #ECEEF2;
  --border-control: #E5E7EB;
  --ink-primary: #111827;
  --ink-cta: #0F172A;
  --ink-cta-hover: #1E293B;
  --ink-label: #374151;
  --ink-secondary: #525B6B;
  --accent-teal: #0D9488;
  --accent-teal-hover: #0F766E;
  --badge-bg: #CCFBF1;
  --badge-fg: #0F766E;
  --badge-neutral-bg: #F3F4F6;
  --badge-neutral-fg: #374151;
  --warn-bg: #FEF3C7;
  --warn-fg: #92400E;
  --error-fg: #B91C1C;
  --error-bg: #FEE2E2;
  --font-sans: 'Plus Jakarta Sans', 'Inter', ui-sans-serif, system-ui, -apple-system, BlinkMacSystemFont, 'Segoe UI', sans-serif;
  --font-mono: ui-monospace, SFMono-Regular, Menlo, Monaco, Consolas, monospace;
}
*, *::before, *::after { box-sizing: border-box; }
html, body {
  margin: 0;
  padding: 0;
  background: var(--canvas-workspace);
  color: var(--ink-primary);
  font-family: var(--font-sans);
  font-size: 14px;
  line-height: 1.5;
  -webkit-font-smoothing: antialiased;
}
.topbar {
  height: 60px;
  padding: 0 24px;
  background: var(--surface-pure);
  border-bottom: 1px solid var(--border-subtle);
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 16px;
}
.brand {
  display: inline-flex;
  align-items: center;
  gap: 10px;
  color: var(--ink-primary);
  text-decoration: none;
  font-weight: 700;
  font-size: 15px;
  letter-spacing: -0.02em;
}
.brand-mark {
  width: 28px;
  height: 28px;
  border-radius: 8px;
  background: var(--ink-cta);
  color: var(--surface-pure);
  display: inline-flex;
  align-items: center;
  justify-content: center;
}
.nav { display: inline-flex; align-items: center; gap: 12px; }
.nav a {
  color: var(--ink-secondary);
  text-decoration: none;
  font-weight: 500;
  font-size: 13px;
  padding: 6px 10px;
  border-radius: 6px;
}
.nav a:hover, .nav a[aria-current="page"] {
  background: var(--surface-track);
  color: var(--ink-primary);
}
.shell {
  max-width: 1040px;
  margin: 0 auto;
  padding: 32px 24px 64px;
  display: flex;
  flex-direction: column;
  gap: 20px;
}
.card {
  background: var(--surface-pure);
  border: 1px solid var(--border-subtle);
  border-radius: 12px;
  padding: 24px;
}
.card h1 {
  margin: 0 0 8px;
  font-size: 22px;
  font-weight: 700;
  letter-spacing: -0.025em;
}
.card h2 {
  margin: 0 0 10px;
  font-size: 16px;
  font-weight: 600;
}
.muted { color: var(--ink-secondary); margin: 0 0 16px; }
.tablist {
  display: grid;
  grid-template-columns: repeat(3, 1fr);
  gap: 4px;
  padding: 4px;
  border-radius: 10px;
  background: var(--surface-track);
  margin-bottom: 18px;
}
.tab-btn {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  gap: 7px;
  height: 38px;
  padding: 0 12px;
  border: 1px solid transparent;
  border-radius: 7px;
  background: transparent;
  color: var(--ink-secondary);
  font-family: inherit;
  font-size: 13px;
  font-weight: 500;
  cursor: pointer;
}
.tab-btn[aria-selected="true"] {
  background: var(--surface-pure);
  border-color: var(--border-control);
  color: var(--ink-primary);
  font-weight: 600;
}
.strategy-grid {
  display: grid;
  grid-template-columns: 1.25fr 0.75fr;
  gap: 18px;
}
@media (max-width: 820px) {
  .strategy-grid { grid-template-columns: 1fr; }
  .tablist { grid-template-columns: 1fr; }
}
.panel-box {
  border: 1px solid var(--border-subtle);
  border-radius: 10px;
  padding: 18px;
  background: var(--canvas-workspace);
}
.embed-frame {
  width: 100%;
  min-height: 380px;
  border: 1px solid var(--border-control);
  border-radius: 10px;
  background: var(--surface-pure);
}
.field { display: flex; flex-direction: column; gap: 6px; margin-bottom: 12px; }
.field label { font-size: 13px; font-weight: 500; color: var(--ink-label); }
.input {
  width: 100%;
  height: 38px;
  padding: 0 12px;
  border: 1px solid var(--border-control);
  border-radius: 8px;
  font-size: 13.5px;
  font-family: inherit;
  color: var(--ink-primary);
  background: var(--surface-pure);
}
.btn-row { display: flex; align-items: center; gap: 10px; flex-wrap: wrap; }
.btn-auth {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  height: 40px;
  padding: 0 18px;
  border: none;
  border-radius: 8px;
  background: var(--ink-cta);
  color: var(--surface-pure);
  font-family: inherit;
  font-size: 13.5px;
  font-weight: 500;
  text-decoration: none;
  cursor: pointer;
}
.btn-auth:hover { background: var(--ink-cta-hover); }
.btn-workspace {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  height: 38px;
  padding: 0 16px;
  border: none;
  border-radius: 8px;
  background: var(--accent-teal);
  color: var(--surface-pure);
  font-family: inherit;
  font-size: 13px;
  font-weight: 500;
  text-decoration: none;
  cursor: pointer;
}
.btn-workspace:hover { background: var(--accent-teal-hover); }
.btn-secondary {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  height: 38px;
  padding: 0 14px;
  border: 1px solid var(--border-control);
  border-radius: 8px;
  background: var(--surface-pure);
  color: var(--ink-primary);
  font-family: inherit;
  font-size: 13px;
  font-weight: 500;
  text-decoration: none;
  cursor: pointer;
}
.badge {
  display: inline-flex;
  align-items: center;
  padding: 2px 9px;
  border-radius: 9999px;
  font-size: 12px;
  font-weight: 600;
  background: var(--badge-bg);
  color: var(--badge-fg);
}
.badge.neutral { background: var(--badge-neutral-bg); color: var(--badge-neutral-fg); }
.pill-list { display: flex; flex-wrap: wrap; gap: 6px; }
.meta-grid {
  display: grid;
  grid-template-columns: repeat(auto-fit, minmax(200px, 1fr));
  gap: 12px;
  margin-top: 12px;
}
.meta-item {
  padding: 12px 14px;
  border: 1px solid var(--border-subtle);
  border-radius: 8px;
  background: var(--canvas-workspace);
}
.meta-label { font-size: 11.5px; color: var(--ink-secondary); font-weight: 500; }
.meta-value { font-size: 13px; font-weight: 600; font-family: var(--font-mono); margin-top: 2px; word-break: break-all; }
.table { width: 100%; border-collapse: collapse; font-size: 13px; }
.table th, .table td { text-align: left; padding: 10px 8px; border-bottom: 1px solid var(--border-subtle); vertical-align: top; }
.table th { color: var(--ink-secondary); font-weight: 600; font-size: 12px; }
.form-grid { display: grid; grid-template-columns: repeat(auto-fit, minmax(180px, 1fr)); gap: 10px; margin-bottom: 12px; }
.status { padding: 10px 12px; border-radius: 8px; font-size: 13px; background: var(--badge-bg); color: var(--badge-fg); margin-bottom: 12px; }
.status.warn { background: var(--warn-bg); color: var(--warn-fg); }
.status.error { background: var(--error-bg); color: var(--error-fg); }
.tradeoff-list { margin: 8px 0 0; padding-left: 18px; color: var(--ink-secondary); font-size: 13px; }
.tradeoff-list li { margin-bottom: 6px; }
[hidden] { display: none !important; }
"#;

/// Render the embedded sign-in or authenticated workspace page for TenantApp Two.
#[must_use]
pub fn render_embed_page(
    config: &AppConfig,
    member: Option<&AuthorizedMember>,
    authenticated_identity: Option<(&str, Option<&str>)>,
) -> String {
    let tenant_name = escape_html(&config.tenant_name);
    let tenant_id = escape_html(&config.tenant_id);
    let issuer_url = escape_html(&config.issuer_url);
    let client_id = escape_html(&config.client_id);
    let issuer_origin_js = js_string_literal(&config.issuer_origin());
    let app_origin_js = js_string_literal(&config.app_origin());

    let content = match (member, authenticated_identity) {
        (Some(local), _) => {
            let role_badges = local
                .roles
                .iter()
                .map(|r| format!(r#"<span class="badge">{}</span>"#, escape_html(r)))
                .collect::<Vec<_>>()
                .join(" ");
            let perm_badges = local
                .permissions
                .iter()
                .map(|p| format!(r#"<span class="badge neutral">{}</span>"#, escape_html(p)))
                .collect::<Vec<_>>()
                .join(" ");
            format!(
                r#"<section class="card" id="workspace-card">
  <h1>{tenant_name} Workspace</h1>
  <p class="muted">Authenticated through Auth Core and verified against JWKS. Local access is evaluated exclusively by {tenant_name}.</p>
  <div class="meta-grid">
    <div class="meta-item"><div class="meta-label">Tenant ID</div><div class="meta-value">{tenant_id}</div></div>
    <div class="meta-item"><div class="meta-label">Member</div><div class="meta-value">{}</div></div>
    <div class="meta-item"><div class="meta-label">Subject</div><div class="meta-value">{}</div></div>
  </div>
  <div style="margin-top:16px"><div class="meta-label">Local roles</div><div class="pill-list" style="margin-top:6px">{role_badges}</div></div>
  <div style="margin-top:12px"><div class="meta-label">Local permissions</div><div class="pill-list" style="margin-top:6px">{perm_badges}</div></div>
  <div class="btn-row" style="margin-top:20px">
    <a class="btn-workspace" id="link-open-admin" href="/admin">Open Local Admin Panel</a>
    <a class="btn-secondary" id="link-tenant-data" href="/api/tenant/data">View Workspace JSON</a>
    <form method="post" action="/logout" id="logout-form" style="margin:0"><button type="submit" class="btn-secondary" id="btn-logout">Sign out</button></form>
  </div>
</section>"#,
                escape_html(local.email.as_deref().unwrap_or("unknown")),
                escape_html(&local.subject),
            )
        }
        (None, Some((subject, email))) => format!(
            r#"<section class="card" id="no-local-access-card">
  <h1>Local access required</h1>
  <p class="muted">Auth Core verified your identity, but {tenant_name} has not assigned a local role to this account. Global Auth Core roles never grant local access.</p>
  <div class="meta-grid">
    <div class="meta-item"><div class="meta-label">Subject</div><div class="meta-value">{}</div></div>
    <div class="meta-item"><div class="meta-label">Email</div><div class="meta-value">{}</div></div>
  </div>
  <div class="btn-row" style="margin-top:20px">
    <form method="post" action="/logout" id="logout-form" style="margin:0"><button type="submit" class="btn-secondary" id="btn-logout">Sign out</button></form>
  </div>
</section>"#,
            escape_html(subject),
            escape_html(email.unwrap_or("none")),
        ),
        (None, None) => format!(
            r#"<section class="card" id="embedded-signin-card">
  <h1>{tenant_name} Embedded Sign-In</h1>
  <p class="muted">Compare three embedding strategies backed by Auth Core (<code>{issuer_url}</code>) with JSON Web Key Set (JWKS) verification and isolated local roles for <code>{tenant_id}</code>.</p>

  <div id="embed-status" class="status" role="status" aria-live="polite" hidden></div>

  <div class="tablist" role="tablist" aria-label="Embedding strategies" id="strategy-tablist">
    <button type="button" class="tab-btn" role="tab" id="tab-inline" aria-selected="true" aria-controls="panel-inline" data-strategy="inline">
      <svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><rect x="3" y="4" width="18" height="16" rx="2"/><path d="M7 9h10M7 13h6"/></svg>
      <span>Inline Component</span>
    </button>
    <button type="button" class="tab-btn" role="tab" id="tab-popup" aria-selected="false" aria-controls="panel-popup" data-strategy="popup">
      <svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><rect x="3" y="7" width="13" height="13" rx="2"/><path d="M10 4h10v10M20 4l-9 9"/></svg>
      <span>Hosted Popup</span>
    </button>
    <button type="button" class="tab-btn" role="tab" id="tab-iframe" aria-selected="false" aria-controls="panel-iframe" data-strategy="iframe">
      <svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><rect x="3" y="4" width="18" height="16" rx="2"/><path d="M9 4v16"/></svg>
      <span>Sandboxed Iframe</span>
    </button>
  </div>

  <section id="panel-inline" role="tabpanel" aria-labelledby="tab-inline">
    <div class="strategy-grid">
      <div class="panel-box" id="inline-widget-box">
        <h2>Inline Sign-In Component</h2>
        <p class="muted" id="inline-methods-note">Checking enabled sign-in methods from Auth Core...</p>
        <div class="field">
          <label for="inline-email">Work email</label>
          <input id="inline-email" class="input" type="email" autocomplete="email" placeholder="member@tenant.test">
        </div>
        <div class="field">
          <label for="inline-password">Password</label>
          <input id="inline-password" class="input" type="password" autocomplete="current-password" placeholder="Enter password">
        </div>
        <div class="btn-row">
          <button type="button" class="btn-auth" id="btn-inline-submit">Sign in inline</button>
          <a class="btn-secondary" id="btn-inline-redirect-fallback" href="/login">Use full-page redirect</a>
        </div>
      </div>
      <div class="panel-box" id="inline-tradeoffs">
        <h2>Trade-offs</h2>
        <ul class="tradeoff-list">
          <li>Matches the tenant product layout inside the same document.</li>
          <li>Requires Auth Core CORS allowlist and tenant sign-in-methods API.</li>
          <li>Final session cookies stay set only after server-side JWKS verification at <code>/api/embed/session/verify</code>.</li>
        </ul>
      </div>
    </div>
  </section>

  <section id="panel-popup" role="tabpanel" aria-labelledby="tab-popup" hidden>
    <div class="strategy-grid">
      <div class="panel-box" id="popup-widget-box">
        <h2>Hosted Sign-In Popup</h2>
        <p class="muted">Opens Auth Core in a separate browser window, completes PKCE at <code>/popup-callback</code>, and notifies this tab with a strict origin check.</p>
        <div class="meta-grid" style="margin-bottom:16px">
          <div class="meta-item"><div class="meta-label">Client ID</div><div class="meta-value">{client_id}</div></div>
          <div class="meta-item"><div class="meta-label">Expected message origin</div><div class="meta-value" id="popup-expected-origin"></div></div>
        </div>
        <div class="btn-row">
          <button type="button" class="btn-auth" id="btn-open-popup">Open Sign-In Popup</button>
        </div>
      </div>
      <div class="panel-box" id="popup-tradeoffs">
        <h2>Trade-offs</h2>
        <ul class="tradeoff-list">
          <li>Keeps the password form on the trusted Auth Core origin.</li>
          <li>Avoids third-party cookie partitioning issues inside iframes.</li>
          <li>Browsers may block popups if not triggered by a direct button click.</li>
        </ul>
      </div>
    </div>
  </section>

  <section id="panel-iframe" role="tabpanel" aria-labelledby="tab-iframe" hidden>
    <div class="strategy-grid">
      <div class="panel-box" id="iframe-widget-box">
        <h2>Sandboxed Sign-In Frame</h2>
        <p class="muted">Loads Auth Core inside a sandboxed iframe. Cross-origin framing requires Auth Core to emit <code>Content-Security-Policy: frame-ancestors</code> for this app origin.</p>
        <div class="btn-row" style="margin-bottom:12px">
          <button type="button" class="btn-auth" id="btn-load-iframe">Load Sign-In Frame</button>
        </div>
        <iframe id="signin-iframe" class="embed-frame" sandbox="allow-scripts allow-forms allow-same-origin" referrerpolicy="strict-origin-when-cross-origin" title="Hosted Sign-In Frame" hidden></iframe>
      </div>
      <div class="panel-box" id="iframe-tradeoffs">
        <h2>Trade-offs</h2>
        <ul class="tradeoff-list">
          <li>Keeps the user inside the tenant app page without opening a new window.</li>
          <li>Requires an explicit <code>frame-ancestors</code> allowlist on Auth Core and Web UI.</li>
          <li>Partitioned third-party cookies can restrict persistent SSO sessions.</li>
        </ul>
      </div>
    </div>
  </section>
</section>
<script>
  (function () {{
    'use strict';
    const $ = (id) => document.getElementById(id);
    const ISSUER_ORIGIN = {issuer_origin_js};
    const APP_ORIGIN = {app_origin_js};
    const tabs = Array.from(document.querySelectorAll('#strategy-tablist [role="tab"]'));
    let activeTxState = '';
    $('popup-expected-origin').textContent = APP_ORIGIN;

    function setStatus(message, kind) {{
      const el = $('embed-status');
      el.textContent = message;
      el.className = kind ? ('status ' + kind) : 'status';
      el.hidden = false;
    }}

    function switchTab(strategy) {{
      tabs.forEach((tab) => {{
        const selected = tab.getAttribute('data-strategy') === strategy;
        tab.setAttribute('aria-selected', selected ? 'true' : 'false');
        tab.tabIndex = selected ? 0 : -1;
        const panel = $(tab.getAttribute('aria-controls'));
        if (panel) panel.hidden = !selected;
      }});
    }}

    tabs.forEach((tab, idx) => {{
      tab.addEventListener('click', () => switchTab(tab.getAttribute('data-strategy')));
      tab.addEventListener('keydown', (e) => {{
        if (e.key === 'ArrowRight' || e.key === 'ArrowLeft') {{
          e.preventDefault();
          const next = e.key === 'ArrowRight' ? (idx + 1) % tabs.length : (idx - 1 + tabs.length) % tabs.length;
          tabs[next].focus();
          switchTab(tabs[next].getAttribute('data-strategy'));
        }}
      }});
    }});

    async function loadMethods() {{
      try {{
        const res = await fetch('/api/embed/sign-in-methods', {{ credentials: 'same-origin' }});
        const data = await res.json().catch(() => ({{}}));
        if (res.ok && Array.isArray(data.enabled_methods)) {{
          $('inline-methods-note').textContent = 'Enabled Auth Core methods: ' + data.enabled_methods.join(', ') + '.';
        }} else if (res.ok && Array.isArray(data.methods)) {{
          const names = data.methods.map((m) => (typeof m === 'string' ? m : m.method)).filter(Boolean);
          $('inline-methods-note').textContent = 'Enabled Auth Core methods: ' + names.join(', ') + '.';
        }} else {{
          $('inline-methods-note').textContent = data.message || 'Auth Core sign-in-methods API is pending; use full-page redirect or popup.';
        }}
      }} catch {{
        $('inline-methods-note').textContent = 'Unable to reach Auth Core sign-in-methods endpoint.';
      }}
    }}

    async function mintTx() {{
      const res = await fetch('/api/embed/tx', {{
        method: 'POST',
        credentials: 'same-origin',
        headers: {{ 'Content-Type': 'application/json' }},
        body: JSON.stringify({{ return_to: '/' }}),
      }});
      const data = await res.json().catch(() => ({{}}));
      if (!res.ok) {{
        throw new Error(data.error_description || 'Failed to start OIDC transaction');
      }}
      activeTxState = data.state || '';
      return data;
    }}

    $('btn-inline-submit').addEventListener('click', async () => {{
      try {{
        const tx = await mintTx();
        setStatus('Prepared PKCE transaction. Cross-origin inline credential submission requires Auth Core CORS support; opening redirect fallback is available.', 'warn');
        $('btn-inline-redirect-fallback').setAttribute('href', tx.authorize_url);
      }} catch (err) {{
        setStatus(err.message || 'Inline sign-in setup failed.', 'error');
      }}
    }});

    $('btn-open-popup').addEventListener('click', async () => {{
      try {{
        const tx = await mintTx();
        const popup = window.open(tx.popup_authorize_url, 'tenantapp_two_signin', 'width=480,height=680,popup=yes');
        if (!popup) {{
          setStatus('Popup was blocked by the browser. Allow popups or use the redirect button.', 'warn');
          return;
        }}
        setStatus('Complete sign-in in the hosted popup window.', '');
      }} catch (err) {{
        setStatus(err.message || 'Could not launch hosted popup.', 'error');
      }}
    }});

    $('btn-load-iframe').addEventListener('click', async () => {{
      try {{
        const tx = await mintTx();
        const frame = $('signin-iframe');
        frame.hidden = false;
        frame.src = tx.iframe_authorize_url;
        setStatus('Loaded Auth Core inside the sandboxed frame. Ensure frame-ancestors allows ' + APP_ORIGIN + '.', 'warn');
      }} catch (err) {{
        setStatus(err.message || 'Could not load sandboxed iframe.', 'error');
      }}
    }});

    window.addEventListener('message', (event) => {{
      if (event.origin !== APP_ORIGIN && event.origin !== ISSUER_ORIGIN) {{
        return;
      }}
      const data = event.data || {{}};
      if (data.type !== 'tenantapp:auth-complete') {{
        return;
      }}
      if (activeTxState && data.state && data.state !== activeTxState) {{
        setStatus('Rejected auth completion message due to state mismatch.', 'error');
        return;
      }}
      if (data.status === 'ok') {{
        window.location.assign('/');
      }} else {{
        setStatus(data.error_description || 'Embedded sign-in did not complete.', 'error');
      }}
    }});

    loadMethods();
  }})();
</script>"#
        ),
    };

    format!(
        r#"<!DOCTYPE html>
<html lang="en">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1">
  <title>{tenant_name} — Embedded Sign-In</title>
  <style>{SHARED_CSS}</style>
</head>
<body>
  <header class="topbar" id="app-topbar">
    <a class="brand" href="/" id="brand-link">
      <span class="brand-mark" aria-hidden="true">
        <svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M12 3l7 3v5c0 4.5-3 8.5-7 10-4-1.5-7-5.5-7-10V6l7-3z"/></svg>
      </span>
      <span>{tenant_name}</span>
    </a>
    <nav class="nav" aria-label="Primary navigation">
      <a href="/" aria-current="page" id="nav-home">Workspace</a>
      <a href="/admin" id="nav-admin">Local Admin</a>
    </nav>
  </header>
  <main class="shell" id="main-content">
    {content}
  </main>
</body>
</html>"#
    )
}

/// Render the minimal completion HTML posted by `/popup-callback`.
///
/// Uses an exact JSON-escaped `targetOrigin` matching `config.app_origin()`.
#[must_use]
pub fn render_popup_complete_page(config: &AppConfig, state: &str, ok: bool, error: Option<&str>) -> String {
    let target_origin_js = js_string_literal(&config.app_origin());
    let payload_js = serde_json::json!({
        "type": "tenantapp:auth-complete",
        "status": if ok { "ok" } else { "error" },
        "tenant_id": config.tenant_id,
        "state": state,
        "error_description": error,
    })
    .to_string()
    .replace('<', "\\u003c")
    .replace('>', "\\u003e")
    .replace('&', "\\u0026");

    let heading = if ok {
        "Sign-in complete"
    } else {
        "Sign-in failed"
    };
    let copy = if ok {
        "Returning to your workspace window."
    } else {
        error.unwrap_or("Authentication did not complete.")
    };
    let copy_escaped = escape_html(copy);

    format!(
        r#"<!DOCTYPE html>
<html lang="en">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1">
  <title>{heading}</title>
  <style>{SHARED_CSS}</style>
</head>
<body>
  <main class="shell" id="popup-complete-main">
    <section class="card" id="popup-complete-card">
      <h1>{heading}</h1>
      <p class="muted">{copy_escaped}</p>
    </section>
  </main>
  <script>
    (function () {{
      'use strict';
      const targetOrigin = {target_origin_js};
      const message = {payload_js};
      if (window.opener && typeof window.opener.postMessage === 'function') {{
        window.opener.postMessage(message, targetOrigin);
      }} else if (window.parent && window.parent !== window && typeof window.parent.postMessage === 'function') {{
        window.parent.postMessage(message, targetOrigin);
      }}
      if (message.status === 'ok' && window.opener) {{
        window.close();
      }}
    }})();
  </script>
</body>
</html>"#
    )
}

/// Render the local Admin Panel HTML page for TenantApp Two.
#[must_use]
pub fn render_admin_page(config: &AppConfig) -> String {
    let tenant_name = escape_html(&config.tenant_name);
    let tenant_id = escape_html(&config.tenant_id);
    format!(
        r#"<!DOCTYPE html>
<html lang="en">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1">
  <title>{tenant_name} — Local Admin Panel</title>
  <style>{SHARED_CSS}</style>
</head>
<body>
  <header class="topbar" id="admin-topbar">
    <a class="brand" href="/" id="brand-link">
      <span class="brand-mark" aria-hidden="true">
        <svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M12 3l7 3v5c0 4.5-3 8.5-7 10-4-1.5-7-5.5-7-10V6l7-3z"/></svg>
      </span>
      <span>{tenant_name}</span>
    </a>
    <nav class="nav" aria-label="Primary navigation">
      <a href="/" id="nav-home">Workspace</a>
      <a href="/admin" aria-current="page" id="nav-admin">Local Admin</a>
    </nav>
  </header>
  <main class="shell" id="admin-main">
    <section class="card" id="admin-header">
      <h1>Local Admin Panel</h1>
      <p class="muted">Manage roles, members, and resources owned by {tenant_name} (<code>{tenant_id}</code>). Rules here stay independent of Auth Core global roles.</p>
      <div id="admin-status" class="status" hidden></div>
    </section>

    <section class="card" id="roles-section">
      <h2>Local Roles</h2>
      <form id="form-role" class="form-grid">
        <input class="input" id="role-id" name="id" placeholder="role id (e.g. analyst)" required>
        <input class="input" id="role-name" name="name" placeholder="Role name" required>
        <input class="input" id="role-perms" name="permissions" placeholder="workspace:read,resources:read" required>
        <button type="submit" class="btn-workspace" id="btn-save-role">Save role</button>
      </form>
      <table class="table" id="roles-table"><thead><tr><th>ID</th><th>Name</th><th>Permissions</th></tr></thead><tbody></tbody></table>
    </section>

    <section class="card" id="members-section">
      <h2>Local Members</h2>
      <form id="form-member" class="form-grid">
        <input class="input" id="member-email" name="email" placeholder="member@tenant.test">
        <input class="input" id="member-subject" name="subject" placeholder="subject (optional)">
        <input class="input" id="member-roles" name="roles" placeholder="viewer" required>
        <button type="submit" class="btn-workspace" id="btn-save-member">Save member</button>
      </form>
      <table class="table" id="members-table"><thead><tr><th>ID</th><th>Identity</th><th>Roles</th><th>Status</th></tr></thead><tbody></tbody></table>
    </section>

    <section class="card" id="resources-section">
      <h2>Local Resources</h2>
      <form id="form-resource" class="form-grid">
        <input class="input" id="resource-id" name="id" placeholder="res-budget" required>
        <input class="input" id="resource-name" name="name" placeholder="Resource title" required>
        <input class="input" id="resource-kind" name="kind" placeholder="dashboard" required>
        <input class="input" id="resource-perm" name="required_permission" placeholder="workspace:read" required>
        <button type="submit" class="btn-workspace" id="btn-save-resource">Save resource</button>
      </form>
      <table class="table" id="resources-table"><thead><tr><th>ID</th><th>Name</th><th>Kind</th><th>Permission</th><th>Classification</th></tr></thead><tbody></tbody></table>
    </section>
  </main>
  <script>
    (function () {{
      'use strict';
      const $ = (id) => document.getElementById(id);
      function showStatus(msg, isError) {{
        const el = $('admin-status');
        el.textContent = msg;
        el.className = isError ? 'status error' : 'status';
        el.hidden = false;
      }}
      function clearChildren(node) {{ while (node.firstChild) node.removeChild(node.firstChild); }}
      function cell(text) {{ const td = document.createElement('td'); td.textContent = text; return td; }}
      async function api(method, path, body) {{
        const opts = {{ method, credentials: 'same-origin', headers: {{}} }};
        if (body !== undefined) {{
          opts.headers['Content-Type'] = 'application/json';
          opts.body = JSON.stringify(body);
        }}
        const res = await fetch(path, opts);
        const data = await res.json().catch(() => ({{}}));
        return {{ ok: res.ok, status: res.status, data }};
      }}
      async function refreshAll() {{
        const [r, m, res] = await Promise.all([
          api('GET', '/api/local-admin/roles'),
          api('GET', '/api/local-admin/members'),
          api('GET', '/api/local-admin/resources'),
        ]);
        if (!r.ok) {{
          showStatus(r.data.error_description || ('Access denied (HTTP ' + r.status + ')'), true);
          return;
        }}
        const rt = $('roles-table').querySelector('tbody'); clearChildren(rt);
        (r.data.roles || []).forEach((item) => {{
          const tr = document.createElement('tr');
          tr.appendChild(cell(item.id));
          tr.appendChild(cell(item.name));
          tr.appendChild(cell((item.permissions || []).join(', ')));
          rt.appendChild(tr);
        }});
        const mt = $('members-table').querySelector('tbody'); clearChildren(mt);
        (m.data.members || []).forEach((item) => {{
          const tr = document.createElement('tr');
          tr.appendChild(cell(item.id));
          tr.appendChild(cell(item.email || item.subject || ''));
          tr.appendChild(cell((item.roles || []).join(', ')));
          tr.appendChild(cell(item.status || 'active'));
          mt.appendChild(tr);
        }});
        const rest = $('resources-table').querySelector('tbody'); clearChildren(rest);
        (res.data.resources || []).forEach((item) => {{
          const tr = document.createElement('tr');
          tr.appendChild(cell(item.id));
          tr.appendChild(cell(item.name));
          tr.appendChild(cell(item.kind));
          tr.appendChild(cell(item.required_permission));
          tr.appendChild(cell(item.classification));
          rest.appendChild(tr);
        }});
      }}
      $('form-role').addEventListener('submit', async (e) => {{
        e.preventDefault();
        const r = await api('POST', '/api/local-admin/roles', {{
          id: $('role-id').value.trim(),
          name: $('role-name').value.trim(),
          permissions: $('role-perms').value.split(',').map((s) => s.trim()).filter(Boolean),
        }});
        showStatus(r.ok ? 'Saved local role.' : (r.data.error_description || 'Role update failed.'), !r.ok);
        if (r.ok) refreshAll();
      }});
      $('form-member').addEventListener('submit', async (e) => {{
        e.preventDefault();
        const r = await api('POST', '/api/local-admin/members', {{
          email: $('member-email').value.trim() || null,
          subject: $('member-subject').value.trim() || null,
          roles: $('member-roles').value.split(',').map((s) => s.trim()).filter(Boolean),
        }});
        showStatus(r.ok ? 'Saved local member.' : (r.data.error_description || 'Member update failed.'), !r.ok);
        if (r.ok) refreshAll();
      }});
      $('form-resource').addEventListener('submit', async (e) => {{
        e.preventDefault();
        const r = await api('POST', '/api/local-admin/resources', {{
          id: $('resource-id').value.trim(),
          name: $('resource-name').value.trim(),
          kind: $('resource-kind').value.trim(),
          required_permission: $('resource-perm').value.trim(),
        }});
        showStatus(r.ok ? 'Saved local resource.' : (r.data.error_description || 'Resource update failed.'), !r.ok);
        if (r.ok) refreshAll();
      }});
      refreshAll();
    }})();
  </script>
</body>
</html>"#
    )
}
