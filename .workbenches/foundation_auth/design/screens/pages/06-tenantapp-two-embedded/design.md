# `tenantapp-two` — Embedded Sign-In Showcase

This standalone prototype showcases three high-craft brand worlds for `tenantapp-two` inspired by the owner reference images.

- **Versa Obsidian:** [embed-ref-versa.jpg](../../../references/embed-ref-versa.jpg)
- **Havenly Coastal:** [embed-ref-havenly.jpg](../../../references/embed-ref-havenly.jpg)
- **Bloomly Studio:** [embed-ref-bloomly.jpg](../../../references/embed-ref-bloomly.jpg)

![Versa Reference](../../../references/embed-ref-versa.jpg)
![Havenly Reference](../../../references/embed-ref-havenly.jpg)
![Bloomly Reference](../../../references/embed-ref-bloomly.jpg)

## Glossary

- **Embedding strategy:** How a product hosts Foundation Auth (`Inline Component`, `Hosted Popup`, or `Sandboxed Iframe`).
- **Scalable Vector Graphics (SVG):** Vector scenes and icons rendered inline with zero external asset requests.
- **Transport Layer Security (TLS):** Encryption that protects sign-in traffic between browser and server.

## Three Brand Worlds

| Brand World | Visual Direction | Palette | Key Offline Craft |
| --- | --- | --- | --- |
| **Versa Obsidian** | Deep obsidian showcase paired with pure-white right sign-in pane. | `#0B0F14`, `#10B981`, `#E9D28A`, `#0F1117` | Radial emerald glow, serif display stack, KPI strip, and 12-month emerald bar chart. |
| **Havenly Coastal** | Serene editorial split-card layout with alpine twilight architecture. | `#1B3B48`, `#CBE6DE`, `#FFFFFF`, `#14453D` | Layered SVG mountain, lake, and illuminated pavilion scene with rounded-24px white card. |
| **Bloomly Studio** | Warm cream and blush studio frame with floating elevated white card. | `#FAF5F0`, `#FFFFFF`, `#6D4CD4`, `#A78BFA` | Clean layered geometric SVG desk, arched window, and iris-lavender accents (zero emoji). |

## Locked Policy Rules

- `Passkeys` stay enabled by default across all three brand worlds.
- Top bar toggle switches tenant policy preview between `Passkeys only` and `Passkeys + Password + Google`.
- Registration stays invite only with no public sign-up button (`Need access? Ask your workspace admin for an invite.`).
- Embedded panel includes live `Inline Component`, `Hosted Popup`, and `Sandboxed Iframe` strategy tabs.
- Completing sign-in opens the authenticated `Workspace` and the app-local `Local Admin & Vault` view with its separate Worker-scoped `foundation_secrets` vault.

## Craft and Accessibility Rules

- Button and text colors meet `>= 4.5:1` contrast (Bloomly uses `#6D4CD4` at `5.75:1` instead of `#8B6CE8` for white button text).
- Zero emoji characters, zero external fonts or Content Delivery Network (CDN) links, and zero uppercase eyebrow kickers above headings appear.
- Interactive controls use `2px` focus-visible outlines with `2px` offset.

## Direction contract

- **THESIS.** `tenantapp-two` locks **Versa Obsidian**, pairing a dark financial showcase with a crisp embedded sign-in pane. It refuses generic gray split-screens and public sign-up detours outside the product shell.
- **OWN-WORLD.** The left showcase uses obsidian `#0B0F14` with radial emerald glow `#10B981`, gold rating accents `#E9D28A`, and a serif display heading. The right pane stays pure white `#FFFFFF` with `#0F1117` primary controls and `Inline Component`, `Hosted Popup`, and `Sandboxed Iframe` embed tabs.
- **STORY.** A treasury user reads portfolio scale (`$2.4B` tracked, `98k` users, `4.9` rating) before entering the app. The user trusts that `Passkeys` and embedded Foundation Auth flows open the Versa workspace and isolated `versa-finance-vault`. The user selects an embedding mode, authenticates with passkeys, and manages allocations or local Role-Based Access Control (RBAC) roles.
- **FIRST VIEWPORT.** A full-height split layout pairs the `#0B0F14` Versa showcase on the left with the `#FFFFFF` sign-in pane on the right. Left shows the `Versa` mark, `Your money, fully in view.` headline, three Key Performance Indicator (KPI) tiles, and a 12-month chart. Right centers `Welcome back`, the three embed strategy tabs, the email input, and the `#0F1117` passkey primary button.
- **FORM.** **Versa Obsidian** is locked from the owner-inspired showcase ([embed-ref-versa.jpg](../../../references/embed-ref-versa.jpg)), superseding the Surface C roll (`surface-operate-r0-ccb78d3392a4`).
- **FINISH.** Unreviewed and undocumented work stays unfinished. The build ends only with the finish review, a passing verdict, `DESIGN.md`, and provenance for every shipping raster.

## Interactive Prototype

Open [prototype.html](./prototype.html) directly in any browser with no network connection required.
