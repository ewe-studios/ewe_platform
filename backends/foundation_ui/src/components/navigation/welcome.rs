//! Reusable document builders and GPUI Kit introduction model for `Welcome`.

use alloc::{
    borrow::ToOwned,
    format,
    string::String,
    vec,
    vec::Vec,
};

use foundation_ui_traits::{
    drawing::{Drawing, DrawingCommand, DrawingFit, DrawingMark},
    Html, HtmlText,
};

use super::Welcome;
use crate::components::Button;

/// Destination metadata for one link inside a `Welcome` document.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct WelcomeLinkSpec {
    /// Stable node identifier.
    pub id: &'static str,
    /// Visible link label.
    pub label: &'static str,
    /// Declared link destination.
    pub href: &'static str,
}

/// All named language, badge, and documentation links in the introduction.
pub const WELCOME_LINKS: &[WelcomeLinkSpec] = &[
    WelcomeLinkSpec {
        id: "welcome-link-english",
        label: "English",
        href: "./README.md",
    },
    WelcomeLinkSpec {
        id: "welcome-link-zh",
        label: "简体中文",
        href: "./README.zh-CN.md",
    },
    WelcomeLinkSpec {
        id: "welcome-badge-build",
        label: "Build Status",
        href: "https://github.com/longbridge/gpui-kit/actions/workflows/ci.yml",
    },
    WelcomeLinkSpec {
        id: "welcome-badge-docs",
        label: "Docs",
        href: "https://docs.rs/gpui-kit/",
    },
    WelcomeLinkSpec {
        id: "welcome-badge-crates",
        label: "Crates.io",
        href: "https://crates.io/crates/gpui-kit",
    },
    WelcomeLinkSpec {
        id: "welcome-link-documentation",
        label: "Documentation",
        href: "https://gpui-kit.com",
    },
    WelcomeLinkSpec {
        id: "welcome-link-recipe",
        label: "executable application recipe",
        href: "./docs/recipe.md",
    },
    WelcomeLinkSpec {
        id: "welcome-link-shadcn",
        label: "shadcn",
        href: "https://ui.shadcn.com",
    },
];

/// Ordered entries for the Features list in the introduction.
pub const WELCOME_FEATURES: &[(&str, &str, &str)] = &[
    (
        "welcome-feature-1",
        "75+ Components and Primitives",
        "Forms, navigation, overlays, data display, editing, feedback, and layout, with polished interactions and productive defaults.",
    ),
    (
        "welcome-feature-2",
        "Production Ready",
        "Used to build Longbridge Pro from day one and continuously refined in a publicly shipped commercial desktop application.",
    ),
    (
        "welcome-feature-3",
        "WebAssembly",
        "Run applications and the same component showcases on the web with wasm32-unknown-unknown.",
    ),
    (
        "welcome-feature-4",
        "Accessibility",
        "AccessKit roles, names, states, relationships, and actions are built into the interaction layer and covered by tests.",
    ),
    (
        "welcome-feature-5",
        "UI Integration Testing",
        "Render real components in headless windows, drive pointer and keyboard input, and assert state, focus, layout, and accessibility.",
    ),
    (
        "welcome-feature-6",
        "Native Feel",
        "Modern controls inspired by macOS and Windows, backed by semantic themes and multiple sizes.",
    ),
    (
        "welcome-feature-7",
        "120 FPS",
        "GPU-accelerated interfaces that remain smooth under load.",
    ),
    (
        "welcome-feature-8",
        "Data Tables",
        "Virtual scrolling, fixed and resizable columns, sorting, and cell selection across hundreds of thousands of rows.",
    ),
    (
        "welcome-feature-9",
        "Virtual Lists",
        "Render only the visible range, including lists whose items have different sizes.",
    ),
    (
        "welcome-feature-10",
        "Code Editor",
        "Stable performance at 200K lines with Tree-sitter highlighting and LSP diagnostics, completion, and hover.",
    ),
    (
        "welcome-feature-11",
        "Dock Layout",
        "Flexible panels, split containers, draggable tabs, and nested layouts.",
    ),
    (
        "welcome-feature-12",
        "Rich Content",
        "Select and render Markdown and HTML with inline formatting, tables, code blocks, and links.",
    ),
    (
        "welcome-feature-13",
        "Design Freedom",
        "Build directly on gpui-base when you need unstyled primitives and complete control over visual design.",
    ),
    (
        "welcome-feature-14",
        "JavaScript Extensions",
        "Add gpui-shell for sandboxed plugins and scripted applications, with every capability granted explicitly.",
    ),
    (
        "welcome-feature-15",
        "Cross Platform",
        "Ship one Rust codebase to macOS, Windows, and Linux.",
    ),
];

