//! HTML templates for TenantApp One.
//!
//! Unauthenticated `/` and `/login` render the Skyline Glass Redirect view.
//! Authenticated `/` and `/admin` render the Assay Queue Precision workspace
//! with a collapsible `68px`/`224px` sidebar rail and the isolated App Vault.

use crate::config::AppConfig;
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

const SKYLINE_CSS: &str = r##"
:root {
  --font-sans: "Inter", "Plus Jakarta Sans", system-ui, -apple-system, BlinkMacSystemFont, "Segoe UI", sans-serif;
  --font-mono: ui-monospace, SFMono-Regular, Menlo, Monaco, Consolas, monospace;
}
*, *::before, *::after { box-sizing: border-box; }
html, body {
  margin: 0;
  padding: 0;
  min-height: 100%;
  font-family: var(--font-sans);
  font-size: 14px;
  line-height: 1.45;
  color: #111827;
  -webkit-font-smoothing: antialiased;
}
button, a { font-family: inherit; }
:focus-visible { outline: 2px solid #2563EB; outline-offset: 2px; }
.sky-stage {
  position: relative;
  min-height: 100vh;
  display: flex;
  align-items: center;
  justify-content: center;
  padding: 64px 20px 54px;
  overflow: hidden;
  background:
    radial-gradient(ellipse 90% 55% at 50% 8%, rgba(255, 255, 255, 0.34), transparent 62%),
    radial-gradient(ellipse 70% 42% at 15% 78%, rgba(255, 255, 255, 0.72), transparent 68%),
    radial-gradient(ellipse 75% 44% at 88% 82%, rgba(255, 255, 255, 0.68), transparent 65%),
    linear-gradient(180deg, #8ECDF2 0%, #BCE2F9 44%, #E5F3FD 76%, #F4F9FE 100%);
}
.sky-bg-svg {
  position: absolute;
  inset: 0;
  width: 100%;
  height: 100%;
  pointer-events: none;
}
.sky-brand {
  position: absolute;
  top: 22px;
  left: 26px;
  z-index: 5;
  display: inline-flex;
  align-items: center;
  gap: 10px;
  color: #111827;
  font-size: 16px;
  font-weight: 600;
  letter-spacing: -0.02em;
  text-decoration: none;
}
.sky-brand-sq {
  width: 32px;
  height: 32px;
  border-radius: 9px;
  background: linear-gradient(180deg, #272B36 0%, #14171F 100%);
  color: #FFFFFF;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  box-shadow: 0 6px 14px rgba(20, 23, 31, 0.2);
}
.sky-card {
  position: relative;
  z-index: 4;
  width: min(412px, 100%);
  border-radius: 26px;
  padding: 36px 32px 28px;
  text-align: center;
  background: linear-gradient(180deg, rgba(214, 241, 252, 0.92) 0%, rgba(239, 249, 254, 0.96) 24%, #FFFFFF 38%, #FFFFFF 100%);
  border: 1px solid rgba(255, 255, 255, 0.92);
  box-shadow: 0 28px 64px rgba(28, 92, 140, 0.16), 0 4px 14px rgba(28, 92, 140, 0.06);
}
.sky-icon-tile {
  width: 52px;
  height: 52px;
  margin: 0 auto 20px;
  border-radius: 14px;
  background: #FFFFFF;
  color: #14171F;
  display: flex;
  align-items: center;
  justify-content: center;
  border: 1px solid rgba(226, 232, 240, 0.8);
  box-shadow: 0 10px 24px rgba(15, 23, 42, 0.08);
}
.sky-title {
  margin: 0 0 8px;
  font-size: 22px;
  font-weight: 600;
  letter-spacing: -0.02em;
  color: #111827;
}
.sky-sub {
  margin: 0 auto 18px;
  max-width: 33ch;
  font-size: 13.5px;
  line-height: 1.5;
  color: #4B5563;
}
.sky-tenant-pill {
  display: inline-flex;
  align-items: center;
  gap: 7px;
  padding: 5px 12px;
  border-radius: 9999px;
  background: #F1F5F9;
  border: 1px solid #E2E8F0;
  color: #334155;
  font-size: 12px;
  font-weight: 500;
  margin-bottom: 18px;
}
.sky-dot {
  width: 6px;
  height: 6px;
  border-radius: 50%;
  background: #0D9488;
}
.sky-cta {
  width: 100%;
  height: 46px;
  padding: 0 18px;
  border: 0;
  border-radius: 12px;
  background: linear-gradient(180deg, #272B36 0%, #14171F 100%);
  color: #FFFFFF;
  font-size: 14px;
  font-weight: 600;
  text-decoration: none;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  gap: 8px;
  cursor: pointer;
  box-shadow: 0 10px 22px rgba(20, 23, 31, 0.22);
  transition: transform 120ms ease, box-shadow 120ms ease;
}
.sky-cta:hover { transform: translateY(-1px); box-shadow: 0 14px 26px rgba(20, 23, 31, 0.28); }
.sky-meta-box {
  text-align: left;
  background: #F8FAFC;
  border: 1px solid #E2E8F0;
  border-radius: 12px;
  padding: 12px 14px;
  margin-bottom: 16px;
  display: grid;
  gap: 8px;
}
.sky-meta-label { font-size: 11px; color: #525B6B; font-weight: 600; }
.sky-meta-val { font-family: var(--font-mono); font-size: 12px; color: #111827; word-break: break-all; }
.sky-divider {
  display: flex;
  align-items: center;
  gap: 10px;
  margin: 22px 0 14px;
  font-size: 11.5px;
  font-weight: 500;
  color: #4B5563;
}
.sky-divider::before,
.sky-divider::after {
  content: "";
  flex: 1;
  border-bottom: 1px dotted #CBD5E1;
}
.sky-caps {
  display: grid;
  grid-template-columns: repeat(3, 1fr);
  gap: 8px;
}
.sky-cap {
  padding: 8px 6px;
  border-radius: 10px;
  background: #F8FAFC;
  border: 1px solid #E2E8F0;
  color: #334155;
  font-size: 11px;
  font-weight: 500;
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 4px;
}
.sky-foot-link {
  display: inline-block;
  margin-top: 14px;
  font-size: 12px;
  color: #4B5563;
  text-decoration: none;
}
.sky-foot-link:hover { color: #111827; text-decoration: underline; }
"##;

const ASSAY_CSS: &str = r##"
:root {
  --canvas: #F4F6F9;
  --surface: #FFFFFF;
  --surface-subtle: #F3F4F6;
  --surface-hover: #F8FAFC;
  --border: #E5E7EB;
  --border-soft: #EEF0F3;
  --ink: #111827;
  --ink-2: #374151;
  --ink-3: #4B5563;
  --ink-4: #525B6B;
  --cobalt: #2563EB;
  --cobalt-hover: #1D4ED8;
  --cobalt-soft: #DBEAFE;
  --mint: #86EFAC;
  --mint-strong: #15803D;
  --mint-bg: #ECFDF5;
  --slate-seg: #CBD5E1;
  --amber: #F59E0B;
  --amber-bg: #FFFBEB;
  --amber-fg: #92400E;
  --amber-border: #FDE68A;
  --danger-fg: #B91C1C;
  --danger-bg: #FEF2F2;
  --danger-border: #FECACA;
  --radius-sm: 8px;
  --radius-md: 10px;
  --radius-lg: 16px;
  --radius-pill: 9999px;
  --font-sans: "Inter", "Plus Jakarta Sans", system-ui, -apple-system, BlinkMacSystemFont, "Segoe UI", sans-serif;
  --font-mono: ui-monospace, SFMono-Regular, Menlo, Monaco, Consolas, monospace;
}
*, *::before, *::after { box-sizing: border-box; }
::selection { background: var(--cobalt-soft); color: var(--ink); }
html, body {
  margin: 0;
  padding: 0;
  min-height: 100%;
  background: var(--canvas);
  color: var(--ink);
  font-family: var(--font-sans);
  font-size: 14px;
  line-height: 1.45;
  -webkit-font-smoothing: antialiased;
}
button, input, select { font-family: inherit; font-size: inherit; }
input { caret-color: var(--cobalt); }
:focus-visible { outline: 2px solid var(--cobalt); outline-offset: 2px; }
.tabular { font-variant-numeric: tabular-nums; }
.mono { font-family: var(--font-mono); font-size: 12px; }
[hidden], .hidden { display: none !important; }
.app-shell {
  display: grid;
  grid-template-columns: 68px minmax(0, 1fr);
  min-height: 100vh;
  transition: grid-template-columns 200ms cubic-bezier(0.22, 1, 0.36, 1);
}
.app-shell.sidebar-open { grid-template-columns: 224px minmax(0, 1fr); }
.sidebar {
  position: relative;
  background: var(--surface);
  border-right: 1px solid var(--border);
  padding: 14px 8px;
  display: flex;
  flex-direction: column;
  gap: 8px;
  z-index: 25;
  min-width: 0;
}
.app-shell.sidebar-open .sidebar { padding: 14px 12px; }
.sb-header {
  display: flex;
  align-items: center;
  justify-content: center;
  gap: 10px;
  padding: 2px 0 10px;
  position: relative;
}
.app-shell.sidebar-open .sb-header { justify-content: flex-start; padding-left: 4px; }
.brand-wordmark {
  display: none;
  font-size: 15px;
  font-weight: 700;
  letter-spacing: -0.02em;
  color: var(--ink);
  white-space: nowrap;
  overflow: hidden;
}
.app-shell.sidebar-open .brand-wordmark { display: block; }
.rail-toggle {
  position: absolute;
  right: -19px;
  top: 12px;
  width: 24px;
  height: 24px;
  border-radius: 50%;
  border: 1px solid var(--border);
  background: var(--surface);
  color: var(--ink-3);
  display: inline-flex;
  align-items: center;
  justify-content: center;
  cursor: pointer;
  z-index: 30;
  box-shadow: 0 2px 6px rgba(17, 24, 39, 0.08);
}
.app-shell.sidebar-open .rail-toggle { right: -23px; }
.rail-toggle:hover { color: var(--ink); border-color: #CBD5E1; }
.sb-section-label {
  display: none;
  font-size: 11px;
  font-weight: 600;
  color: var(--ink-4);
  padding: 8px 10px 2px;
}
.app-shell.sidebar-open .sb-section-label { display: block; }
.sb-nav { display: flex; flex-direction: column; gap: 4px; }
.sb-spacer { flex: 1; }
.rail-btn {
  position: relative;
  width: 100%;
  padding: 8px 4px;
  border: 0;
  border-radius: 10px;
  background: transparent;
  color: var(--ink-3);
  text-decoration: none;
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  gap: 3px;
  cursor: pointer;
  transition: background-color 120ms ease, color 120ms ease;
}
.rail-btn-label {
  font-size: 10.5px;
  font-weight: 500;
  line-height: 1.15;
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
  max-width: 56px;
}
.app-shell.sidebar-open .rail-btn {
  flex-direction: row;
  justify-content: flex-start;
  padding: 9px 11px;
  gap: 10px;
}
.app-shell.sidebar-open .rail-btn-label { font-size: 13.5px; max-width: none; }
.rail-btn:hover { background: var(--surface-subtle); color: var(--ink); }
.rail-btn[aria-current="page"] { background: var(--ink); color: #FFFFFF; }
.rail-badge {
  position: absolute;
  top: 4px;
  right: 7px;
  min-width: 16px;
  height: 16px;
  padding: 0 4px;
  border-radius: var(--radius-pill);
  background: #E5E7EB;
  color: var(--ink);
  font-size: 10px;
  font-weight: 700;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  font-variant-numeric: tabular-nums;
}
.app-shell.sidebar-open .rail-badge {
  position: static;
  margin-left: auto;
  min-width: 20px;
  height: 20px;
  font-size: 11px;
}
.rail-btn[aria-current="page"] .rail-badge { background: rgba(255, 255, 255, 0.22); color: #FFFFFF; }
.main-col {
  padding: 20px 26px 26px;
  display: flex;
  flex-direction: column;
  gap: 18px;
  min-width: 0;
  max-width: 1460px;
  width: 100%;
}
.top-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 16px;
  flex-wrap: wrap;
}
.page-title {
  margin: 0;
  font-size: 22px;
  font-weight: 700;
  letter-spacing: -0.02em;
  color: var(--ink);
}
.page-sub { margin: 2px 0 0; font-size: 13px; color: var(--ink-4); }
.header-actions { display: flex; align-items: center; gap: 10px; flex-wrap: wrap; }
.pill-btn {
  height: 36px;
  padding: 0 14px;
  border: 1px solid var(--border);
  border-radius: var(--radius-pill);
  background: var(--surface);
  color: var(--ink);
  font-size: 13px;
  font-weight: 500;
  text-decoration: none;
  display: inline-flex;
  align-items: center;
  gap: 7px;
  cursor: pointer;
  white-space: nowrap;
}
.pill-btn:hover { background: var(--surface-hover); border-color: #CBD5E1; }
.pill-btn.danger { color: var(--danger-fg); border-color: var(--danger-border); }
.pill-btn.danger:hover { background: var(--danger-bg); }
.search-pill {
  height: 36px;
  padding: 0 8px 0 12px;
  border: 1px solid var(--border);
  border-radius: var(--radius-pill);
  background: var(--surface);
  display: inline-flex;
  align-items: center;
  gap: 8px;
  min-width: 240px;
}
.search-pill input {
  border: 0;
  background: transparent;
  width: 100%;
  color: var(--ink);
  font-size: 13px;
  outline: none;
}
.kbd-chip {
  width: 20px;
  height: 20px;
  border-radius: 5px;
  background: var(--surface-subtle);
  color: var(--ink-3);
  font-family: var(--font-mono);
  font-size: 11px;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  flex-shrink: 0;
}
.circle-icon {
  width: 36px;
  height: 36px;
  border-radius: 50%;
  border: 1px solid var(--border);
  background: var(--surface);
  color: var(--ink-2);
  display: inline-flex;
  align-items: center;
  justify-content: center;
  cursor: pointer;
}
.card {
  background: var(--surface);
  border: 1px solid var(--border);
  border-radius: var(--radius-lg);
}
.identity-strip {
  padding: 14px 18px;
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 14px;
  flex-wrap: wrap;
}
.identity-meta { display: flex; align-items: center; gap: 14px; flex-wrap: wrap; font-size: 12.5px; color: var(--ink-3); }
.pill-list { display: inline-flex; flex-wrap: wrap; gap: 6px; align-items: center; }
.summary-grid { display: grid; grid-template-columns: 1.9fr 1fr; gap: 14px; }
.summary-card { padding: 18px 22px; display: flex; flex-direction: column; gap: 14px; }
.sum-top {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
  font-size: 12.5px;
  color: var(--ink-4);
  flex-wrap: wrap;
}
.sum-metric-row { display: flex; align-items: baseline; gap: 10px; flex-wrap: wrap; }
.big-num {
  font-size: 24px;
  font-weight: 700;
  letter-spacing: -0.025em;
  color: var(--ink);
  font-variant-numeric: tabular-nums;
}
.muted-amt { font-size: 14px; color: var(--ink-4); font-variant-numeric: tabular-nums; }
.seg-bar { display: grid; grid-template-columns: repeat(48, minmax(0, 1fr)); gap: 3px; height: 22px; }
.seg-block { border-radius: 3px; }
.seg-approved { background: var(--mint); }
.seg-held { background: var(--slate-seg); }
.seg-issue { background: var(--amber); }
.legend-row { display: flex; align-items: center; gap: 18px; flex-wrap: wrap; font-size: 12px; color: var(--ink-3); }
.legend-item { display: inline-flex; align-items: center; gap: 6px; font-variant-numeric: tabular-nums; }
.leg-sq { width: 8px; height: 8px; border-radius: 2px; flex-shrink: 0; }
.mini-timeline {
  margin-top: auto;
  display: grid;
  grid-template-columns: repeat(4, 1fr);
  gap: 8px;
  position: relative;
  padding-top: 20px;
}
.mini-timeline::before {
  content: "";
  position: absolute;
  left: 6px;
  right: 6px;
  top: 28px;
  height: 1px;
  background: var(--border);
}
.tl-point { position: relative; font-size: 11px; color: var(--ink-4); }
.tl-amt { position: absolute; top: -22px; left: 0; font-weight: 600; color: var(--ink); font-variant-numeric: tabular-nums; }
.tl-dot { width: 8px; height: 8px; border-radius: 50%; background: var(--mint-strong); margin: 4px 0 6px; position: relative; z-index: 2; }
.tl-dot.neutral { background: #CBD5E1; }
.table-toolbar {
  padding: 14px 18px;
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
  border-bottom: 1px solid var(--border-soft);
  flex-wrap: wrap;
}
.filter-group { display: flex; align-items: center; gap: 6px; flex-wrap: wrap; }
.filter-chip {
  height: 32px;
  padding: 0 13px;
  border: 0;
  border-radius: var(--radius-pill);
  background: var(--surface-subtle);
  color: var(--ink-2);
  font-size: 13px;
  font-weight: 500;
  cursor: pointer;
  display: inline-flex;
  align-items: center;
  gap: 6px;
  font-variant-numeric: tabular-nums;
}
.filter-chip[aria-pressed="true"], .filter-chip[aria-selected="true"] { background: var(--ink); color: #FFFFFF; }
.filter-count { opacity: 0.78; font-size: 12px; }
.table-wrap { width: 100%; overflow-x: auto; }
table { width: 100%; border-collapse: collapse; min-width: 720px; }
th {
  padding: 10px 16px;
  text-align: left;
  font-size: 11px;
  font-weight: 600;
  letter-spacing: 0.03em;
  color: var(--ink-4);
  border-bottom: 1px solid var(--border-soft);
  white-space: nowrap;
}
td {
  padding: 12px 16px;
  font-size: 13px;
  color: var(--ink);
  border-bottom: 1px solid var(--border-soft);
  vertical-align: middle;
}
.group-row td { background: #FAFBFD; padding: 8px 16px; font-size: 11.5px; font-weight: 600; color: var(--ink-3); }
tbody tr:last-child td { border-bottom: 0; }
tbody tr:not(.group-row):hover td { background: var(--surface-hover); }
.inv-chk { width: 17px; height: 17px; accent-color: var(--cobalt); cursor: pointer; margin: 0; }
.v-name { font-weight: 600; color: var(--ink); }
.v-sub { font-size: 11.5px; color: var(--ink-4); margin-top: 1px; }
.dots-3 { display: inline-flex; align-items: center; gap: 5px; }
.mdot { width: 7px; height: 7px; border-radius: 50%; background: var(--mint-strong); }
.mdot.miss { background: transparent; border: 1.5px solid #94A3B8; }
.conf-wrap { display: inline-flex; align-items: center; gap: 8px; }
.conf-track { width: 64px; height: 5px; border-radius: 9999px; background: var(--surface-subtle); overflow: hidden; }
.conf-fill { height: 100%; border-radius: 9999px; }
.warn-pill {
  display: inline-flex;
  align-items: center;
  gap: 5px;
  padding: 3px 9px;
  border-radius: var(--radius-pill);
  background: var(--amber-bg);
  border: 1px solid var(--amber-border);
  color: var(--amber-fg);
  font-size: 11.5px;
  font-weight: 600;
  white-space: nowrap;
}
.ok-pill {
  display: inline-flex;
  align-items: center;
  gap: 5px;
  padding: 3px 9px;
  border-radius: var(--radius-pill);
  background: var(--mint-bg);
  color: var(--mint-strong);
  font-size: 11.5px;
  font-weight: 600;
  white-space: nowrap;
}
.neutral-pill {
  display: inline-flex;
  align-items: center;
  padding: 3px 9px;
  border-radius: var(--radius-pill);
  background: var(--surface-subtle);
  color: var(--ink-2);
  font-size: 11.5px;
  font-weight: 500;
  white-space: nowrap;
}
.due-chip {
  display: inline-block;
  margin-left: 6px;
  padding: 1px 6px;
  border-radius: var(--radius-pill);
  background: var(--amber-bg);
  color: var(--amber-fg);
  font-size: 10.5px;
  font-weight: 600;
}
.bulk-bar {
  position: sticky;
  bottom: 14px;
  padding: 14px 20px;
  background: var(--surface);
  border: 1px solid var(--border);
  border-radius: var(--radius-lg);
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 14px;
  flex-wrap: wrap;
  box-shadow: 0 8px 24px rgba(15, 23, 42, 0.08);
}
.bulk-left { display: flex; align-items: baseline; gap: 10px; flex-wrap: wrap; }
.bulk-total { font-size: 20px; font-weight: 700; letter-spacing: -0.02em; font-variant-numeric: tabular-nums; }
.bulk-meta { font-size: 12.5px; color: var(--ink-4); }
.bulk-actions { display: flex; align-items: center; gap: 8px; flex-wrap: wrap; }
.btn-cobalt {
  height: 38px;
  padding: 0 16px;
  border: 0;
  border-radius: 10px;
  background: var(--cobalt);
  color: #FFFFFF;
  font-size: 13.5px;
  font-weight: 600;
  display: inline-flex;
  align-items: center;
  gap: 8px;
  cursor: pointer;
  white-space: nowrap;
}
.btn-cobalt:hover { background: var(--cobalt-hover); }
.btn-cobalt:disabled { background: #94A3B8; cursor: not-allowed; }
.btn-hold {
  height: 38px;
  padding: 0 14px;
  border: 1px solid var(--border);
  border-radius: 10px;
  background: var(--surface);
  color: var(--ink);
  font-size: 13px;
  font-weight: 500;
  display: inline-flex;
  align-items: center;
  gap: 8px;
  cursor: pointer;
}
.key-tag {
  padding: 1px 5px;
  border-radius: 4px;
  background: rgba(255, 255, 255, 0.22);
  font-family: var(--font-mono);
  font-size: 10.5px;
}
.btn-hold .key-tag { background: var(--surface-subtle); color: var(--ink-3); }
.form-grid {
  padding: 14px 18px;
  display: grid;
  grid-template-columns: repeat(auto-fit, minmax(170px, 1fr));
  gap: 10px;
  border-bottom: 1px solid var(--border-soft);
}
.field-input {
  width: 100%;
  height: 38px;
  padding: 0 12px;
  border: 1px solid var(--border);
  border-radius: 9px;
  background: var(--surface);
  color: var(--ink);
}
.status-banner {
  padding: 10px 14px;
  border-radius: 10px;
  font-size: 13px;
  background: var(--mint-bg);
  color: var(--mint-strong);
  border: 1px solid #A7F3D0;
}
.status-banner.error { background: var(--danger-bg); color: var(--danger-fg); border-color: var(--danger-border); }
.modal-backdrop {
  position: fixed;
  inset: 0;
  z-index: 60;
  background: rgba(15, 23, 42, 0.34);
  display: flex;
  align-items: center;
  justify-content: center;
  padding: 16px;
}
.modal-dialog {
  width: min(460px, 100%);
  background: var(--surface);
  border: 1px solid var(--border);
  border-radius: var(--radius-lg);
  overflow: hidden;
  box-shadow: 0 16px 40px rgba(15, 23, 42, 0.16);
}
.modal-head { padding: 16px 20px; border-bottom: 1px solid var(--border-soft); display: flex; justify-content: space-between; align-items: center; }
.modal-body { padding: 18px 20px; display: flex; flex-direction: column; gap: 14px; }
.modal-foot { padding: 12px 20px; border-top: 1px solid var(--border-soft); display: flex; justify-content: flex-end; gap: 8px; }
.toast {
  position: fixed;
  right: 20px;
  bottom: 84px;
  background: var(--ink);
  color: #FFFFFF;
  padding: 10px 14px;
  border-radius: 9px;
  font-size: 13px;
  z-index: 80;
}
@media (max-width: 1024px) {
  .summary-grid { grid-template-columns: 1fr; }
}
"##;

fn sapphire_orb_svg(size: u32, id_prefix: &str) -> String {
    let radius = if size > 24 { 11 } else { 20 };
    let orb_r = if size > 24 { 13 } else { 19 };
    let hi_r = if size > 24 { 7 } else { 10 };
    format!(
        r##"<svg width="{size}" height="{size}" viewBox="0 0 40 40" aria-hidden="true" style="display:block;border-radius:{radius}px;flex-shrink:0"><defs><radialGradient id="{id_prefix}a" cx="56%" cy="54%" r="52%"><stop offset="0%" stop-color="#93C5FD"/><stop offset="38%" stop-color="#3B82F6"/><stop offset="72%" stop-color="#1E3A8A"/><stop offset="100%" stop-color="#0B1120"/></radialGradient><radialGradient id="{id_prefix}b" cx="42%" cy="38%" r="36%"><stop offset="0%" stop-color="#FFFFFF" stop-opacity="0.72"/><stop offset="100%" stop-color="#60A5FA" stop-opacity="0"/></radialGradient></defs><rect width="40" height="40" rx="{radius}" fill="#0B1120"/><circle cx="20" cy="20" r="{orb_r}" fill="url(#{id_prefix}a)"/><circle cx="17" cy="16" r="{hi_r}" fill="url(#{id_prefix}b)"/></svg>"##
    )
}

fn avatar_portrait_svg() -> &'static str {
    r##"<svg width="34" height="34" viewBox="0 0 36 36" aria-hidden="true" style="display:block;border-radius:50%;border:1px solid #E5E7EB;flex-shrink:0"><rect width="36" height="36" rx="18" fill="#E6ECF2"/><path d="M11 21c0-6 3-11 7-11s7 5 7 11v7H11v-7z" fill="#334155"/><path d="M7 36c1.5-6 5.5-9 11-9s9.5 3 11 9H7z" fill="#1E293B"/><path d="M14 27h8l-4 5-4-5z" fill="#F1F5F9"/><circle cx="18" cy="17.5" r="5.5" fill="#EAC3A7"/><path d="M12.3 17c.3-3.6 2.8-5.8 5.9-5.8 2.8 0 5.1 1.9 5.5 5-1.9-1.2-3.8-1.8-6-1.8-2 0-3.8.9-5.4 2.6z" fill="#2A2421"/><circle cx="16.1" cy="17.6" r="0.7" fill="#1E293B"/><circle cx="19.9" cy="17.6" r="0.7" fill="#1E293B"/><path d="M16.5 20.1c.9.7 2.1.7 3 0" fill="none" stroke="#9A6B54" stroke-width="0.9" stroke-linecap="round"/></svg>"##
}

fn passkey_svg(size: u32) -> String {
    format!(
        r##"<svg width="{size}" height="{size}" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M12 10a2 2 0 00-2 2c0 1.02-.1 2.51-.26 4"/><path d="M14 13.12c0 2.38 0 6.38-1 8.88"/><path d="M5 19.5C5.5 18 6 15 6 12a6 6 0 01.34-2"/><path d="M9 6.8a6 6 0 019 5.2v2"/></svg>"##
    )
}

fn render_sidebar(tenant_name: &str, active: &str) -> String {
    let orb = sapphire_orb_svg(38, "sbOrb");
    let current = |id: &str| if active == id { "page" } else { "false" };
    format!(
        r##"<aside class="sidebar" aria-label="Application navigation">
  <div class="sb-header">
    {orb}
    <span class="brand-wordmark">{tenant_name}</span>
    <button type="button" class="rail-toggle" id="railToggleBtn" aria-label="Toggle sidebar" aria-expanded="false">
      <svg id="railToggleIcon" width="13" height="13" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"><path d="M9 6l6 6-6 6"/></svg>
    </button>
  </div>
  <div class="sb-section-label">Operations</div>
  <nav class="sb-nav">
    <a class="rail-btn" href="/" data-rail="overview" aria-current="{c_overview}" title="Close">
      <svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M12 20a8 8 0 118-8"/><path d="M12 12l4-4"/><path d="M4 20h16"/></svg>
      <span class="rail-btn-label">Close</span>
    </a>
    <a class="rail-btn" href="/" data-rail="queue" aria-current="{c_queue}" title="Queue">
      <svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M4 7a2 2 0 012-2h12a2 2 0 012 2v10a2 2 0 01-2 2H6a2 2 0 01-2-2V7z"/><path d="M4 13h5l1.5 2h3L15 13h5"/></svg>
      <span class="rail-btn-label">Queue</span>
    </a>
    <a class="rail-btn" href="/#issues" data-rail="issues" aria-current="{c_issues}" title="Issues">
      <svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M12 3.5L2.5 19.5h19L12 3.5z"/><path d="M12 9.5v4M12 16.5h.01"/></svg>
      <span class="rail-btn-label">Issues</span>
      <span class="rail-badge">3</span>
    </a>
    <a class="rail-btn" href="/api/tenant/data" data-rail="audit" aria-current="{c_audit}" title="Audit">
      <svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M3.5 12a8.5 8.5 0 102.5-6L3.5 8.5"/><path d="M3.5 4v4.5H8"/><path d="M12 8v4l2.8 1.8"/></svg>
      <span class="rail-btn-label">Audit</span>
    </a>
    <a class="rail-btn" href="/#value" data-rail="value" aria-current="{c_value}" title="Value">
      <svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M3.5 17l5.5-5.5 4 4L20.5 8"/><path d="M15 8h5.5v5.5"/></svg>
      <span class="rail-btn-label">Value</span>
    </a>
    <a class="rail-btn" href="/admin" data-rail="admin" id="nav-admin" aria-current="{c_admin}" title="Admin">
      <svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M12 22s8-4 8-10V5l-8-3-8 3v7c0 6 8 10 8 10z"/><path d="M9 12l2 2 4-4"/></svg>
      <span class="rail-btn-label">Admin</span>
    </a>
    <a class="rail-btn" href="/admin#vault" data-rail="vault" id="nav-vault" aria-current="{c_vault}" title="Vault">
      <svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><circle cx="8" cy="12" r="4"/><path d="M12 12h9M18 12v3M15 12v2"/></svg>
      <span class="rail-btn-label">Vault</span>
    </a>
  </nav>
  <div class="sb-spacer"></div>
  <div class="sb-section-label">System</div>
  <nav class="sb-nav">
    <a class="rail-btn" href="/admin" title="Settings">
      <svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M4 7h10M18 7h2M4 17h4M12 17h8"/><circle cx="16" cy="7" r="2"/><circle cx="10" cy="17" r="2"/></svg>
      <span class="rail-btn-label">Settings</span>
    </a>
    <form method="post" action="/logout" style="margin:0;width:100%">
      <button type="submit" class="rail-btn" title="Sign out">
        <svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M9 21H5a2 2 0 01-2-2V5a2 2 0 012-2h4"/><path d="M16 17l5-5-5-5"/><path d="M21 12H9"/></svg>
        <span class="rail-btn-label">Sign out</span>
      </button>
    </form>
  </nav>
</aside>"##,
        c_overview = current("overview"),
        c_queue = current("queue"),
        c_issues = current("issues"),
        c_audit = current("audit"),
        c_value = current("value"),
        c_admin = current("admin"),
        c_vault = current("vault"),
    )
}

fn render_skyline_page(tenant_name: &str, card_inner: String) -> String {
    format!(
        r##"<!DOCTYPE html>
<html lang="en">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1">
  <title>{tenant_name} — Skyline Glass Redirect</title>
  <style>{SKYLINE_CSS}</style>
</head>
<body>
  <main class="sky-stage" id="main-content">
    <svg class="sky-bg-svg" viewBox="0 0 1440 900" preserveAspectRatio="xMidYMid slice" aria-hidden="true">
      <defs>
        <filter id="cloudBlur" x="-15%" y="-25%" width="130%" height="150%">
          <feGaussianBlur stdDeviation="24"/>
        </filter>
      </defs>
      <circle cx="720" cy="610" r="350" fill="none" stroke="#FFFFFF" stroke-opacity="0.5" stroke-width="1.2"/>
      <circle cx="720" cy="610" r="515" fill="none" stroke="#FFFFFF" stroke-opacity="0.38" stroke-width="1.1"/>
      <circle cx="720" cy="610" r="680" fill="none" stroke="#FFFFFF" stroke-opacity="0.25" stroke-width="1"/>
      <g filter="url(#cloudBlur)" opacity="0.86">
        <ellipse cx="180" cy="790" rx="280" ry="110" fill="#FFFFFF"/>
        <ellipse cx="430" cy="835" rx="260" ry="96" fill="#FFFFFF"/>
        <ellipse cx="760" cy="860" rx="340" ry="115" fill="#FFFFFF"/>
        <ellipse cx="1110" cy="825" rx="310" ry="110" fill="#FFFFFF"/>
        <ellipse cx="1340" cy="770" rx="240" ry="98" fill="#FFFFFF"/>
        <ellipse cx="320" cy="735" rx="140" ry="52" fill="#F8FCFF"/>
        <ellipse cx="1160" cy="740" rx="160" ry="56" fill="#F8FCFF"/>
      </g>
    </svg>
    <a class="sky-brand" href="/" id="brand-link">
      <span class="sky-brand-sq" aria-hidden="true">
        <svg width="17" height="17" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="5"/><path d="M12 3v3M12 18v3M3 12h3M18 12h3"/></svg>
      </span>
      <span>{tenant_name}</span>
    </a>
    {card_inner}
  </main>
</body>
</html>"##
    )
}

const WORKSPACE_JS: &str = r##"
(function () {
  'use strict';
  const shell = document.getElementById('app-shell');
  const railBtn = document.getElementById('railToggleBtn');
  const railIcon = document.getElementById('railToggleIcon');
  const toastEl = document.getElementById('toast');
  let toastTimer = null;

  function showToast(msg) {
    if (!toastEl) return;
    toastEl.textContent = msg;
    toastEl.hidden = false;
    if (toastTimer) clearTimeout(toastTimer);
    toastTimer = setTimeout(() => { toastEl.hidden = true; }, 2500);
  }

  if (railBtn && shell) {
    railBtn.addEventListener('click', () => {
      const open = shell.classList.toggle('sidebar-open');
      railBtn.setAttribute('aria-expanded', String(open));
      if (railIcon) {
        const path = railIcon.querySelector('path');
        if (path) path.setAttribute('d', open ? 'M15 6l-6 6 6 6' : 'M9 6l6 6-6 6');
      }
    });
  }

  let invoices = [
    { id: 'i1', group: 'issue', vendor: 'Keystone Steel Supply', code: 'KSS-20481 · 7 lines', amount: 39597.00, payBy: 'Oct 13', note: 'save $791.94 · due Nov 2', dots: [1, 1, 1], conf: 71.2, reason: 'Price +2.5%', selected: false },
    { id: 'i2', group: 'issue', vendor: 'Great Lakes Freight', code: 'GLF-90311 · 2 lines', amount: 2640.00, payBy: 'Oct 18', note: '', dots: [1, 1, 0], conf: 88.4, reason: 'No receipt yet', selected: false },
    { id: 'i3', group: 'issue', vendor: 'Summit Abrasives', code: 'SA-2210 · 4 lines', amount: 3450.00, payBy: 'Oct 21', note: '', dots: [1, 1, 1], conf: 64.0, reason: 'Possible duplicate', selected: false },
    { id: 'i4', group: 'held', vendor: 'Buckeye Bearings', code: 'BB-30418 · 15 lines', amount: 8905.20, payBy: 'Oct 10', dueSoon: 'in 2 days', note: 'save $178.10 · due Oct 20', dots: [1, 1, 1], conf: 94.1, reason: 'Below 95%', selected: false },
    { id: 'i5', group: 'held', vendor: 'Penn Hydraulics', code: 'PH-4471 · 8 lines', amount: 27415.00, payBy: 'Oct 15', note: 'save $548.30 · due Nov 4', dots: [1, 1, 1], conf: 98.1, reason: 'Over $25k', selected: true },
    { id: 'i6', group: 'held', vendor: 'Ohio Valley Gas', code: 'OVG-7710 · 4 lines', amount: 1312.45, payBy: 'Oct 25', note: '', dots: [1, 1, 1], conf: 96.8, reason: 'New vendor', selected: true },
    { id: 'i7', group: 'held', vendor: 'Tri-State Welding', code: 'TSW-6634 · 11 lines', amount: 12770.00, payBy: 'Oct 28', note: '', dots: [1, 1, 1], conf: 97.2, reason: 'New vendor', selected: true },
    { id: 'i8', group: 'held', vendor: 'Allegheny Coatings', code: 'ACI-5521 · 9 lines', amount: 31880.00, payBy: 'Nov 2', note: '', dots: [1, 1, 1], conf: 99.4, reason: 'Over $25k', selected: true }
  ];

  const EMBLEMS = {
    i1: '<svg width="22" height="22" viewBox="0 0 24 24" aria-hidden="true"><polygon points="5,4 19,4 16,20 8,20" fill="#1E293B"/><rect x="10.2" y="8" width="3.6" height="8" rx="1" fill="#FFFFFF"/></svg>',
    i2: '<svg width="22" height="22" viewBox="0 0 24 24" aria-hidden="true"><circle cx="12" cy="12" r="9.5" fill="none" stroke="#334155" stroke-width="1.6"/><path d="M5 13c2-2 4-2 6 0s4 2 6 0 2-1 2.5-.5M6 16.5c1.8-1.5 3.6-1.5 5.4 0s3.6 1.5 5.4 0" fill="none" stroke="#0F766E" stroke-width="1.6" stroke-linecap="round"/></svg>',
    i3: '<svg width="22" height="22" viewBox="0 0 24 24" aria-hidden="true"><path d="M3 19l6-11 4 6 3-4 5 9H3z" fill="#C2410C"/><path d="M9 8l2.2 3.4L8.2 12.8 7 11.4z" fill="#FFEDD5"/></svg>',
    i4: '<svg width="22" height="22" viewBox="0 0 24 24" aria-hidden="true"><circle cx="12" cy="12" r="9" fill="none" stroke="#334155" stroke-width="1.8"/><circle cx="12" cy="12" r="4" fill="none" stroke="#334155" stroke-width="1.6"/><circle cx="12" cy="5.5" r="1.2" fill="#334155"/><circle cx="12" cy="18.5" r="1.2" fill="#334155"/><circle cx="5.5" cy="12" r="1.2" fill="#334155"/><circle cx="18.5" cy="12" r="1.2" fill="#334155"/></svg>',
    i5: '<svg width="22" height="22" viewBox="0 0 24 24" aria-hidden="true"><polygon points="12,2.5 20,7.2 20,16.8 12,21.5 4,16.8 4,7.2" fill="none" stroke="#0F766E" stroke-width="1.8"/><circle cx="12" cy="12" r="3" fill="#0F766E"/></svg>',
    i6: '<svg width="22" height="22" viewBox="0 0 24 24" aria-hidden="true"><path d="M12 3s6 5.2 6 10.5a6 6 0 11-12 0C6 8.2 12 3 12 3z" fill="#15803D"/><path d="M12 10s3 2.5 3 5a3 3 0 11-6 0c0-2.5 3-5 3-5z" fill="#DCFCE7"/></svg>',
    i7: '<svg width="22" height="22" viewBox="0 0 24 24" aria-hidden="true"><polygon points="12,4 19,17 5,17" fill="none" stroke="#334155" stroke-width="1.7"/><polygon points="12,9 15.5,15.5 8.5,15.5" fill="none" stroke="#334155" stroke-width="1.5"/></svg>',
    i8: '<svg width="22" height="22" viewBox="0 0 24 24" aria-hidden="true"><path d="M4 9l8-5 8 5-8 5-8-5z" fill="#7E22CE" opacity="0.85"/><path d="M4 14l8 5 8-5" fill="none" stroke="#7E22CE" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/></svg>'
  };

  let activeFilter = 'needs';
  let query = '';
  const tbody = document.getElementById('queue-tbody');
  const bulkTotal = document.getElementById('bulk-total');
  const bulkMeta = document.getElementById('bulk-meta');
  const approveBtn = document.getElementById('approveBtn');
  const approveLabel = document.getElementById('approveBtnLabel');

  function money(n) {
    return '$' + n.toLocaleString('en-US', { minimumFractionDigits: 2, maximumFractionDigits: 2 });
  }

  function svgEl(markup) {
    const holder = document.createElement('span');
    holder.style.display = 'inline-flex';
    holder.style.alignItems = 'center';
    holder.style.justifyContent = 'center';
    holder.style.width = '24px';
    holder.style.height = '24px';
    holder.style.flexShrink = '0';
    holder.innerHTML = markup;
    return holder;
  }

  function renderRow(item) {
    const tr = document.createElement('tr');
    const isIssue = item.group === 'issue';
    const tdChk = document.createElement('td');
    if (isIssue) {
      const badge = document.createElement('span');
      badge.style.display = 'inline-flex';
      badge.style.alignItems = 'center';
      badge.style.justifyContent = 'center';
      badge.style.width = '22px';
      badge.style.height = '22px';
      badge.style.borderRadius = '50%';
      badge.style.background = item.id === 'i3' ? '#FEF3C7' : '#F3F4F6';
      badge.style.color = item.id === 'i3' ? '#B45309' : '#64748B';
      badge.innerHTML = '<svg width="13" height="13" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M12 3L2.5 19.5h19L12 3z"/><path d="M12 9.5v4M12 16.5h.01"/></svg>';
      tdChk.appendChild(badge);
    } else {
      const chk = document.createElement('input');
      chk.type = 'checkbox';
      chk.className = 'inv-chk';
      chk.checked = item.selected;
      chk.setAttribute('aria-label', 'Select ' + item.vendor);
      chk.addEventListener('change', () => {
        item.selected = chk.checked;
        updateBulk();
      });
      tdChk.appendChild(chk);
    }
    tr.appendChild(tdChk);

    const tdVendor = document.createElement('td');
    const wrap = document.createElement('div');
    wrap.style.display = 'flex';
    wrap.style.alignItems = 'center';
    wrap.style.gap = '11px';
    wrap.appendChild(svgEl(EMBLEMS[item.id] || ''));
    const textWrap = document.createElement('div');
    const nm = document.createElement('div');
    nm.className = 'v-name';
    nm.textContent = item.vendor;
    const sub = document.createElement('div');
    sub.className = 'v-sub';
    sub.textContent = item.code;
    textWrap.appendChild(nm);
    textWrap.appendChild(sub);
    wrap.appendChild(textWrap);
    tdVendor.appendChild(wrap);
    tr.appendChild(tdVendor);

    const tdAmt = document.createElement('td');
    tdAmt.className = 'tabular';
    tdAmt.style.fontWeight = '600';
    tdAmt.textContent = money(item.amount);
    tr.appendChild(tdAmt);

    const tdPay = document.createElement('td');
    const paySpan = document.createElement('span');
    paySpan.style.fontWeight = '500';
    paySpan.textContent = item.payBy;
    tdPay.appendChild(paySpan);
    if (item.dueSoon) {
      const due = document.createElement('span');
      due.className = 'due-chip';
      due.textContent = item.dueSoon;
      tdPay.appendChild(due);
    }
    if (item.note) {
      const note = document.createElement('div');
      note.className = 'v-sub';
      note.style.color = '#15803D';
      note.textContent = item.note;
      tdPay.appendChild(note);
    }
    tr.appendChild(tdPay);

    const tdDots = document.createElement('td');
    const dots = document.createElement('span');
    dots.className = 'dots-3';
    item.dots.forEach((d) => {
      const dot = document.createElement('span');
      dot.className = d ? 'mdot' : 'mdot miss';
      dots.appendChild(dot);
    });
    tdDots.appendChild(dots);
    tr.appendChild(tdDots);

    const tdConf = document.createElement('td');
    const cw = document.createElement('span');
    cw.className = 'conf-wrap';
    const track = document.createElement('span');
    track.className = 'conf-track';
    const fill = document.createElement('span');
    fill.className = 'conf-fill';
    fill.style.width = item.conf + '%';
    fill.style.background = item.conf >= 95 ? '#15803D' : (item.conf >= 80 ? '#94A3B8' : '#CBD5E1');
    track.appendChild(fill);
    const pct = document.createElement('span');
    pct.className = 'tabular';
    pct.style.fontSize = '12px';
    pct.style.color = '#4B5563';
    pct.textContent = item.conf.toFixed(1) + '%';
    cw.appendChild(track);
    cw.appendChild(pct);
    tdConf.appendChild(cw);
    tr.appendChild(tdConf);

    const tdWhy = document.createElement('td');
    if (isIssue) {
      const wp = document.createElement('span');
      wp.className = 'warn-pill';
      wp.textContent = item.reason;
      tdWhy.appendChild(wp);
    } else {
      const rs = document.createElement('span');
      rs.style.color = '#4B5563';
      rs.textContent = item.reason;
      tdWhy.appendChild(rs);
    }
    tr.appendChild(tdWhy);
    return tr;
  }

  function updateBulk() {
    const selected = invoices.filter((i) => i.selected && i.group === 'held');
    const total = selected.reduce((sum, i) => sum + i.amount, 0);
    if (bulkTotal) bulkTotal.textContent = money(total);
    if (bulkMeta) bulkMeta.textContent = selected.length + ' selected · all 3-way matched';
    if (approveBtn) approveBtn.disabled = selected.length === 0;
    if (approveLabel) approveLabel.textContent = 'Approve ' + selected.length + ' invoice' + (selected.length === 1 ? '' : 's');
  }

  function renderQueue() {
    if (!tbody) return;
    while (tbody.firstChild) tbody.removeChild(tbody.firstChild);
    const q = query.toLowerCase();
    const visible = invoices.filter((i) => {
      if (activeFilter === 'approved') return false;
      if (window.location.hash === '#issues' && i.group !== 'issue') return false;
      return !q || (i.vendor + ' ' + i.code + ' ' + i.reason).toLowerCase().includes(q);
    });
    const issues = visible.filter((i) => i.group === 'issue');
    const held = visible.filter((i) => i.group === 'held');
    if (issues.length) {
      const gr = document.createElement('tr');
      gr.className = 'group-row';
      const td = document.createElement('td');
      td.colSpan = 7;
      td.textContent = 'ISSUES · ' + issues.length + ' need your decision';
      gr.appendChild(td);
      tbody.appendChild(gr);
      issues.forEach((item) => tbody.appendChild(renderRow(item)));
    }
    if (held.length) {
      const gr = document.createElement('tr');
      gr.className = 'group-row';
      const td1 = document.createElement('td');
      td1.colSpan = 6;
      td1.textContent = 'HELD BY RULES · ' + held.length + ' eligible for bulk approval';
      const td2 = document.createElement('td');
      td2.style.textAlign = 'right';
      const selAll = document.createElement('button');
      selAll.type = 'button';
      selAll.style.border = '0';
      selAll.style.background = 'transparent';
      selAll.style.color = '#2563EB';
      selAll.style.fontWeight = '600';
      selAll.style.cursor = 'pointer';
      selAll.style.fontSize = '11.5px';
      selAll.textContent = 'Select all eligible';
      selAll.addEventListener('click', () => {
        invoices.forEach((i) => { if (i.group === 'held') i.selected = true; });
        renderQueue();
      });
      td2.appendChild(selAll);
      gr.appendChild(td1);
      gr.appendChild(td2);
      tbody.appendChild(gr);
      held.forEach((item) => tbody.appendChild(renderRow(item)));
    }
    if (!issues.length && !held.length) {
      const empty = document.createElement('tr');
      const td = document.createElement('td');
      td.colSpan = 7;
      td.style.textAlign = 'center';
      td.style.padding = '24px';
      td.style.color = '#525B6B';
      td.textContent = 'All matched invoices in this view are approved automatically by rules.';
      empty.appendChild(td);
      tbody.appendChild(empty);
    }
    updateBulk();
  }

  document.querySelectorAll('[data-qf]').forEach((btn) => {
    btn.addEventListener('click', () => {
      activeFilter = btn.getAttribute('data-qf') || 'needs';
      document.querySelectorAll('[data-qf]').forEach((b) => {
        b.setAttribute('aria-pressed', String(b === btn));
      });
      renderQueue();
    });
  });

  const qSearch = document.getElementById('qSearch');
  if (qSearch) qSearch.addEventListener('input', (e) => { query = e.target.value; renderQueue(); });
  if (approveBtn) approveBtn.addEventListener('click', () => {
    const n = invoices.filter((i) => i.selected && i.group === 'held').length;
    invoices = invoices.filter((i) => !(i.selected && i.group === 'held'));
    showToast('Approved ' + n + ' invoice' + (n === 1 ? '' : 's') + '.');
    renderQueue();
  });
  const holdBtn = document.getElementById('holdBtn');
  if (holdBtn) holdBtn.addEventListener('click', () => showToast('Selected invoices placed on hold.'));
  const uploadBtn = document.getElementById('uploadBtn');
  if (uploadBtn) uploadBtn.addEventListener('click', () => showToast('Upload dialog preview.'));
  const exportBtn = document.getElementById('exportBtn');
  if (exportBtn) exportBtn.addEventListener('click', () => showToast('Exported queue CSV preview.'));

  window.addEventListener('hashchange', renderQueue);
  renderQueue();
})();
"##;

const ADMIN_JS: &str = r##"
(function () {
  'use strict';
  const $ = (id) => document.getElementById(id);
  const shell = $('app-shell');
  const railBtn = $('railToggleBtn');
  const railIcon = $('railToggleIcon');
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
    el.className = isError ? 'status-banner error' : 'status-banner';
    el.hidden = false;
  }

  if (railBtn && shell) {
    railBtn.addEventListener('click', () => {
      const open = shell.classList.toggle('sidebar-open');
      railBtn.setAttribute('aria-expanded', String(open));
      if (railIcon) {
        const path = railIcon.querySelector('path');
        if (path) path.setAttribute('d', open ? 'M15 6l-6 6 6 6' : 'M9 6l6 6-6 6');
      }
    });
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
    const navAdmin = $('nav-admin');
    const navVault = $('nav-vault');
    if (navAdmin) navAdmin.setAttribute('aria-current', target === 'vault' ? 'false' : 'page');
    if (navVault) navVault.setAttribute('aria-current', target === 'vault' ? 'page' : 'false');
  }

  document.querySelectorAll('[data-admin-tab]').forEach((btn) => {
    btn.addEventListener('click', () => {
      const tab = btn.getAttribute('data-admin-tab') || 'rbac';
      if (window.location.hash !== '#' + tab) window.history.replaceState(null, '', '#' + tab);
      switchTab(tab);
    });
  });

  function openVaultModal(presetKey, presetCategory) {
    const mount = $('modalMount');
    mount.hidden = false;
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
      pill.className = 'ok-pill';
      pill.textContent = item.status === 'rotated' ? 'Rotated' : 'Active';
      tdStatus.appendChild(pill);
      tr.appendChild(tdStatus);
      tr.appendChild(cell('v' + (item.version || 1), 'tabular mono'));
      const tdAct = document.createElement('td');
      const grp = document.createElement('div');
      grp.className = 'filter-group';
      const rotBtn = document.createElement('button');
      rotBtn.type = 'button';
      rotBtn.className = 'pill-btn';
      rotBtn.style.height = '28px';
      rotBtn.style.fontSize = '12px';
      rotBtn.textContent = 'Rotate';
      rotBtn.addEventListener('click', () => openVaultModal(item.key, item.category));
      const delBtn = document.createElement('button');
      delBtn.type = 'button';
      delBtn.className = 'pill-btn danger';
      delBtn.style.height = '28px';
      delBtn.style.fontSize = '12px';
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

/// Render the Skyline Glass Redirect landing page or Assay Queue Precision workspace.
#[must_use]
pub fn render_home_page(
    config: &AppConfig,
    member: Option<&AuthorizedMember>,
    authenticated_identity: Option<(&str, Option<&str>)>,
) -> String {
    let tenant_name = escape_html(&config.tenant_name);
    let tenant_id = escape_html(&config.tenant_id);

    match (member, authenticated_identity) {
        (Some(local), _) => {
            let role_badges = local
                .roles
                .iter()
                .map(|r| format!(r#"<span class="ok-pill">{}</span>"#, escape_html(r)))
                .collect::<Vec<_>>()
                .join(" ");
            let perm_badges = local
                .permissions
                .iter()
                .map(|p| format!(r#"<span class="neutral-pill mono">{}</span>"#, escape_html(p)))
                .collect::<Vec<_>>()
                .join(" ");
            let seg_blocks = (0..48)
                .map(|idx| {
                    let cls = if idx < 36 {
                        "seg-approved"
                    } else if idx < 45 {
                        "seg-held"
                    } else {
                        "seg-issue"
                    };
                    format!(r#"<span class="seg-block {cls}"></span>"#)
                })
                .collect::<Vec<_>>()
                .join("");
            let sidebar = render_sidebar(&tenant_name, "queue");
            let search_orb = sapphire_orb_svg(18, "srchOrb");
            let avatar = avatar_portrait_svg();
            let member_email = escape_html(local.email.as_deref().unwrap_or("unknown"));
            let member_sub = escape_html(&local.subject);
            format!(
                r##"<!DOCTYPE html>
<html lang="en">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1">
  <title>{tenant_name} Workspace — Assay Queue Precision</title>
  <style>{ASSAY_CSS}</style>
</head>
<body>
  <div class="app-shell" id="app-shell">
    {sidebar}
    <main class="main-col" id="main-content">
      <header class="top-header">
        <div>
          <h1 class="page-title">Invoice queue</h1>
          <p class="page-sub">{tenant_name} Workspace · {member_email} · Signed in via Foundation Auth</p>
        </div>
        <div class="header-actions">
          <a class="pill-btn" id="link-open-admin" href="/admin">Open Local Admin Panel</a>
          <button type="button" class="pill-btn" id="uploadBtn">
            <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M12 16V4M7.5 8.5L12 4l4.5 4.5M4 16v3a1 1 0 001 1h14a1 1 0 001-1v-3"/></svg>
            <span>Upload invoices</span>
          </button>
          <label class="search-pill">
            {search_orb}
            <input id="qSearch" type="search" placeholder="Search invoices or vendors">
            <span class="kbd-chip">/</span>
          </label>
          <button type="button" class="circle-icon" aria-label="Notifications">
            <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.6" aria-hidden="true"><path d="M18 8A6 6 0 006 8c0 7-3 9-3 9h18s-3-2-3-9"/><path d="M13.73 21a2 2 0 01-3.46 0"/></svg>
          </button>
          {avatar}
        </div>
      </header>

      <section class="card identity-strip" id="workspace-card">
        <div class="identity-meta">
          <span>Tenant: <strong class="mono">{tenant_id}</strong></span>
          <span>Subject: <strong class="mono">{member_sub}</strong></span>
          <span class="pill-list">{role_badges}</span>
          <span class="pill-list">{perm_badges}</span>
        </div>
        <div class="filter-group">
          <a class="pill-btn" id="link-tenant-data" href="/api/tenant/data" style="height:30px;font-size:12px">View Workspace JSON</a>
          <form method="post" action="/logout" id="logout-form" style="margin:0"><button type="submit" class="pill-btn" id="btn-logout" style="height:30px;font-size:12px">Sign out</button></form>
        </div>
      </section>

      <section class="summary-grid">
        <div class="card summary-card">
          <div class="sum-top">
            <span>Today · Invoices in</span>
            <span>Auto-approves when 95%+ · 3-way match · under $25k</span>
          </div>
          <div class="sum-metric-row">
            <span class="big-num">48 invoices</span>
            <span class="muted-amt">$612,480.00</span>
          </div>
          <div class="seg-bar" role="img" aria-label="36 approved, 9 held, 3 issues">{seg_blocks}</div>
          <div class="legend-row">
            <span class="legend-item"><span class="leg-sq" style="background:var(--mint)"></span>36 approved by rules $423,540.00</span>
            <span class="legend-item"><span class="leg-sq" style="background:var(--slate-seg)"></span>9 held by rules $143,253.00</span>
            <span class="legend-item"><span class="leg-sq" style="background:var(--amber)"></span>3 issues $45,687.00</span>
          </div>
        </div>
        <div class="card summary-card">
          <div class="sum-top">
            <span>Early-pay · This week</span>
            <span>3 discounts expire</span>
          </div>
          <div class="sum-metric-row"><span class="big-num">$1,518.34</span></div>
          <div class="mini-timeline">
            <div class="tl-point"><div class="tl-dot neutral"></div>Today</div>
            <div class="tl-point"><span class="tl-amt">$178</span><div class="tl-dot"></div>Oct 10<br>Buckeye</div>
            <div class="tl-point"><span class="tl-amt">$792</span><div class="tl-dot"></div>Oct 13<br>Keystone</div>
            <div class="tl-point"><span class="tl-amt">$548</span><div class="tl-dot"></div>Oct 15<br>Penn</div>
          </div>
        </div>
      </section>

      <section class="card">
        <div class="table-toolbar">
          <div class="filter-group" role="group" aria-label="Filter invoices">
            <button type="button" class="filter-chip" data-qf="needs" aria-pressed="true">Needs you <span class="filter-count">12</span></button>
            <button type="button" class="filter-chip" data-qf="approved" aria-pressed="false">Approved by rules <span class="filter-count">36</span></button>
            <button type="button" class="filter-chip" data-qf="all" aria-pressed="false">All <span class="filter-count">48</span></button>
          </div>
          <div class="filter-group">
            <button type="button" class="pill-btn" style="height:32px">Sort: pay-by date</button>
            <button type="button" class="pill-btn" style="height:32px" id="exportBtn">Export</button>
          </div>
        </div>
        <div class="table-wrap">
          <table>
            <thead>
              <tr>
                <th style="width:40px"></th>
                <th>VENDOR</th>
                <th>AMOUNT</th>
                <th>PAY BY</th>
                <th>INV PO RCV</th>
                <th>CONFIDENCE</th>
                <th>WHY IT WAITS</th>
              </tr>
            </thead>
            <tbody id="queue-tbody"></tbody>
          </table>
        </div>
      </section>

      <div class="bulk-bar">
        <div class="bulk-left">
          <span class="bulk-total" id="bulk-total">$73,377.45</span>
          <span class="bulk-meta" id="bulk-meta">4 selected · all 3-way matched</span>
        </div>
        <div class="bulk-actions">
          <button type="button" class="btn-hold" id="holdBtn"><span>Hold</span><span class="key-tag">H</span></button>
          <button type="button" class="btn-cobalt" id="approveBtn">
            <span id="approveBtnLabel">Approve 4 invoices</span>
            <span class="key-tag">A</span>
          </button>
        </div>
      </div>
    </main>
  </div>
  <div id="toast" class="toast" role="status" aria-live="polite" hidden></div>
  <script>{WORKSPACE_JS}</script>
</body>
</html>"##
            )
        }
        (None, Some((subject, email))) => {
            let sub = escape_html(subject);
            let em = escape_html(email.unwrap_or("none"));
            let card = format!(
                r##"<section class="sky-card" id="no-local-access-card">
  <div class="sky-icon-tile" aria-hidden="true">
    <svg width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round"><path d="M12 22s8-4 8-10V5l-8-3-8 3v7c0 6 8 10 8 10z"/><path d="M12 8v4M12 16h.01"/></svg>
  </div>
  <h1 class="sky-title">Local access required</h1>
  <p class="sky-sub">Foundation Auth verified your identity, but {tenant_name} has not assigned a local role to this account. Global roles never grant local access.</p>
  <div class="sky-meta-box">
    <div><div class="sky-meta-label">Subject</div><div class="sky-meta-val">{sub}</div></div>
    <div><div class="sky-meta-label">Email</div><div class="sky-meta-val">{em}</div></div>
  </div>
  <form method="post" action="/logout" id="logout-form" style="margin:0">
    <button type="submit" class="sky-cta" id="btn-logout">Sign out</button>
  </form>
</section>"##
            );
            render_skyline_page(&tenant_name, card)
        }
        (None, None) => {
            let passkey_icon = passkey_svg(15);
            let card = format!(
                r##"<section class="sky-card" id="signin-redirect-card">
  <div class="sky-icon-tile" aria-hidden="true">
    <svg width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round">
      <path d="M15 4h3a2 2 0 012 2v12a2 2 0 01-2 2h-3"/>
      <path d="M10 17l5-5-5-5"/>
      <path d="M15 12H4"/>
    </svg>
  </div>
  <h1 class="sky-title">Sign in to {tenant_name}</h1>
  <p class="sky-sub">Redirect through Foundation Auth to open your invoices, team queue, and local admin controls.</p>
  <div class="sky-tenant-pill"><span class="sky-dot"></span><span>{tenant_id} · OIDC + PKCE</span></div>
  <a class="sky-cta" id="btn-signin-redirect" href="/login/start">
    {passkey_icon}
    <span>Continue with Foundation Auth</span>
  </a>
  <div class="sky-divider">Secured by Foundation Auth</div>
  <div class="sky-caps">
    <div class="sky-cap">
      <svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.7" aria-hidden="true"><path d="M12 10a2 2 0 00-2 2c0 1-.1 2.5-.26 4"/><path d="M14 13.1c0 2.4 0 6.4-1 8.9"/><path d="M9 6.8a6 6 0 019 5.2v2"/></svg>
      <span>Passkeys Ready</span>
    </div>
    <div class="sky-cap">
      <svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.7" aria-hidden="true"><path d="M16 21v-2a4 4 0 00-4-4H6a4 4 0 00-4 4v2"/><circle cx="9" cy="7" r="4"/><path d="M19 8v6M22 11h-6"/></svg>
      <span>Invite-Only</span>
    </div>
    <div class="sky-cap">
      <svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.7" aria-hidden="true"><rect x="4" y="11" width="16" height="10" rx="2"/><path d="M8 11V7a4 4 0 018 0v4"/></svg>
      <span>Isolated Vault</span>
    </div>
  </div>
  <a class="sky-foot-link" id="link-admin-preview" href="/admin">Local Admin Panel</a>
</section>"##
            );
            render_skyline_page(&tenant_name, card)
        }
    }
}

/// Render the Assay Queue Precision Local Admin Panel and isolated App Vault page.
#[must_use]
pub fn render_admin_page(config: &AppConfig) -> String {
    let tenant_name = escape_html(&config.tenant_name);
    let tenant_id = escape_html(&config.tenant_id);
    let sidebar = render_sidebar(&tenant_name, "admin");
    format!(
        r##"<!DOCTYPE html>
<html lang="en">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1">
  <title>{tenant_name} — Local Admin Panel &amp; Isolated Vault</title>
  <style>{ASSAY_CSS}</style>
</head>
<body>
  <div class="app-shell" id="app-shell">
    {sidebar}
    <main class="main-col" id="admin-main">
      <header class="top-header">
        <div>
          <h1 class="page-title">Local Admin Panel &amp; Isolated Vault</h1>
          <p class="page-sub">App-local RBAC policies and separate Durable Object vault for {tenant_name} (<span class="mono">{tenant_id}</span>).</p>
        </div>
        <div class="header-actions">
          <div class="filter-group" role="tablist" aria-label="Local admin sections">
            <button type="button" class="filter-chip" role="tab" data-admin-tab="rbac" aria-selected="true" aria-pressed="true">Roles &amp; Members</button>
            <button type="button" class="filter-chip" role="tab" data-admin-tab="resources" aria-selected="false" aria-pressed="false">Resources</button>
            <button type="button" class="filter-chip" role="tab" data-admin-tab="vault" aria-selected="false" aria-pressed="false">App Vault</button>
          </div>
          <button type="button" class="btn-cobalt" style="height:36px" id="addVaultBtn">+ Add secret</button>
        </div>
      </header>

      <div id="admin-status" class="status-banner" hidden></div>

      <div id="panel-rbac" role="tabpanel" style="display:flex;flex-direction:column;gap:16px">
        <section class="card" id="roles-section">
          <div class="table-toolbar">
            <div>
              <strong>Local Application Roles (separate from Foundation Auth)</strong>
              <div class="v-sub">Global Foundation Auth roles never grant local permissions in {tenant_name}.</div>
            </div>
            <span class="ok-pill">Isolated RBAC</span>
          </div>
          <form id="form-role" class="form-grid">
            <input class="field-input" id="role-id" name="id" placeholder="role id (e.g. analyst)" required>
            <input class="field-input" id="role-name" name="name" placeholder="Role name" required>
            <input class="field-input" id="role-perms" name="permissions" placeholder="workspace:read,resources:read" required>
            <button type="submit" class="btn-cobalt" id="btn-save-role">Save role</button>
          </form>
          <div class="table-wrap">
            <table id="roles-table"><thead><tr><th>ID</th><th>Name</th><th>Permissions</th></tr></thead><tbody></tbody></table>
          </div>
        </section>

        <section class="card" id="members-section">
          <div class="table-toolbar"><strong>Local Members</strong></div>
          <form id="form-member" class="form-grid">
            <input class="field-input" id="member-email" name="email" placeholder="member@tenant.test">
            <input class="field-input" id="member-subject" name="subject" placeholder="subject (optional)">
            <input class="field-input" id="member-roles" name="roles" placeholder="viewer" required>
            <button type="submit" class="btn-cobalt" id="btn-save-member">Save member</button>
          </form>
          <div class="table-wrap">
            <table id="members-table"><thead><tr><th>ID</th><th>Identity</th><th>Roles</th><th>Status</th></tr></thead><tbody></tbody></table>
          </div>
        </section>
      </div>

      <div id="panel-resources" role="tabpanel" hidden>
        <section class="card" id="resources-section">
          <div class="table-toolbar"><strong>Local Resources</strong></div>
          <form id="form-resource" class="form-grid">
            <input class="field-input" id="resource-id" name="id" placeholder="res-budget" required>
            <input class="field-input" id="resource-name" name="name" placeholder="Resource title" required>
            <input class="field-input" id="resource-kind" name="kind" placeholder="document" required>
            <input class="field-input" id="resource-perm" name="required_permission" placeholder="workspace:read" required>
            <button type="submit" class="btn-cobalt" id="btn-save-resource">Save resource</button>
          </form>
          <div class="table-wrap">
            <table id="resources-table"><thead><tr><th>ID</th><th>Name</th><th>Kind</th><th>Permission</th><th>Classification</th></tr></thead><tbody></tbody></table>
          </div>
        </section>
      </div>

      <div id="panel-vault" role="tabpanel" hidden>
        <section class="card" id="vault-section">
          <div class="table-toolbar">
            <div>
              <strong>{APP_VAULT_DISPLAY_NAME}</strong>
              <div class="v-sub">Separate Worker-scoped APP_VAULT Durable Object isolated from the Auth Core security zone.</div>
            </div>
            <div class="filter-group">
              <span class="ok-pill">Write-only</span>
              <button type="button" class="pill-btn" style="height:30px;font-size:12px" id="addVaultInlineBtn">New secret</button>
            </div>
          </div>
          <div class="table-wrap">
            <table id="vault-table">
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
  </div>

  <div class="modal-backdrop" id="modalMount" hidden>
    <div class="modal-dialog" role="dialog" aria-modal="true" aria-labelledby="modal-title">
      <div class="modal-head">
        <strong id="modal-title">Add app vault secret</strong>
        <button type="button" class="pill-btn" style="height:28px" id="closeMBtn">Close</button>
      </div>
      <form id="vault-form">
        <div class="modal-body">
          <div>
            <label for="vault-key" style="display:block;font-size:12.5px;font-weight:600;margin-bottom:5px">Key name</label>
            <input id="vault-key" class="field-input mono" required placeholder="ERP_LEDGER_API_KEY">
          </div>
          <div>
            <label for="vault-category" style="display:block;font-size:12.5px;font-weight:600;margin-bottom:5px">Category</label>
            <select id="vault-category" class="field-input">
              <option value="API Key">API Key</option>
              <option value="Webhook">Webhook</option>
              <option value="Identity">Identity</option>
              <option value="Database">Database</option>
            </select>
          </div>
          <div>
            <label for="vault-value" style="display:block;font-size:12.5px;font-weight:600;margin-bottom:5px">Write-only secret</label>
            <input id="vault-value" class="field-input mono" type="password" required autocomplete="new-password" placeholder="Paste secret value">
          </div>
          <div style="font-size:12px;color:#525B6B;background:#F4F6F9;padding:10px;border-radius:8px">
            Encrypted with ChaCha20-Poly1305 and stored write-only inside <span class="mono">{APP_VAULT_DISPLAY_NAME}</span>. Raw values are never returned.
          </div>
        </div>
        <div class="modal-foot">
          <button type="button" class="pill-btn" id="cancelMBtn">Cancel</button>
          <button type="submit" class="btn-cobalt" style="height:34px">Save secret</button>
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
