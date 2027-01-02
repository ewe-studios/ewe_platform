//! HTML templates for TenantApp One using Quiet Precision Paper tokens.

use crate::config::AppConfig;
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
  background: var(--accent-teal);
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
  margin: 0 0 12px;
  font-size: 16px;
  font-weight: 600;
}
.muted { color: var(--ink-secondary); margin: 0 0 16px; }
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
  font-size: 13px;
  font-weight: 500;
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
.input {
  width: 100%;
  height: 36px;
  padding: 0 10px;
  border: 1px solid var(--border-control);
  border-radius: 7px;
  font-size: 13px;
  font-family: inherit;
  color: var(--ink-primary);
  background: var(--surface-pure);
}
.status { padding: 10px 12px; border-radius: 8px; font-size: 13px; background: var(--badge-bg); color: var(--badge-fg); }
.status.error { background: var(--error-bg); color: var(--error-fg); }
[hidden] { display: none !important; }
"#;

/// Render the landing and workspace page for TenantApp One.
#[must_use]
pub fn render_home_page(
    config: &AppConfig,
    member: Option<&AuthorizedMember>,
    authenticated_identity: Option<(&str, Option<&str>)>,
) -> String {
    let tenant_name = escape_html(&config.tenant_name);
    let tenant_id = escape_html(&config.tenant_id);
    let issuer_url = escape_html(&config.issuer_url);
    let client_id = escape_html(&config.client_id);

    let body = match (member, authenticated_identity) {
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
  <p class="muted">Authenticated through Auth Core full-page redirect. Local access is evaluated by {tenant_name}.</p>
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
            r#"<section class="card" id="signin-redirect-card">
  <h1>{tenant_name}</h1>
  <p class="muted">Independent tenant product demonstrating full-page OpenID Connect (OIDC) redirect with Proof Key for Code Exchange (PKCE). Local roles and resources stay isolated inside {tenant_name}.</p>
  <div class="meta-grid">
    <div class="meta-item"><div class="meta-label">Auth mode</div><div class="meta-value">Full-page OIDC redirect</div></div>
    <div class="meta-item"><div class="meta-label">Tenant ID</div><div class="meta-value">{tenant_id}</div></div>
    <div class="meta-item"><div class="meta-label">Client ID</div><div class="meta-value">{client_id}</div></div>
    <div class="meta-item"><div class="meta-label">Auth Core issuer</div><div class="meta-value">{issuer_url}</div></div>
  </div>
  <div class="btn-row" style="margin-top:20px">
    <a class="btn-auth" id="btn-signin-redirect" href="/login">Continue to Hosted Sign-In</a>
    <a class="btn-secondary" id="link-admin-preview" href="/admin">Local Admin Panel</a>
  </div>
</section>"#
        ),
    };

    format!(
        r#"<!DOCTYPE html>
<html lang="en">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1">
  <title>{tenant_name} — Full-Page OIDC Redirect</title>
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
    {body}
  </main>
</body>
</html>"#
    )
}

/// Render the local Admin Panel HTML page for TenantApp One.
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
        <input class="input" id="resource-kind" name="kind" placeholder="document" required>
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