/// Ordered layer comparison rows for Framework Architecture.
pub const WELCOME_LAYER_COLUMNS: [&str; 3] = ["gpui-component", "gpui-base", "gpui-shell"];

/// Rows of the layer comparison table.
pub const WELCOME_LAYER_ROWS: &[[&str; 3]] = &[
    [
        "Complete, styled components",
        "Unstyled behavior and infrastructure",
        "JavaScript runtime hosted by Rust",
    ],
    [
        "Productive defaults with theming",
        "Full control over structure and visual design",
        "Capabilities granted one at a time",
    ],
    [
        "Best for building applications",
        "Best for building design systems",
        "Best for plugins and scripted applications",
    ],
];

/// Ecosystem comparison rows.
pub const WELCOME_ECOSYSTEM_ROWS: &[[&str; 2]] = &[
    ["GPUI", "HTML + Tailwind CSS"],
    ["gpui-base", "Base UI"],
    ["gpui-component", "shadcn's styled component layer"],
];

fn text_node(
    id: impl Into<HtmlText>,
    class: impl Into<HtmlText>,
    text: impl Into<HtmlText>,
) -> Html {
    let mut node = Html::view_element(
        "Text",
        vec![
            ("id".into(), id.into()),
            ("class".into(), class.into()),
        ],
        false,
    );
    node.children.push(Html {
        text: Some(text.into()),
        ..Html::new()
    });
    node
}

fn stack(
    id: impl Into<HtmlText>,
    class: impl Into<HtmlText>,
    axis: Option<&'static str>,
    children: Vec<Html>,
) -> Html {
    let mut attrs = vec![
        ("id".into(), id.into()),
        ("class".into(), class.into()),
    ];
    if let Some(axis) = axis {
        attrs.push(("axis".into(), axis.into()));
    }
    let mut node = Html::view_element("Stack", attrs, false);
    node.children = children;
    node
}

fn brand_logo(id: &str) -> Html {
    let outer_g = DrawingMark {
        name: "brand-g-outer".into(),
        color: 0x1717_17FF,
        stroke_width: 0.0,
        commands: vec![
            DrawingCommand::Move([0.15, 0.10]),
            DrawingCommand::Line([0.85, 0.10]),
            DrawingCommand::Line([0.85, 0.28]),
            DrawingCommand::Line([0.33, 0.28]),
            DrawingCommand::Line([0.33, 0.72]),
            DrawingCommand::Line([0.67, 0.72]),
            DrawingCommand::Line([0.67, 0.56]),
            DrawingCommand::Line([0.85, 0.56]),
            DrawingCommand::Line([0.85, 0.90]),
            DrawingCommand::Line([0.15, 0.90]),
            DrawingCommand::Close,
        ],
    };
    let inner_blue = DrawingMark {
        name: "brand-g-accent".into(),
        color: 0x3881_F8FF,
        stroke_width: 0.0,
        commands: vec![
            DrawingCommand::Move([0.52, 0.42]),
            DrawingCommand::Line([0.85, 0.42]),
            DrawingCommand::Line([0.85, 0.62]),
            DrawingCommand::Line([0.52, 0.62]),
            DrawingCommand::Close,
        ],
    };
    let drawing = Drawing {
        fit: DrawingFit::Contain,
        marks: vec![outer_g, inner_blue],
    };
    Html::view_element(
        "DrawingSurface",
        vec![
            ("id".into(), id.to_owned().into()),
            ("width".into(), "88".into()),
            ("height".into(), "88".into()),
            ("class".into(), "kit-welcome-logo".into()),
            ("drawing".into(), drawing.to_attribute().into()),
        ],
        false,
    )
}

fn link_button(spec: &WelcomeLinkSpec, action: &str, attach_state: bool, class: &str) -> Html {
    let mut btn = Button::new(spec.id, spec.label, action.to_owned())
        .with_value(spec.href)
        .with_utility_classes(class.to_owned());
    if attach_state {
        btn = btn.with_action_state();
    }
    btn.render(true)
}

