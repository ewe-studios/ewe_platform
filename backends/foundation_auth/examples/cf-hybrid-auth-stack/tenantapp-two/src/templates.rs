//! HTML templates for TenantApp Two using the Versa Obsidian design system.
//!
//! Unauthenticated `/` and `/login` render the Versa Obsidian split showcase
//! with working `Inline Component`, `Hosted Popup`, and `Sandboxed Iframe`
//! strategy tabs wired to `/api/embed/*`. Authenticated `/` and `/admin`
//! render the Versa workspace and Local Admin Panel with the isolated App Vault.

use crate::config::AppConfig;
use crate::embed::js_string_literal;
use crate::local_authz::AuthorizedMember;
use crate::local_vault::APP_VAULT_DISPLAY_NAME;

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

const VERSA_CSS: &str = r##"
:root {
  --font-sans: "Plus Jakarta Sans", "Inter", system-ui, -apple-system, BlinkMacSystemFont, "Segoe UI", sans-serif;
  --font-serif: "Iowan Old Style", "Palatino Linotype", Georgia, Cambria, serif;
  --font-mono: ui-monospace, SFMono-Regular, Menlo, Monaco, Consolas, monospace;
  --radius-pill: 9999px;
  --obsidian: #0B0F14;
  --emerald: #10B981;
  --emerald-soft: #6EE7B7;
  --gold-accent: #E9D28A;
}
*, *::before, *::after { box-sizing: border-box; }
html, body {
  margin: 0;
  padding: 0;
  min-height: 100%;
  font-family: var(--font-sans);
  font-size: 14px;
  line-height: 1.5;
  color: #111827;
  background: #F1F3F5;
  -webkit-font-smoothing: antialiased;
}
button, input, select, a { font-family: inherit; }
:focus-visible { outline: 2px solid #0F172A; outline-offset: 2px; }
.tabular { font-variant-numeric: tabular-nums; }
.mono { font-family: var(--font-mono); font-size: 12px; }
[hidden], .hidden { display: none !important; }
.stage-wrap {
  min-height: 100vh;
  display: flex;
  align-items: center;
  justify-content: center;
  padding: 28px 20px;
  background: #F1F3F5;
}
.split-frame {
  width: min(1040px, 100%);
  min-height: 610px;
  border-radius: 24px;
  overflow: hidden;
  display: grid;
  grid-template-columns: 1.05fr 0.95fr;
  box-shadow: 0 24px 60px rgba(15, 23, 42, 0.12);
  background: #FFFFFF;
}
.versa-left {
  position: relative;
  background:
    radial-gradient(circle at 82% 16%, rgba(16, 185, 129, 0.24), transparent 44%),
    radial-gradient(circle at 14% 88%, rgba(16, 185, 129, 0.1), transparent 42%),
    var(--obsidian);
  color: #F9FAFB;
  padding: 36px 38px;
  display: flex;
  flex-direction: column;
  justify-content: space-between;
  gap: 28px;
}
.versa-brand-row { display: flex; align-items: center; justify-content: space-between; gap: 12px; }
.versa-brand {
  display: inline-flex;
  align-items: center;
  gap: 10px;
  font-family: var(--font-serif);
  font-size: 20px;
  font-weight: 700;
  color: #FFFFFF;
  text-decoration: none;
}
.versa-sq {
  width: 34px;
  height: 34px;
  border-radius: 10px;
  background: var(--emerald);
  color: #052E22;
  display: inline-flex;
  align-items: center;
  justify-content: center;
}
.versa-live-pill {
  padding: 4px 10px;
  border-radius: var(--radius-pill);
  background: rgba(16, 185, 129, 0.14);
  border: 1px solid rgba(16, 185, 129, 0.35);
  color: var(--emerald-soft);
  font-size: 11px;
  font-weight: 600;
  display: inline-flex;
  align-items: center;
  gap: 6px;
}
.versa-live-dot { width: 6px; height: 6px; border-radius: 50%; background: var(--emerald); }
.versa-h1 {
  margin: 0 0 12px;
  font-family: var(--font-serif);
  font-size: 46px;
  line-height: 1.04;
  letter-spacing: -0.02em;
  font-weight: 700;
  color: #FFFFFF;
}
.versa-h1 em { font-style: italic; color: var(--gold-accent); font-weight: 600; }
.versa-copy { margin: 0; max-width: 38ch; font-size: 14px; color: #CBD5E1; line-height: 1.55; }
.versa-kpis {
  display: grid;
  grid-template-columns: repeat(3, 1fr);
  border-radius: 14px;
  background: rgba(255, 255, 255, 0.04);
  border: 1px solid rgba(255, 255, 255, 0.08);
  overflow: hidden;
}
.versa-kpi { padding: 14px 16px; border-right: 1px solid rgba(255, 255, 255, 0.08); }
.versa-kpi:last-child { border-right: 0; }
.versa-kpi-num {
  font-family: var(--font-serif);
  font-size: 22px;
  font-weight: 700;
  color: #FFFFFF;
  font-variant-numeric: tabular-nums;
  display: flex;
  align-items: center;
  gap: 4px;
}
.versa-kpi-lbl { font-size: 11.5px; color: #94A3B8; margin-top: 2px; }
.versa-chart-lbl { display: flex; justify-content: space-between; font-size: 11px; color: #94A3B8; margin-bottom: 8px; }
.versa-bars { display: grid; grid-template-columns: repeat(12, 1fr); gap: 6px; align-items: end; height: 58px; }
.v-bar { border-radius: 4px 4px 2px 2px; }
.versa-months { display: flex; justify-content: space-between; font-size: 11px; color: #94A3B8; margin-top: 6px; }
.right-pane {
  background: #FFFFFF;
  padding: 36px 40px;
  display: flex;
  flex-direction: column;
  justify-content: center;
  gap: 16px;
  position: relative;
}
.embed-strategy-bar {
  display: inline-flex;
  padding: 3px;
  border-radius: var(--radius-pill);
  background: #F3F4F6;
  gap: 2px;
  width: fit-content;
  flex-wrap: wrap;
}
.es-btn {
  height: 28px;
  padding: 0 11px;
  border: 0;
  border-radius: var(--radius-pill);
  background: transparent;
  color: #4B5563;
  font-size: 11.5px;
  font-weight: 600;
  cursor: pointer;
}
.es-btn[aria-selected="true"] {
  background: #FFFFFF;
  color: #111827;
  box-shadow: 0 1px 2px rgba(15, 23, 42, 0.08);
}
.auth-h2 { margin: 0; font-family: var(--font-serif); font-size: 27px; font-weight: 700; line-height: 1.2; letter-spacing: -0.02em; color: #111827; }
.auth-sub { margin: 0; font-size: 13.5px; color: #4B5563; }
.status-box {
  padding: 10px 12px;
  border-radius: 10px;
  font-size: 12.5px;
  background: #ECFDF5;
  color: #065F46;
  border: 1px solid #A7F3D0;
}
.status-box.warn { background: #FFFBEB; color: #92400E; border-color: #FDE68A; }
.status-box.error { background: #FEF2F2; color: #B91C1C; border-color: #FECACA; }
.f-label { display: block; font-size: 12px; font-weight: 600; color: #374151; margin-bottom: 5px; }
.f-input-wrap { position: relative; display: flex; align-items: center; }
.f-icon { position: absolute; left: 12px; color: #525B6B; pointer-events: none; display: inline-flex; }
.f-input {
  width: 100%;
  height: 42px;
  padding: 0 12px 0 38px;
  border: 1px solid #E2E8F0;
  border-radius: 10px;
  background: #F9FAFB;
  color: #111827;
  font-size: 13.5px;
}
.plain-input {
  width: 100%;
  height: 38px;
  padding: 0 12px;
  border: 1px solid #E2E8F0;
  border-radius: 9px;
  background: #F9FAFB;
  color: #111827;
  font-size: 13px;
}
.cta-btn {
  width: 100%;
  height: 44px;
  border: 0;
  border-radius: 10px;
  background: #0F1117;
  color: #FFFFFF;
  font-size: 14px;
  font-weight: 600;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  gap: 8px;
  cursor: pointer;
  text-decoration: none;
}
.cta-btn:hover { background: #1E293B; }
.social-btn {
  width: 100%;
  height: 40px;
  padding: 0 14px;
  border: 1px solid #E2E8F0;
  border-radius: 10px;
  background: #FFFFFF;
  color: #111827;
  font-size: 13.5px;
  font-weight: 500;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  gap: 9px;
  cursor: pointer;
}
.or-div { display: flex; align-items: center; gap: 10px; font-size: 12px; color: #525B6B; }
.or-div::before, .or-div::after { content: ""; flex: 1; height: 1px; background: #E5E7EB; }
.invite-note { font-size: 12.5px; color: #4B5563; text-align: center; margin: 2px 0 0; }
.alt-link { font-size: 12px; color: #0F766E; text-align: center; text-decoration: none; font-weight: 500; }
.alt-link:hover { text-decoration: underline; }
.trust-strip {
  display: flex;
  align-items: center;
  justify-content: center;
  gap: 14px;
  flex-wrap: wrap;
  padding-top: 12px;
  border-top: 1px solid #EEF0F3;
  font-size: 11.5px;
  color: #525B6B;
}
.trust-item { display: inline-flex; align-items: center; gap: 5px; }
.popup-shell {
  border: 1px solid #CBD5E1;
  border-radius: 14px;
  overflow: hidden;
  background: #FFFFFF;
  box-shadow: 0 14px 32px rgba(15, 23, 42, 0.14);
}
.iframe-shell {
  border: 1.5px dashed #94A3B8;
  border-radius: 14px;
  overflow: hidden;
  background: #FFFFFF;
}
.chrome-strip {
  padding: 7px 12px;
  background: #F1F5F9;
  border-bottom: 1px solid #E2E8F0;
  font-family: var(--font-mono);
  font-size: 10.5px;
  color: #475569;
  display: flex;
  justify-content: space-between;
  gap: 8px;
}
.embed-inner-pad { padding: 16px; display: flex; flex-direction: column; gap: 12px; }
.embed-frame { width: 100%; min-height: 260px; border: 0; background: #FFFFFF; display: block; }
/* Authenticated Versa Workspace & Admin Shell */
.versa-shell-header {
  background:
    radial-gradient(circle at 92% 0%, rgba(16, 185, 129, 0.2), transparent 36%),
    var(--obsidian);
  color: #FFFFFF;
  padding: 0 28px;
  height: 64px;
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 16px;
}
.v-nav { display: inline-flex; align-items: center; gap: 8px; flex-wrap: wrap; }
.v-nav a, .v-nav button {
  height: 32px;
  padding: 0 12px;
  border-radius: var(--radius-pill);
  border: 1px solid rgba(255, 255, 255, 0.16);
  background: rgba(255, 255, 255, 0.06);
  color: #E2E8F0;
  font-size: 12.5px;
  font-weight: 500;
  text-decoration: none;
  display: inline-flex;
  align-items: center;
  cursor: pointer;
}
.v-nav a[aria-current="page"] { background: var(--emerald); border-color: var(--emerald); color: #052E22; font-weight: 700; }
.ws-main {
  max-width: 1080px;
  margin: 0 auto;
  padding: 28px 20px 60px;
  display: flex;
  flex-direction: column;
  gap: 20px;
}
.app-sheet {
  width: 100%;
  background: #FFFFFF;
  border: 1px solid #E5E7EB;
  border-radius: 20px;
  overflow: hidden;
  box-shadow: 0 16px 40px rgba(15, 23, 42, 0.06);
}
.app-sheet-bar {
  padding: 18px 24px;
  border-bottom: 1px solid #EEF0F3;
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
  flex-wrap: wrap;
}
.app-sheet-body { padding: 20px 24px; display: flex; flex-direction: column; gap: 16px; }
.pb-group { display: flex; align-items: center; gap: 6px; flex-wrap: wrap; }
.pb-pill {
  height: 31px;
  padding: 0 12px;
  border: 1px solid #E5E7EB;
  border-radius: var(--radius-pill);
  background: #F3F4F6;
  color: #374151;
  font-size: 12px;
  font-weight: 600;
  text-decoration: none;
  display: inline-flex;
  align-items: center;
  cursor: pointer;
  white-space: nowrap;
}
.pb-pill[aria-selected="true"], .pb-pill[aria-pressed="true"] { background: #0F172A; border-color: #0F172A; color: #FFFFFF; }
.pb-pill.danger { color: #B91C1C; border-color: #FECACA; background: #FEF2F2; }
.pb-pill.primary { background: #0F1117; border-color: #0F1117; color: #FFFFFF; }
.ws-kpi-grid { display: grid; grid-template-columns: repeat(auto-fit, minmax(180px, 1fr)); gap: 12px; }
.ws-kpi-card { padding: 14px 16px; border: 1px solid #E5E7EB; border-radius: 14px; background: #F9FAFB; }
.ws-kpi-lbl { font-size: 11.5px; color: #525B6B; font-weight: 600; }
.ws-kpi-val { font-family: var(--font-serif); font-size: 20px; font-weight: 700; color: #111827; margin-top: 2px; }
.ws-table-wrap { width: 100%; overflow-x: auto; }
.ws-table { width: 100%; border-collapse: collapse; min-width: 640px; }
.ws-table th { text-align: left; font-size: 12px; font-weight: 600; color: #4B5563; padding: 10px 14px; border-bottom: 1px solid #E5E7EB; background: #F9FAFB; }
.ws-table td { padding: 12px 14px; border-bottom: 1px solid #F3F4F6; font-size: 13.5px; vertical-align: middle; }
.ws-table tr:last-child td { border-bottom: 0; }
.status-pill { display: inline-flex; padding: 2px 9px; border-radius: var(--radius-pill); font-size: 11.5px; font-weight: 600; background: #DCFCE7; color: #166534; }
.status-pill.warn { background: #FEF3C7; color: #92400E; }
.status-pill.neutral { background: #F3F4F6; color: #374151; }
.pill-list { display: inline-flex; gap: 6px; flex-wrap: wrap; }
.form-grid {
  padding: 14px 24px;
  display: grid;
  grid-template-columns: repeat(auto-fit, minmax(170px, 1fr));
  gap: 10px;
  border-bottom: 1px solid #EEF0F3;
}
.modal-backdrop {
  position: fixed;
  inset: 0;
  z-index: 60;
  background: rgba(11, 15, 20, 0.48);
  display: flex;
  align-items: center;
  justify-content: center;
  padding: 16px;
}
.modal-dialog {
  width: min(460px, 100%);
  background: #FFFFFF;
  border: 1px solid #E5E7EB;
  border-radius: 18px;
  overflow: hidden;
  box-shadow: 0 20px 44px rgba(15, 23, 42, 0.22);
}
.modal-head { padding: 16px 20px; border-bottom: 1px solid #EEF0F3; display: flex; justify-content: space-between; align-items: center; }
.modal-body { padding: 18px 20px; display: flex; flex-direction: column; gap: 14px; }
.modal-foot { padding: 12px 20px; border-top: 1px solid #EEF0F3; display: flex; justify-content: flex-end; gap: 8px; }
.toast {
  position: fixed;
  right: 22px;
  bottom: 22px;
  background: #0F172A;
  color: #FFFFFF;
  padding: 10px 15px;
  border-radius: 10px;
  font-size: 13px;
  z-index: 80;
}
@media (max-width: 900px) {
  .split-frame { grid-template-columns: 1fr; }
  .right-pane { padding: 26px 22px; }
  .versa-h1 { font-size: 34px; }
}
"##;

fn versa_logo_svg() -> &'static str {
    r##"<svg width="17" height="17" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" aria-hidden="true"><rect x="4" y="4" width="6" height="6" rx="1"/><rect x="14" y="4" width="6" height="6" rx="1"/><rect x="4" y="14" width="6" height="6" rx="1"/><rect x="14" y="14" width="6" height="6" rx="1"/></svg>"##
}

fn passkey_svg() -> &'static str {
    r##"<svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M12 10a2 2 0 00-2 2c0 1.02-.1 2.51-.26 4"/><path d="M14 13.12c0 2.38 0 6.38-1 8.88"/><path d="M5 19.5C5.5 18 6 15 6 12a6 6 0 01.34-2"/><path d="M9 6.8a6 6 0 019 5.2v2"/></svg>"##
}

fn versa_left_panel(tenant_name: &str) -> String {
    let heights = [16, 22, 30, 26, 34, 24, 42, 30, 26, 38, 32, 54];
    let bars = heights
        .iter()
        .enumerate()
        .map(|(i, h)| {
            let color = if i == 2 || i == 6 || i == 11 {
                "#10B981"
            } else if i % 3 == 0 {
                "#1D4A42"
            } else {
                "#1F2933"
            };
            format!(r#"<div class="v-bar" style="height:{h}px;background:{color}"></div>"#)
        })
        .collect::<Vec<_>>()
        .join("");
    let logo = versa_logo_svg();
    format!(
        r##"<section class="versa-left">
  <div class="versa-brand-row">
    <span class="versa-brand"><span class="versa-sq">{logo}</span><span>Versa</span></span>
    <span class="versa-live-pill"><span class="versa-live-dot"></span><span>{tenant_name}</span></span>
  </div>
  <div>
    <h1 class="versa-h1">Your money,<br><em>fully</em><br>in view.</h1>
    <p class="versa-copy">Real-time analytics, smart alerts, and portfolio tracking built for modern company teams.</p>
  </div>
  <div style="display:flex;flex-direction:column;gap:18px">
    <div class="versa-kpis">
      <div class="versa-kpi"><div class="versa-kpi-num">$2.4B</div><div class="versa-kpi-lbl">Tracked</div></div>
      <div class="versa-kpi"><div class="versa-kpi-num">98k</div><div class="versa-kpi-lbl">Users</div></div>
      <div class="versa-kpi"><div class="versa-kpi-num">4.9<svg width="14" height="14" viewBox="0 0 24 24" fill="#E9D28A" aria-hidden="true"><path d="M12 2l3.1 6.3 6.9 1-5 4.9 1.2 6.8L12 17.8 5.8 21l1.2-6.8-5-4.9 6.9-1z"/></svg></div><div class="versa-kpi-lbl">Rating</div></div>
    </div>
    <div>
      <div class="versa-chart-lbl"><span>Portfolio performance · 12 months</span><span style="color:#6EE7B7;font-weight:600">+34.2%</span></div>
      <div class="versa-bars" role="img" aria-label="12 month portfolio performance bars">{bars}</div>
      <div class="versa-months"><span>Jan</span><span>Apr</span><span>Jul</span><span>Dec</span></div>
    </div>
  </div>
</section>"##
    )
}

fn versa_shell_header(tenant_name: &str, active: &str) -> String {
    let logo = versa_logo_svg();
    let ws_cur = if active == "workspace" { "page" } else { "false" };
    let adm_cur = if active == "admin" { "page" } else { "false" };
    format!(
        r##"<header class="versa-shell-header">
  <a class="versa-brand" href="/" id="brand-link">
    <span class="versa-sq">{logo}</span>
    <span>Versa</span>
    <span style="font-family:var(--font-sans);font-size:12px;font-weight:500;color:#94A3B8;margin-left:4px">{tenant_name}</span>
  </a>
  <nav class="v-nav" aria-label="Primary navigation">
    <a href="/" id="nav-home" aria-current="{ws_cur}">Workspace</a>
    <a href="/admin" id="nav-admin" aria-current="{adm_cur}">Local Admin &amp; Vault</a>
    <form method="post" action="/logout" style="margin:0"><button type="submit">Sign out</button></form>
  </nav>
</header>"##
    )
}

const EMBED_JS_TEMPLATE: &str = r##"
(function () {
  'use strict';
  const $ = (id) => document.getElementById(id);
  const ISSUER_ORIGIN = __ISSUER_ORIGIN__;
  const APP_ORIGIN = __APP_ORIGIN__;
  const tabs = Array.from(document.querySelectorAll('#strategy-tablist [role="tab"]'));
  let activeTxState = '';

  function setStatus(message, kind) {
    const el = $('embed-status');
    el.textContent = message;
    el.className = kind ? ('status-box ' + kind) : 'status-box';
    el.hidden = false;
  }

  function switchTab(strategy) {
    tabs.forEach((tab) => {
      const selected = tab.getAttribute('data-strategy') === strategy;
      tab.setAttribute('aria-selected', selected ? 'true' : 'false');
      tab.tabIndex = selected ? 0 : -1;
      const panel = $(tab.getAttribute('aria-controls'));
      if (panel) panel.hidden = !selected;
    });
  }

  tabs.forEach((tab, idx) => {
    tab.addEventListener('click', () => switchTab(tab.getAttribute('data-strategy')));
    tab.addEventListener('keydown', (e) => {
      if (e.key === 'ArrowRight' || e.key === 'ArrowLeft') {
        e.preventDefault();
        const next = e.key === 'ArrowRight' ? (idx + 1) % tabs.length : (idx - 1 + tabs.length) % tabs.length;
        tabs[next].focus();
        switchTab(tabs[next].getAttribute('data-strategy'));
      }
    });
  });

  async function loadMethods() {
    try {
      const res = await fetch('/api/embed/sign-in-methods', { credentials: 'same-origin' });
      const data = await res.json().catch(() => ({}));
      let names = [];
      if (res.ok && Array.isArray(data.enabled_methods)) {
        names = data.enabled_methods;
      } else if (res.ok && Array.isArray(data.methods)) {
        names = data.methods.map((m) => (typeof m === 'string' ? m : m.method)).filter(Boolean);
      }
      if (names.length) {
        $('inline-methods-note').textContent = 'Enabled methods: ' + names.join(', ') + '. Passkeys are default.';
        if (names.includes('password')) $('optional-pw-wrap').hidden = false;
        if (names.includes('google')) $('optional-google-wrap').hidden = false;
      } else {
        $('inline-methods-note').textContent = 'Passkeys are default for this workspace. Optional methods stay hidden until enabled.';
      }
    } catch {
      $('inline-methods-note').textContent = 'Passkeys are default for this workspace.';
    }
  }

  async function mintTx() {
    const res = await fetch('/api/embed/tx', {
      method: 'POST',
      credentials: 'same-origin',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ return_to: '/' })
    });
    const data = await res.json().catch(() => ({}));
    if (!res.ok) {
      throw new Error(data.error_description || 'Failed to start OIDC transaction');
    }
    activeTxState = data.state || '';
    return data;
  }

  $('btn-inline-submit').addEventListener('click', async () => {
    try {
      const tx = await mintTx();
      $('btn-inline-redirect-fallback').setAttribute('href', tx.authorize_url);
      setStatus('Prepared PKCE transaction. Continue in the hosted passkey flow to complete session verification.', 'warn');
    } catch (err) {
      setStatus(err.message || 'Inline sign-in setup failed.', 'error');
    }
  });

  $('btn-open-popup').addEventListener('click', async () => {
    try {
      const tx = await mintTx();
      const popup = window.open(tx.popup_authorize_url, 'tenantapp_two_signin', 'width=480,height=680,popup=yes');
      if (!popup) {
        setStatus('Popup was blocked by the browser. Allow popups or use the redirect fallback link.', 'warn');
        return;
      }
      setStatus('Complete sign-in in the hosted popup window.', '');
    } catch (err) {
      setStatus(err.message || 'Could not launch hosted popup.', 'error');
    }
  });

  $('btn-load-iframe').addEventListener('click', async () => {
    try {
      const tx = await mintTx();
      const frame = $('signin-iframe');
      frame.hidden = false;
      frame.src = tx.iframe_authorize_url;
      setStatus('Loaded Auth Core inside the sandboxed frame. Ensure frame-ancestors allows ' + APP_ORIGIN + '.', 'warn');
    } catch (err) {
      setStatus(err.message || 'Could not load sandboxed iframe.', 'error');
    }
  });

  window.addEventListener('message', (event) => {
    if (event.origin !== APP_ORIGIN && event.origin !== ISSUER_ORIGIN) return;
    const data = event.data || {};
    if (data.type !== 'tenantapp:auth-complete') return;
    if (activeTxState && data.state && data.state !== activeTxState) {
      setStatus('Rejected auth completion message due to state mismatch.', 'error');
      return;
    }
    if (data.status === 'ok') {
      window.location.assign('/');
    } else {
      setStatus(data.error_description || 'Embedded sign-in did not complete.', 'error');
    }
  });

  const expectedOriginEl = $('popup-expected-origin');
  if (expectedOriginEl) expectedOriginEl.textContent = APP_ORIGIN;
  loadMethods();
})();
"##;

const ADMIN_JS: &str = r##"
(function () {
  'use strict';
  const $ = (id) => document.getElementById(id);
  const toastEl = $('toast');
  let toastTimer = null;

  function showToast(msg) {
    if (!toastEl) return;
    toastEl.textContent = msg;
    toastEl.hidden = false;
    if (toastTimer) clearTimeout(toastTimer);
    toastTimer = setTimeout(() => { toastEl.hidden = true; }, 2600);
  }

  function showStatus(msg, isError) {
    const el = $('admin-status');
    el.textContent = msg;
    el.className = isError ? 'status-box error' : 'status-box';
    el.hidden = false;
  }

  function clearChildren(node) { while (node.firstChild) node.removeChild(node.firstChild); }
  function cell(text, cls) {
    const td = document.createElement('td');
    if (cls) td.className = cls;
    td.textContent = text;
    return td;
  }

  async function api(method, path, body) {
    const opts = { method, credentials: 'same-origin', headers: {} };
    if (body !== undefined) {
      opts.headers['Content-Type'] = 'application/json';
      opts.body = JSON.stringify(body);
    }
    const res = await fetch(path, opts);
    const data = await res.json().catch(() => ({}));
    return { ok: res.ok, status: res.status, data };
  }

  function switchTab(tabName) {
    const target = ['rbac', 'resources', 'vault'].includes(tabName) ? tabName : 'rbac';
    document.querySelectorAll('[data-admin-tab]').forEach((btn) => {
      const active = btn.getAttribute('data-admin-tab') === target;
      btn.setAttribute('aria-selected', String(active));
      btn.setAttribute('aria-pressed', String(active));
    });
    $('panel-rbac').hidden = target !== 'rbac';
    $('panel-resources').hidden = target !== 'resources';
    $('panel-vault').hidden = target !== 'vault';
  }

  document.querySelectorAll('[data-admin-tab]').forEach((btn) => {
    btn.addEventListener('click', () => {
      const tab = btn.getAttribute('data-admin-tab') || 'rbac';
      if (window.location.hash !== '#' + tab) window.history.replaceState(null, '', '#' + tab);
      switchTab(tab);
    });
  });

  function openVaultModal(presetKey, presetCategory) {
    $('modalMount').hidden = false;
    $('vault-key').value = presetKey || '';
    $('vault-key').readOnly = Boolean(presetKey);
    $('vault-category').value = presetCategory || 'API Key';
    $('vault-value').value = '';
    $('modal-title').textContent = presetKey ? ('Rotate ' + presetKey) : 'Add app vault secret';
    (presetKey ? $('vault-value') : $('vault-key')).focus();
  }

  function closeVaultModal() {
    $('vault-value').value = '';
    $('vault-key').readOnly = false;
    $('modalMount').hidden = true;
  }

  $('addVaultBtn').addEventListener('click', () => openVaultModal('', 'API Key'));
  $('addVaultInlineBtn').addEventListener('click', () => openVaultModal('', 'API Key'));
  $('closeMBtn').addEventListener('click', closeVaultModal);
  $('cancelMBtn').addEventListener('click', closeVaultModal);
  $('modalMount').addEventListener('click', (e) => { if (e.target.id === 'modalMount') closeVaultModal(); });

  $('vault-form').addEventListener('submit', async (e) => {
    e.preventDefault();
    const key = $('vault-key').value.trim();
    const category = $('vault-category').value.trim();
    const value = $('vault-value').value;
    $('vault-value').value = '';
    const r = await api('POST', '/api/local-admin/vault', { key, category, value });
    closeVaultModal();
    if (r.ok) {
      showStatus((r.data.secret && r.data.secret.key ? r.data.secret.key : key) + ' saved write-only.', false);
      showToast('Secret sealed in isolated app vault.');
      refreshVault();
    } else {
      showStatus(r.data.error_description || ('Vault update failed (HTTP ' + r.status + ')'), true);
    }
  });

  async function refreshVault() {
    const v = await api('GET', '/api/local-admin/vault');
    const vt = $('vault-table').querySelector('tbody');
    clearChildren(vt);
    if (!v.ok) {
      const tr = document.createElement('tr');
      const td = cell(v.data.error_description || ('Access denied (HTTP ' + v.status + ')'));
      td.colSpan = 7;
      tr.appendChild(td);
      vt.appendChild(tr);
      return;
    }
    const items = v.data.secrets || [];
    if (!items.length) {
      const tr = document.createElement('tr');
      const td = cell('No secrets stored yet. Add a write-only secret to seal it in this app vault.');
      td.colSpan = 7;
      td.style.color = '#525B6B';
      tr.appendChild(td);
      vt.appendChild(tr);
      return;
    }
    items.forEach((item) => {
      const tr = document.createElement('tr');
      const tdKey = cell(item.key, 'mono');
      tdKey.style.fontWeight = '600';
      tr.appendChild(tdKey);
      tr.appendChild(cell(item.category || 'API Key'));
      tr.appendChild(cell(item.masked_value || '••••••••', 'mono'));
      tr.appendChild(cell(item.updated_at || '', 'tabular'));
      const tdStatus = document.createElement('td');
      const pill = document.createElement('span');
      pill.className = 'status-pill';
      pill.textContent = item.status === 'rotated' ? 'Rotated' : 'Active';
      tdStatus.appendChild(pill);
      tr.appendChild(tdStatus);
      tr.appendChild(cell('v' + (item.version || 1), 'tabular mono'));
      const tdAct = document.createElement('td');
      const grp = document.createElement('div');
      grp.className = 'pb-group';
      const rotBtn = document.createElement('button');
      rotBtn.type = 'button';
      rotBtn.className = 'pb-pill';
      rotBtn.textContent = 'Rotate';
      rotBtn.addEventListener('click', () => openVaultModal(item.key, item.category));
      const delBtn = document.createElement('button');
      delBtn.type = 'button';
      delBtn.className = 'pb-pill danger';
      delBtn.textContent = 'Delete';
      delBtn.addEventListener('click', async () => {
        const dr = await api('DELETE', '/api/local-admin/vault/' + encodeURIComponent(item.key));
        if (dr.ok) {
          showStatus('Deleted secret ' + item.key + '.', false);
          refreshVault();
        } else {
          showStatus(dr.data.error_description || ('Delete failed (HTTP ' + dr.status + ')'), true);
        }
      });
      grp.appendChild(rotBtn);
      grp.appendChild(delBtn);
      tdAct.appendChild(grp);
      tr.appendChild(tdAct);
      vt.appendChild(tr);
    });
  }

  async function refreshAll() {
    const [r, m, res] = await Promise.all([
      api('GET', '/api/local-admin/roles'),
      api('GET', '/api/local-admin/members'),
      api('GET', '/api/local-admin/resources')
    ]);
    if (!r.ok) {
      showStatus(r.data.error_description || ('Access denied (HTTP ' + r.status + ')'), true);
      await refreshVault();
      return;
    }
    const rt = $('roles-table').querySelector('tbody');
    clearChildren(rt);
    (r.data.roles || []).forEach((item) => {
      const tr = document.createElement('tr');
      const tdId = cell(item.id, 'mono');
      tdId.style.fontWeight = '600';
      tr.appendChild(tdId);
      tr.appendChild(cell(item.name));
      tr.appendChild(cell((item.permissions || []).join(', '), 'mono'));
      rt.appendChild(tr);
    });
    const mt = $('members-table').querySelector('tbody');
    clearChildren(mt);
    (m.data.members || []).forEach((item) => {
      const tr = document.createElement('tr');
      tr.appendChild(cell(item.id, 'mono'));
      tr.appendChild(cell(item.email || item.subject || ''));
      tr.appendChild(cell((item.roles || []).join(', ')));
      tr.appendChild(cell(item.status || 'active'));
      mt.appendChild(tr);
    });
    const rest = $('resources-table').querySelector('tbody');
    clearChildren(rest);
    (res.data.resources || []).forEach((item) => {
      const tr = document.createElement('tr');
      tr.appendChild(cell(item.id, 'mono'));
      tr.appendChild(cell(item.name));
      tr.appendChild(cell(item.kind));
      tr.appendChild(cell(item.required_permission, 'mono'));
      tr.appendChild(cell(item.classification));
      rest.appendChild(tr);
    });
    await refreshVault();
  }

  $('form-role').addEventListener('submit', async (e) => {
    e.preventDefault();
    const r = await api('POST', '/api/local-admin/roles', {
      id: $('role-id').value.trim(),
      name: $('role-name').value.trim(),
      permissions: $('role-perms').value.split(',').map((s) => s.trim()).filter(Boolean)
    });
    showStatus(r.ok ? 'Saved local role.' : (r.data.error_description || 'Role update failed.'), !r.ok);
    if (r.ok) refreshAll();
  });
  $('form-member').addEventListener('submit', async (e) => {
    e.preventDefault();
    const r = await api('POST', '/api/local-admin/members', {
      email: $('member-email').value.trim() || null,
      subject: $('member-subject').value.trim() || null,
      roles: $('member-roles').value.split(',').map((s) => s.trim()).filter(Boolean)
    });
    showStatus(r.ok ? 'Saved local member.' : (r.data.error_description || 'Member update failed.'), !r.ok);
    if (r.ok) refreshAll();
  });
  $('form-resource').addEventListener('submit', async (e) => {
    e.preventDefault();
    const r = await api('POST', '/api/local-admin/resources', {
      id: $('resource-id').value.trim(),
      name: $('resource-name').value.trim(),
      kind: $('resource-kind').value.trim(),
      required_permission: $('resource-perm').value.trim()
    });
    showStatus(r.ok ? 'Saved local resource.' : (r.data.error_description || 'Resource update failed.'), !r.ok);
    if (r.ok) refreshAll();
  });

  if (window.location.hash === '#vault') switchTab('vault');
  else if (window.location.hash === '#resources') switchTab('resources');
  else switchTab('rbac');
  window.addEventListener('hashchange', () => {
    const h = window.location.hash.replace('#', '');
    if (h) switchTab(h);
  });
  refreshAll();
})();
"##;

/// Render the Versa Obsidian embedded sign-in page or authenticated workspace.
#[must_use]
pub fn render_embed_page(
    config: &AppConfig,
    member: Option<&AuthorizedMember>,
    authenticated_identity: Option<(&str, Option<&str>)>,
) -> String {
    let tenant_name = escape_html(&config.tenant_name);
    let tenant_id = escape_html(&config.tenant_id);
    let client_id = escape_html(&config.client_id);

    match (member, authenticated_identity) {
        (Some(local), _) => {
            let role_badges = local
                .roles
                .iter()
                .map(|r| format!(r#"<span class="status-pill">{}</span>"#, escape_html(r)))
                .collect::<Vec<_>>()
                .join(" ");
            let perm_badges = local
                .permissions
                .iter()
                .map(|p| format!(r#"<span class="status-pill neutral mono">{}</span>"#, escape_html(p)))
                .collect::<Vec<_>>()
                .join(" ");
            let header = versa_shell_header(&tenant_name, "workspace");
            let email = escape_html(local.email.as_deref().unwrap_or("unknown"));
            let sub = escape_html(&local.subject);
            format!(
                r##"<!DOCTYPE html>
<html lang="en">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1">
  <title>{tenant_name} Workspace — Versa Obsidian</title>
  <style>{VERSA_CSS}</style>
</head>
<body>
  {header}
  <main class="ws-main" id="main-content">
    <section class="app-sheet" id="workspace-card">
      <div class="app-sheet-bar">
        <div>
          <strong style="font-size:19px;font-family:var(--font-serif)">{tenant_name} Workspace</strong>
          <div style="font-size:12.5px;color:#4B5563">Signed in as {email} via Foundation Auth ({tenant_id})</div>
        </div>
        <div class="pb-group">
          <a class="pb-pill primary" id="link-open-admin" href="/admin">Open Local Admin Panel</a>
          <a class="pb-pill" id="link-tenant-data" href="/api/tenant/data">View Workspace JSON</a>
          <form method="post" action="/logout" id="logout-form" style="margin:0"><button type="submit" class="pb-pill" id="btn-logout">Sign out</button></form>
        </div>
      </div>
      <div class="app-sheet-body">
        <div class="ws-kpi-grid">
          <div class="ws-kpi-card"><div class="ws-kpi-lbl">Tenant ID</div><div class="mono" style="margin-top:4px;font-weight:600">{tenant_id}</div></div>
          <div class="ws-kpi-card"><div class="ws-kpi-lbl">Subject</div><div class="mono" style="margin-top:4px;font-weight:600;word-break:break-all">{sub}</div></div>
          <div class="ws-kpi-card"><div class="ws-kpi-lbl">Tracked Value</div><div class="ws-kpi-val tabular">$4,402,300</div></div>
          <div class="ws-kpi-card"><div class="ws-kpi-lbl">Isolated Vault</div><div class="mono" style="margin-top:4px;font-weight:600">{APP_VAULT_DISPLAY_NAME}</div></div>
        </div>
        <div style="display:flex;gap:14px;flex-wrap:wrap;align-items:center">
          <span style="font-size:12px;font-weight:600;color:#4B5563">Local roles</span>
          <span class="pill-list">{role_badges}</span>
          <span style="font-size:12px;font-weight:600;color:#4B5563;margin-left:8px">Permissions</span>
          <span class="pill-list">{perm_badges}</span>
        </div>
      </div>
      <div class="ws-table-wrap">
        <table class="ws-table">
          <thead><tr><th>ID</th><th>Record</th><th>Summary</th><th>Status</th></tr></thead>
          <tbody>
            <tr><td class="mono">EQ-102</td><td><strong>Northwind Treasury</strong></td><td class="tabular">$2,410,000</td><td><span class="status-pill">Synced</span></td></tr>
            <tr><td class="mono">EQ-108</td><td><strong>Euro Operating Pool</strong></td><td class="tabular">$842,300</td><td><span class="status-pill">Synced</span></td></tr>
            <tr><td class="mono">EQ-114</td><td><strong>Reserve T-Bills</strong></td><td class="tabular">$1,150,000</td><td><span class="status-pill warn">Pending</span></td></tr>
          </tbody>
        </table>
      </div>
    </section>
  </main>
</body>
</html>"##
            )
        }
        (None, Some((subject, email))) => {
            let sub = escape_html(subject);
            let em = escape_html(email.unwrap_or("none"));
            let left = versa_left_panel(&tenant_name);
            format!(
                r##"<!DOCTYPE html>
<html lang="en">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1">
  <title>{tenant_name} — Local Access Required</title>
  <style>{VERSA_CSS}</style>
</head>
<body>
  <main class="stage-wrap" id="main-content">
    <div class="split-frame">
      {left}
      <section class="right-pane" id="no-local-access-card">
        <h2 class="auth-h2">Local access required</h2>
        <p class="auth-sub">Foundation Auth verified your identity, but {tenant_name} has not assigned a local role to this account. Global roles never grant local access.</p>
        <div class="ws-kpi-card">
          <div class="ws-kpi-lbl">Subject</div>
          <div class="mono" style="margin-top:2px;word-break:break-all">{sub}</div>
          <div class="ws-kpi-lbl" style="margin-top:10px">Email</div>
          <div class="mono" style="margin-top:2px">{em}</div>
        </div>
        <form method="post" action="/logout" id="logout-form" style="margin:0">
          <button type="submit" class="cta-btn" id="btn-logout">Sign out</button>
        </form>
      </section>
    </div>
  </main>
</body>
</html>"##
            )
        }
        (None, None) => {
            let left = versa_left_panel(&tenant_name);
            let passkey_icon = passkey_svg();
            let issuer_origin_js = js_string_literal(&config.issuer_origin());
            let app_origin_js = js_string_literal(&config.app_origin());
            let script = EMBED_JS_TEMPLATE
                .replace("__ISSUER_ORIGIN__", &issuer_origin_js)
                .replace("__APP_ORIGIN__", &app_origin_js);
            format!(
                r##"<!DOCTYPE html>
<html lang="en">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1">
  <title>{tenant_name} — Embedded Sign-In</title>
  <style>{VERSA_CSS}</style>
</head>
<body>
  <main class="stage-wrap" id="main-content">
    <div class="split-frame" id="embedded-signin-card">
      {left}
      <section class="right-pane">
        <div class="embed-strategy-bar" role="tablist" aria-label="Embedding strategy" id="strategy-tablist">
          <button type="button" class="es-btn" role="tab" id="tab-inline" aria-selected="true" aria-controls="panel-inline" data-strategy="inline">Inline Component</button>
          <button type="button" class="es-btn" role="tab" id="tab-popup" aria-selected="false" aria-controls="panel-popup" data-strategy="popup">Hosted Popup</button>
          <button type="button" class="es-btn" role="tab" id="tab-iframe" aria-selected="false" aria-controls="panel-iframe" data-strategy="iframe">Sandboxed Iframe</button>
        </div>

        <div id="embed-status" class="status-box" role="status" aria-live="polite" hidden></div>

        <div id="panel-inline" role="tabpanel" aria-labelledby="tab-inline" style="display:flex;flex-direction:column;gap:14px">
          <h2 class="auth-h2">Welcome back</h2>
          <p class="auth-sub">Sign in to your {tenant_name} workspace. <span id="inline-methods-note">Passkeys are default.</span></p>
          <div id="optional-google-wrap" hidden>
            <button type="button" class="social-btn" id="googleBtn">
              <svg width="16" height="16" viewBox="0 0 24 24" aria-hidden="true"><path fill="#4285F4" d="M22.56 12.25c0-.78-.07-1.53-.2-2.25H12v4.26h5.92c-.26 1.37-1.04 2.53-2.21 3.31v2.77h3.57c2.08-1.92 3.28-4.74 3.28-8.09z"/><path fill="#34A853" d="M12 23c2.97 0 5.46-.98 7.28-2.66l-3.57-2.77c-.98.66-2.23 1.06-3.71 1.06-2.86 0-5.29-1.93-6.16-4.53H2.18v2.84C3.99 20.53 7.7 23 12 23z"/><path fill="#FBBC05" d="M5.84 14.09c-.22-.66-.35-1.36-.35-2.09s.13-1.43.35-2.09V7.07H2.18C1.43 8.55 1 10.22 1 12s.43 3.45 1.18 4.93l2.85-2.22.81-.62z"/><path fill="#EA4335" d="M12 5.38c1.62 0 3.06.56 4.21 1.64l3.15-3.15C17.45 2.09 14.97 1 12 1 7.7 1 3.99 3.47 2.18 7.07l3.66 2.84c.87-2.6 3.3-4.53 6.16-4.53z"/></svg>
              <span>Continue with Google</span>
            </button>
            <div class="or-div" style="margin-top:10px">or</div>
          </div>
          <div>
            <label class="f-label" for="inline-email">Email</label>
            <div class="f-input-wrap">
              <span class="f-icon" aria-hidden="true"><svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.7"><rect x="2" y="5" width="20" height="14" rx="2"/><path d="M2 7l10 6 10-6"/></svg></span>
              <input id="inline-email" class="f-input" type="email" autocomplete="email" placeholder="alex@northwind.io">
            </div>
          </div>
          <div id="optional-pw-wrap" hidden>
            <label class="f-label" for="inline-password">Password</label>
            <div class="f-input-wrap">
              <span class="f-icon" aria-hidden="true"><svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.7"><rect x="4" y="11" width="16" height="10" rx="2"/><path d="M8 11V7a4 4 0 018 0v4"/></svg></span>
              <input id="inline-password" class="f-input" type="password" autocomplete="current-password" placeholder="Optional password">
            </div>
          </div>
          <button type="button" class="cta-btn" id="btn-inline-submit">{passkey_icon}<span>Continue with passkey</span></button>
          <a class="alt-link" id="btn-inline-redirect-fallback" href="/login/redirect">Use full-page redirect instead</a>
          <p class="invite-note">Need access? Ask your workspace admin for an invite.</p>
        </div>

        <div id="panel-popup" role="tabpanel" aria-labelledby="tab-popup" hidden>
          <div class="popup-shell">
            <div class="chrome-strip"><span>auth.foundation.local/popup</span><span>Isolated window</span></div>
            <div class="embed-inner-pad">
              <h2 class="auth-h2">Hosted Popup</h2>
              <p class="auth-sub">Completes PKCE in an isolated popup window with strict origin checks.</p>
              <div class="ws-kpi-card">
                <div class="ws-kpi-lbl">Client ID</div>
                <div class="mono">{client_id}</div>
                <div class="ws-kpi-lbl" style="margin-top:8px">Expected message origin</div>
                <div class="mono" id="popup-expected-origin"></div>
              </div>
              <button type="button" class="cta-btn" id="btn-open-popup">{passkey_icon}<span>Open Sign-In Popup</span></button>
              <p class="invite-note">Need access? Ask your workspace admin for an invite.</p>
            </div>
          </div>
        </div>

        <div id="panel-iframe" role="tabpanel" aria-labelledby="tab-iframe" hidden>
          <div class="iframe-shell">
            <div class="chrome-strip"><span>sandbox="allow-scripts allow-forms allow-same-origin"</span><span>postMessage</span></div>
            <div class="embed-inner-pad">
              <h2 class="auth-h2">Sandboxed Iframe</h2>
              <p class="auth-sub">Loads Auth Core inside a sandboxed frame when frame-ancestors allows this origin.</p>
              <button type="button" class="cta-btn" id="btn-load-iframe">{passkey_icon}<span>Load Sign-In Frame</span></button>
              <iframe id="signin-iframe" class="embed-frame" sandbox="allow-scripts allow-forms allow-same-origin" referrerpolicy="strict-origin-when-cross-origin" title="Hosted Sign-In Frame" hidden></iframe>
              <p class="invite-note">Need access? Ask your workspace admin for an invite.</p>
            </div>
          </div>
        </div>

        <div class="trust-strip">
          <span class="trust-item"><svg width="13" height="13" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" aria-hidden="true"><path d="M12 22s8-4 8-10V5l-8-3-8 3v7c0 6 8 10 8 10z"/></svg><span>256-bit TLS</span></span>
          <span class="trust-item"><svg width="13" height="13" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" aria-hidden="true"><path d="M20 6L9 17l-5-5"/></svg><span>Passkeys</span></span>
          <span class="trust-item"><svg width="13" height="13" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" aria-hidden="true"><rect x="4" y="11" width="16" height="10" rx="2"/><path d="M8 11V7a4 4 0 018 0v4"/></svg><span>Isolated Vault</span></span>
        </div>
      </section>
    </div>
  </main>
  <script>{script}</script>
</body>
</html>"##
            )
        }
    }
}

/// Render the minimal completion HTML posted by `/popup-callback`.
///
/// Uses an exact JSON-escaped `targetOrigin` matching `config.app_origin()`.
#[must_use]
pub fn render_popup_complete_page(
    config: &AppConfig,
    state: &str,
    ok: bool,
    error: Option<&str>,
) -> String {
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
        r##"<!DOCTYPE html>
<html lang="en">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1">
  <title>{heading}</title>
  <style>{VERSA_CSS}</style>
</head>
<body>
  <main class="stage-wrap" id="popup-complete-main">
    <section class="app-sheet" style="max-width:460px;padding:28px" id="popup-complete-card">
      <h1 class="auth-h2">{heading}</h1>
      <p class="auth-sub" style="margin-top:8px">{copy_escaped}</p>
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
</html>"##
    )
}

/// Render the Versa Obsidian Local Admin Panel and isolated App Vault page.
#[must_use]
pub fn render_admin_page(config: &AppConfig) -> String {
    let tenant_name = escape_html(&config.tenant_name);
    let tenant_id = escape_html(&config.tenant_id);
    let header = versa_shell_header(&tenant_name, "admin");
    format!(
        r##"<!DOCTYPE html>
<html lang="en">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1">
  <title>{tenant_name} — Local Admin Panel &amp; Isolated Vault</title>
  <style>{VERSA_CSS}</style>
</head>
<body>
  {header}
  <main class="ws-main" id="admin-main">
    <div style="display:flex;justify-content:space-between;align-items:center;gap:12px;flex-wrap:wrap">
      <div>
        <h1 style="margin:0;font-family:var(--font-serif);font-size:26px">Local Admin Panel &amp; Isolated Vault</h1>
        <div style="font-size:13px;color:#4B5563">Separate Worker-scoped RBAC and APP_VAULT Durable Object for {tenant_name} (<span class="mono">{tenant_id}</span>).</div>
      </div>
      <div class="pb-group">
        <div class="pb-group" role="tablist" aria-label="Local admin sections">
          <button type="button" class="pb-pill" role="tab" data-admin-tab="rbac" aria-selected="true" aria-pressed="true">Roles &amp; Members</button>
          <button type="button" class="pb-pill" role="tab" data-admin-tab="resources" aria-selected="false" aria-pressed="false">Resources</button>
          <button type="button" class="pb-pill" role="tab" data-admin-tab="vault" aria-selected="false" aria-pressed="false">App Vault</button>
        </div>
        <button type="button" class="pb-pill primary" id="addVaultBtn">+ Add secret</button>
      </div>
    </div>

    <div id="admin-status" class="status-box" hidden></div>

    <div id="panel-rbac" role="tabpanel" style="display:flex;flex-direction:column;gap:18px">
      <section class="app-sheet" id="roles-section">
        <div class="app-sheet-bar">
          <div>
            <strong>Local Application Roles</strong>
            <div style="font-size:12px;color:#4B5563">Independent of Auth Core global roles.</div>
          </div>
          <span class="status-pill">Isolated RBAC</span>
        </div>
        <form id="form-role" class="form-grid">
          <input class="plain-input" id="role-id" name="id" placeholder="role id (e.g. analyst)" required>
          <input class="plain-input" id="role-name" name="name" placeholder="Role name" required>
          <input class="plain-input" id="role-perms" name="permissions" placeholder="workspace:read,resources:read" required>
          <button type="submit" class="pb-pill primary" style="height:38px;justify-content:center" id="btn-save-role">Save role</button>
        </form>
        <div class="ws-table-wrap">
          <table class="ws-table" id="roles-table"><thead><tr><th>ID</th><th>Name</th><th>Permissions</th></tr></thead><tbody></tbody></table>
        </div>
      </section>

      <section class="app-sheet" id="members-section">
        <div class="app-sheet-bar"><strong>Local Members</strong></div>
        <form id="form-member" class="form-grid">
          <input class="plain-input" id="member-email" name="email" placeholder="member@tenant.test">
          <input class="plain-input" id="member-subject" name="subject" placeholder="subject (optional)">
          <input class="plain-input" id="member-roles" name="roles" placeholder="viewer" required>
          <button type="submit" class="pb-pill primary" style="height:38px;justify-content:center" id="btn-save-member">Save member</button>
        </form>
        <div class="ws-table-wrap">
          <table class="ws-table" id="members-table"><thead><tr><th>ID</th><th>Identity</th><th>Roles</th><th>Status</th></tr></thead><tbody></tbody></table>
        </div>
      </section>
    </div>

    <div id="panel-resources" role="tabpanel" hidden>
      <section class="app-sheet" id="resources-section">
        <div class="app-sheet-bar"><strong>Local Resources</strong></div>
        <form id="form-resource" class="form-grid">
          <input class="plain-input" id="resource-id" name="id" placeholder="res-budget" required>
          <input class="plain-input" id="resource-name" name="name" placeholder="Resource title" required>
          <input class="plain-input" id="resource-kind" name="kind" placeholder="dashboard" required>
          <input class="plain-input" id="resource-perm" name="required_permission" placeholder="workspace:read" required>
          <button type="submit" class="pb-pill primary" style="height:38px;justify-content:center" id="btn-save-resource">Save resource</button>
        </form>
        <div class="ws-table-wrap">
          <table class="ws-table" id="resources-table"><thead><tr><th>ID</th><th>Name</th><th>Kind</th><th>Permission</th><th>Classification</th></tr></thead><tbody></tbody></table>
        </div>
      </section>
    </div>

    <div id="panel-vault" role="tabpanel" hidden>
      <section class="app-sheet" id="vault-section">
        <div class="app-sheet-bar">
          <div>
            <strong class="mono">{APP_VAULT_DISPLAY_NAME}</strong>
            <div style="font-size:12px;color:#4B5563">Isolated write-only APP_VAULT Durable Object separate from the Auth Core security zone.</div>
          </div>
          <div class="pb-group">
            <span class="status-pill">Write-only</span>
            <button type="button" class="pb-pill" id="addVaultInlineBtn">New secret</button>
          </div>
        </div>
        <div class="ws-table-wrap">
          <table class="ws-table" id="vault-table">
            <thead>
              <tr>
                <th>Key</th>
                <th>Category</th>
                <th>Value</th>
                <th>Updated (UTC)</th>
                <th>Status</th>
                <th>Version</th>
                <th>Action</th>
              </tr>
            </thead>
            <tbody></tbody>
          </table>
        </div>
      </section>
    </div>
  </main>

  <div class="modal-backdrop" id="modalMount" hidden>
    <div class="modal-dialog" role="dialog" aria-modal="true" aria-labelledby="modal-title">
      <div class="modal-head">
        <strong id="modal-title">Add app vault secret</strong>
        <button type="button" class="pb-pill" id="closeMBtn">Close</button>
      </div>
      <form id="vault-form">
        <div class="modal-body">
          <div>
            <label for="vault-key" class="f-label">Key name</label>
            <input id="vault-key" class="plain-input mono" required placeholder="TREASURY_API_KEY">
          </div>
          <div>
            <label for="vault-category" class="f-label">Category</label>
            <select id="vault-category" class="plain-input">
              <option value="API Key">API Key</option>
              <option value="Webhook">Webhook</option>
              <option value="Identity">Identity</option>
              <option value="Database">Database</option>
            </select>
          </div>
          <div>
            <label for="vault-value" class="f-label">Write-only secret</label>
            <input id="vault-value" class="plain-input mono" type="password" required autocomplete="new-password" placeholder="Paste secret value">
          </div>
          <div style="font-size:12px;color:#4B5563;background:#F3F4F6;padding:10px;border-radius:9px">
            Encrypted with ChaCha20-Poly1305 and stored write-only inside <span class="mono">{APP_VAULT_DISPLAY_NAME}</span>. Raw values are never returned.
          </div>
        </div>
        <div class="modal-foot">
          <button type="button" class="pb-pill" id="cancelMBtn">Cancel</button>
          <button type="submit" class="pb-pill primary">Save secret</button>
        </div>
      </form>
    </div>
  </div>
  <div id="toast" class="toast" role="status" aria-live="polite" hidden></div>
  <script>{ADMIN_JS}</script>
</body>
</html>"##
    )
}