fn badge_pill(
    spec: &WelcomeLinkSpec,
    left: &str,
    right: &str,
    right_class: &str,
    action: &str,
    attach_state: bool,
) -> Html {
    let face = stack(
        format!("{}-face", spec.id),
        "kit-welcome-badge-face",
        Some("horizontal"),
        vec![
            text_node(format!("{}-left", spec.id), "kit-welcome-badge-left", left.to_owned()),
            text_node(
                format!("{}-right", spec.id),
                format!("kit-welcome-badge-right {right_class}"),
                right.to_owned(),
            ),
        ],
    );
    let mut btn = Button::new(spec.id, spec.label, action.to_owned())
        .with_value(spec.href)
        .with_utility_classes("kit-welcome-badge");
    if attach_state {
        btn = btn.with_action_state();
    }
    btn.render_with_content(face, true)
}

fn code_block(id: &str, lines: &[(&str, &str)], mono_class: &str) -> Html {
    let tag = stack(
        format!("{id}-tag-row"),
        "kit-welcome-code-tag-row",
        Some("horizontal"),
        vec![text_node(format!("{id}-tag"), "kit-welcome-code-tag", "text")],
    );
    let rows = lines
        .iter()
        .enumerate()
        .map(|(idx, &(line_id, content))| {
            text_node(
                if line_id.is_empty() {
                    format!("{id}-line-{idx}")
                } else {
                    line_id.to_owned()
                },
                mono_class.to_owned(),
                content.to_owned(),
            )
        })
        .collect::<Vec<_>>();
    let mut children = Vec::with_capacity(rows.len() + 1);
    children.push(tag);
    children.extend(rows);
    stack(id.to_owned(), "kit-welcome-code-block", None, children)
}

fn table_block(
    id: &str,
    headers: &[(&str, &str, &str)],
    rows: &[Vec<(String, &str, &str)>],
) -> Html {
    let header_cells = headers
        .iter()
        .map(|&(cell_id, class, label)| {
            stack(
                format!("{cell_id}-wrap"),
                format!("kit-welcome-th-cell {class}"),
                None,
                vec![text_node(cell_id.to_owned(), "kit-welcome-th-text", label.to_owned())],
            )
        })
        .collect::<Vec<_>>();
    let header_row = stack(
        format!("{id}-header"),
        "kit-welcome-tr kit-welcome-thead",
        Some("horizontal"),
        header_cells,
    );
    let mut all_rows = Vec::with_capacity(rows.len() + 1);
    all_rows.push(header_row);
    for (r_idx, row) in rows.iter().enumerate() {
        let cells = row
            .iter()
            .map(|(cell_id, class, label)| {
                stack(
                    format!("{cell_id}-wrap"),
                    format!("kit-welcome-td-cell {class}"),
                    None,
                    vec![text_node(
                        cell_id.clone(),
                        "kit-welcome-td-text",
                        (*label).to_owned(),
                    )],
                )
            })
            .collect::<Vec<_>>();
        all_rows.push(stack(
            format!("{id}-row-{r_idx}"),
            "kit-welcome-tr",
            Some("horizontal"),
            cells,
        ));
    }
    stack(id.to_owned(), "kit-welcome-table", None, all_rows)
}

fn render_intro_header(link_action: &str, attach_state: bool) -> Vec<Html> {
    let brand = stack(
        "welcome-brand",
        "kit-welcome-brand",
        None,
        vec![
            brand_logo("welcome-brand-logo"),
            text_node("welcome-brand-title", "kit-welcome-brand-title", "GPUI Kit"),
        ],
    );
    let languages = stack(
        "welcome-languages",
        "kit-welcome-languages",
        Some("horizontal"),
        vec![
            link_button(&WELCOME_LINKS[0], link_action, attach_state, "kit-welcome-link"),
            text_node("welcome-languages-sep", "kit-welcome-sep", "|"),
            link_button(&WELCOME_LINKS[1], link_action, attach_state, "kit-welcome-link"),
        ],
    );
    let badges = stack(
        "welcome-badges",
        "kit-welcome-badges",
        Some("horizontal"),
        vec![
            badge_pill(
                &WELCOME_LINKS[2],
                "CI",
                "passing",
                "kit-welcome-badge-green",
                link_action,
                attach_state,
            ),
            badge_pill(
                &WELCOME_LINKS[3],
                "docs",
                "passing",
                "kit-welcome-badge-green",
                link_action,
                attach_state,
            ),
            badge_pill(
                &WELCOME_LINKS[4],
                "crates.io",
                "v1.0.0",
                "kit-welcome-badge-blue",
                link_action,
                attach_state,
            ),
        ],
    );
    let lead = text_node(
        "welcome-lead",
        "kit-welcome-prose",
        "Build fantastic, high-performance desktop apps with Rust and GPUI.",
    );
    let summary = text_node(
        "welcome-summary",
        "kit-welcome-prose",
        "GPUI Kit is a comprehensive Rust desktop application framework. It combines a production-ready UI system with application-grade data, layout, and editing capabilities, all built on a reusable foundation of behavior, state, and infrastructure. GPUI Kit ships 75+ documented components and primitives, WebAssembly support, AccessKit accessibility, UI integration testing, and an optional JavaScript extension runtime.",
    );
    let docs_row = stack(
        "welcome-docs-row",
        "kit-welcome-inline-row",
        Some("horizontal"),
        vec![
            text_node("welcome-docs-prefix", "kit-welcome-prose", "Documentation: "),
            link_button(
                &WELCOME_LINKS[5],
                link_action,
                attach_state,
                "kit-welcome-link",
            ),
        ],
    );
    vec![brand, languages, badges, lead, summary, docs_row]
}

fn render_deps_and_features(link_action: &str, attach_state: bool) -> Vec<Html> {
    let deps_block = code_block(
        "welcome-deps-block",
        &[
            (
                "welcome-dep-kit",
                "gpui-kit            The one crate applications depend on",
            ),
            (
                "welcome-dep-base",
                "├── gpui-base       Unstyled behavior, state, and infrastructure",
            ),
            (
                "welcome-dep-component",
                "└── gpui-component  GPUI Component: the complete styled UI system",
            ),
        ],
        "kit-welcome-code-line",
    );
    let deps_note = text_node(
        "welcome-deps-note",
        "kit-welcome-prose",
        "gpui-kit pins the matching GPUI release and re-exports GPUI, base, component, and assets, so a Rust application lists a single dependency. JavaScript extension hosts add gpui-shell separately; its default components feature supplies the styled catalog.",
    );
    let recipe_row = stack(
        "welcome-recipe-row",
        "kit-welcome-inline-row",
        Some("horizontal"),
        vec![
            text_node("welcome-recipe-prefix", "kit-welcome-prose", "See the "),
            link_button(
                &WELCOME_LINKS[6],
                link_action,
                attach_state,
                "kit-welcome-link",
            ),
            text_node(
                "welcome-recipe-suffix",
                "kit-welcome-prose",
                " and AI-assisted development acceptance checks for a tested starting point and verification commands.",
            ),
        ],
    );
    let features_heading = text_node("welcome-features-heading", "kit-welcome-h2", "Features");
    let feature_items = WELCOME_FEATURES
        .iter()
        .map(|&(id, label, desc)| {
            stack(
                id,
                "kit-welcome-bullet-row",
                Some("horizontal"),
                vec![
                    text_node(format!("{id}-dot"), "kit-welcome-bullet-dot", "•"),
                    stack(
                        format!("{id}-copy"),
                        "kit-welcome-bullet-copy",
                        None,
                        vec![
                            text_node(
                                format!("{id}-label"),
                                "kit-welcome-bullet-label",
                                format!("{label}:"),
                            ),
                            text_node(
                                format!("{id}-desc"),
                                "kit-welcome-prose",
                                desc.to_owned(),
                            ),
                        ],
                    ),
                ],
            )
        })
        .collect::<Vec<_>>();
    let features_list = stack("welcome-features-list", "kit-welcome-list", None, feature_items);
    vec![
        deps_block,
        deps_note,
        recipe_row,
        features_heading,
        features_list,
    ]
}

fn render_architecture_diagram() -> Html {
    code_block(
        "welcome-arch-diagram",
        &[
            ("", "                      APPLICATION"),
            ("", "                           |"),
            ("", "           +---------------+---------------+"),
            ("", "           |               |               |"),
            ("", "           v               v               v"),
            ("", "  +----------------+ +-------------+ +-------------+"),
            ("", "  | gpui-component | | Your Design | | gpui-shell  |"),
            ("", "  | Styled UI      | | System      | | JS ext.     |"),
            ("", "  +----------------+ +-------------+ +-------------+"),
            ("", "           |               |               |"),
            ("", "           +---------------+---------------+"),
            ("", "                           |"),
            ("", "                           v"),
            ("", "                +---------------------+"),
            ("", "                |     gpui-base       |"),
            ("", "                | Behavior . State    |"),
            ("", "                | Infrastructure      |"),
            ("", "                +---------------------+"),
            ("", "                           |"),
            ("", "                           v"),
            ("", "                          GPUI"),
        ],
        "kit-welcome-code-line",
    )
}

fn render_ecosystem_section(link_action: &str, attach_state: bool) -> [Html; 2] {
    let shadcn_row = stack(
        "welcome-shadcn-row",
        "kit-welcome-inline-row",
        Some("horizontal"),
        vec![
            text_node(
                "welcome-shadcn-prefix",
                "kit-welcome-prose",
                "The layering follows the same separation that makes the ",
            ),
            link_button(
                &WELCOME_LINKS[7],
                link_action,
                attach_state,
                "kit-welcome-link",
            ),
            text_node(
                "welcome-shadcn-suffix",
                "kit-welcome-prose",
                " ecosystem flexible:",
            ),
        ],
    );
    let ecosystem_table = table_block(
        "welcome-ecosystem-table",
        &[
            ("welcome-eco-col-0", "kit-welcome-col-39", "GPUI Kit ecosystem"),
            ("welcome-eco-col-1", "kit-welcome-col-61", "Web ecosystem"),
        ],
        &WELCOME_ECOSYSTEM_ROWS
            .iter()
            .enumerate()
            .map(|(r, row)| {
                vec![
                    (format!("welcome-eco-{r}-0"), "kit-welcome-col-39", row[0]),
                    (format!("welcome-eco-{r}-1"), "kit-welcome-col-61", row[1]),
                ]
            })
            .collect::<Vec<_>>(),
    );
    [shadcn_row, ecosystem_table]
}

fn render_architecture_section(link_action: &str, attach_state: bool) -> Vec<Html> {
    let arch_heading = text_node(
        "welcome-arch-heading",
        "kit-welcome-h2",
        "Framework Architecture",
    );
    let arch_sub = text_node(
        "welcome-arch-sub",
        "kit-welcome-h3",
        "Three layers. One ecosystem.",
    );
    let arch_intro = text_node(
        "welcome-arch-intro",
        "kit-welcome-prose",
        "Use gpui-component to keep the application coherent with one complete visual and interaction system. Use gpui-base when your product needs to create and own that system itself. Use gpui-shell when the application should be extensible in JavaScript after it ships.",
    );
    let layer_table = table_block(
        "welcome-layer-table",
        &[
            ("welcome-layer-col-0", "kit-welcome-col-29", "gpui-component"),
            ("welcome-layer-col-1", "kit-welcome-col-35", "gpui-base"),
            ("welcome-layer-col-2", "kit-welcome-col-35", "gpui-shell"),
        ],
        &WELCOME_LAYER_ROWS
            .iter()
            .enumerate()
            .map(|(r, row)| {
                vec![
                    (format!("welcome-layer-{r}-0"), "kit-welcome-col-29", row[0]),
                    (format!("welcome-layer-{r}-1"), "kit-welcome-col-35", row[1]),
                    (format!("welcome-layer-{r}-2"), "kit-welcome-col-35", row[2]),
                ]
            })
            .collect::<Vec<_>>(),
    );
    let quote = stack(
        "welcome-quote",
        "kit-welcome-quote",
        None,
        vec![text_node(
            "welcome-quote-text",
            "kit-welcome-quote-text",
            "Behavior belongs to the foundation. Presentation belongs to the application.",
        )],
    );
    let arch_guidance = text_node(
        "welcome-arch-guidance",
        "kit-welcome-prose",
        "Use gpui-component when you want polished controls ready to ship. Build on gpui-base when your application should own its component source, layout, styling, and motion while reusing difficult interaction behavior. Add gpui-shell when contributors should extend the product without a fork or a release.",
    );
    let [shadcn_row, ecosystem_table] = render_ecosystem_section(link_action, attach_state);
    vec![
        arch_heading,
        arch_sub,
        arch_intro,
        layer_table,
        render_architecture_diagram(),
        quote,
        arch_guidance,
        shadcn_row,
        ecosystem_table,
    ]
}

fn render_guide_and_usage() -> Vec<Html> {
    let showcase = stack(
        "welcome-section-showcase",
        "kit-welcome-section",
        None,
        vec![
            text_node("welcome-heading-showcase", "kit-welcome-h2", "Showcase"),
            text_node(
                "welcome-showcase-body",
                "kit-welcome-prose",
                "Explore interactive galleries for forms, navigation, overlays, data tables, virtual lists, and code editing directly in this desktop showcase.",
            ),
        ],
    );
    let usage = stack(
        "welcome-section-usage",
        "kit-welcome-section",
        None,
        vec![
            text_node("welcome-heading-usage", "kit-welcome-h2", "Usage"),
            text_node("welcome-subheading-gpui-fast", "kit-welcome-h3", "GPUI Fast"),
            text_node(
                "welcome-usage-fast-body",
                "kit-welcome-prose",
                "Initialize a desktop window, bind the theme context, and mount root navigation in a few lines.",
            ),
            text_node("welcome-subheading-basic", "kit-welcome-h3", "Basic Example"),
            text_node(
                "welcome-usage-basic-body",
                "kit-welcome-prose",
                "Compose typed controls from gpui-component with shared actions and semantic spacing.",
            ),
            text_node("welcome-subheading-icons", "kit-welcome-h3", "Icons"),
            text_node(
                "welcome-usage-icons-body",
                "kit-welcome-prose",
                "Use bundled vector assets with theme-aware ink colors across light and dark modes.",
            ),
        ],
    );
    let ai_skills = stack(
        "welcome-section-skills",
        "kit-welcome-section",
        None,
        vec![
            text_node(
                "welcome-heading-skills",
                "kit-welcome-h2",
                "Skills for AI Coding Agents",
            ),
            text_node(
                "welcome-subheading-claude",
                "kit-welcome-h3",
                "Claude Code plugin",
            ),
            text_node(
                "welcome-skills-body",
                "kit-welcome-prose",
                "Install the Claude Code plugin to teach coding assistants GPUI Kit conventions, component APIs, and acceptance workflows.",
            ),
        ],
    );
    vec![showcase, usage, ai_skills]
}

fn render_closing_sections(last_link: Option<&str>) -> Vec<Html> {
    let development = stack(
        "welcome-section-development",
        "kit-welcome-section",
        None,
        vec![
            text_node("welcome-heading-development", "kit-welcome-h2", "Development"),
            text_node(
                "welcome-dev-desktop-gallery",
                "kit-welcome-h3",
                "Desktop Gallery (Story)",
            ),
            text_node(
                "welcome-dev-gallery-body",
                "kit-welcome-prose",
                "Run cargo run -p component_explorer --features desktop to inspect every component gallery interactively.",
            ),
            text_node("welcome-subheading-examples", "kit-welcome-h3", "Examples"),
            text_node(
                "welcome-dev-examples-body",
                "kit-welcome-prose",
                "Run targeted examples for tables, charts, code editors, and shell scripting.",
            ),
        ],
    );
    let compare = stack(
        "welcome-section-compare",
        "kit-welcome-section",
        None,
        vec![
            text_node(
                "welcome-heading-compare",
                "kit-welcome-h2",
                "Compare to others",
            ),
            text_node(
                "welcome-compare-body",
                "kit-welcome-prose",
                "GPU-accelerated rendering, native accessibility trees, and shared headless acceptance tests differentiate GPUI Kit from web-wrapped shells.",
            ),
        ],
    );
    let related = stack(
        "welcome-section-related",
        "kit-welcome-section",
        None,
        vec![
            text_node(
                "welcome-heading-related",
                "kit-welcome-h2",
                "Related project: Native Shell",
            ),
            text_node(
                "welcome-related-body",
                "kit-welcome-prose",
                "Native Shell embeds QuickJS inside Rust applications with explicit capability grants.",
            ),
        ],
    );
    let license = stack(
        "welcome-section-license",
        "kit-welcome-section",
        None,
        vec![
            text_node("welcome-heading-license", "kit-welcome-h2", "License"),
            text_node(
                "welcome-license-body",
                "kit-welcome-prose",
                "Apache-2.0 licensed for commercial and open-source desktop applications.",
            ),
        ],
    );
    let mut nodes = vec![development, compare, related, license];
    if let Some(href) = last_link {
        nodes.push(text_node(
            "welcome-link-destination",
            "kit-welcome-link-status",
            format!("Link destination: {href}"),
        ));
    }
    nodes
}

impl Welcome {
    /// Render the canonical GPUI Kit Introduction document inside the scrollable `Welcome` surface.
    #[must_use]
    pub fn render_introduction(
        &self,
        link_action: &str,
        attach_state: bool,
        last_link: Option<&str>,
    ) -> Html {
        let mut children = render_intro_header(link_action, attach_state);
        children.extend(render_deps_and_features(link_action, attach_state));
        children.extend(render_architecture_section(link_action, attach_state));
        children.extend(render_guide_and_usage());
        children.extend(render_closing_sections(last_link));
        let article = stack("welcome-article", "kit-welcome-article", None, children);
        self.render(article)
    }
}
