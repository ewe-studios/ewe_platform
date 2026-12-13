//! WHY: The parser gives a template tree; something must turn it into Rust
//! that builds the TYPED `foundation_ui_traits::Html` (decision 005) and — in
//! the reactive form — wires one effect per dynamic slot so signal changes
//! re-render exactly that slot (decisions 005/008/029).
//!
//! WHAT: Code generation for both invocation forms:
//!
//! - `html! { <div>..</div> }` — PURE: an `Html` expression. Slots evaluate
//!   once via `IntoHtml`; `Part` descriptors record where the dynamic bits
//!   are. No context, no effects (snapshots, SSR, tests).
//! - `html! { ctx, receiver, <div>..</div> }` — REACTIVE: also returns `Html`,
//!   and additionally allocates a runtime id block, queues the full
//!   operation build of the tree on `receiver`, and creates one effect per
//!   slot/dynamic-attr. Effects run immediately (decision 008), so the
//!   INITIAL content also arrives through them — each slot expression
//!   therefore lives in EXACTLY ONE closure (no double-move of captured
//!   handles; handles used in several slots need per-slot clones, plain
//!   Rust rules).
//!
//! HOW: Two numberings walk the tree together (feature 03 §4 + F01 registry
//! semantics):
//! - `element id` — depth-first counter over ELEMENTS only; this is the
//!   spec-visible `primal-id` / `Part::node_id` numbering (div=0, span=1, …).
//! - `runtime index` — counter over ALL nodes (elements, static text, slots);
//!   in reactive mode node N's wire id is `__base + N` where `__base` comes
//!   from `ctx.allocate_id_block(total)`, so every instance occupies a
//!   disjoint `u32` range (the spec's `"42:0"` string prefixes don't fit the
//!   32-bit node identifiers — block allocation is the same idea in
//!   wire-compatible form).
//!
//! Event handlers go through `MaybeCallback` (G21): `SignalSetter` resolves
//! `Some(callback_id)` → a `primal:setter` attribute; closures resolve `None`.

use proc_macro2::TokenStream;
use quote::{format_ident, quote};

use super::scoped_css::transform_scoped_css;
use crate::crate_paths::{
    foundation_ui_runtime_path, foundation_ui_traits_path, foundation_wasm_ui_path,
};
use foundation_ui_template::{
    core_tag, mark_authored_text, ActionTarget, ParseError, ParsedAttr, ParsedNode,
};

/// A compile-time-transformed scoped style block (feature 09, decision 019):
/// extracted from `<style primal:style>` children, combined per parent (§4),
/// `:parent` resolved against the parent's identity.
struct ScopedStyle {
    css: String,
}

/// Extract + transform `<style primal:style>` children (recursively). The
/// style elements are REMOVED from the tree; their CSS — which must be quoted
/// string content, since raw CSS does not tokenize as Rust — is transformed
/// NOW and returned for the mode-specific emission (pure: an inline scoped
/// <style> child; reactive: head-injection ops).
fn extract_scoped_styles(node: &mut ParsedNode) -> Result<Vec<ScopedStyle>, ParseError> {
    let mut styles = Vec::new();
    extract_styles_walk(node, &mut styles)?;
    Ok(styles)
}

fn extract_styles_walk(
    node: &mut ParsedNode,
    out: &mut Vec<ScopedStyle>,
) -> Result<(), ParseError> {
    let ParsedNode::Element {
        attrs,
        children,
        tag_span,
        ..
    } = node
    else {
        return Ok(());
    };
    let span = *tag_span;

    // Identity of THIS element, used when its style children scope to it.
    let identity = parent_identity(attrs);

    let mut kept = Vec::with_capacity(children.len());
    let mut combined = String::new();
    for child in children.drain(..) {
        if let ParsedNode::Element {
            tag,
            attrs: style_attrs,
            children: style_children,
            tag_span: style_span,
            ..
        } = &child
        {
            let is_scoped_style = tag == "style"
                && style_attrs.iter().any(
                    |a| matches!(a, ParsedAttr::Static { name, .. } if name == "primal:style"),
                );
            if is_scoped_style {
                // Guard only — the combined CSS uses the outer binding below.
                let Some(_identity) = &identity else {
                    return Err(ParseError {
                        span,
                        message: String::from(
                            "html!: scoped <style primal:style> requires the parent \
                             to have an id or class attribute",
                        ),
                    });
                };
                for piece in style_children {
                    match piece {
                        ParsedNode::Text(text, _) | ParsedNode::AuthoredText(text, _) => {
                            combined.push_str(text);
                        }
                        // `{"css"}` slots: a single string literal, taken at
                        // compile time (raw CSS does not tokenize as Rust).
                        ParsedNode::Slot(tokens) => {
                            match syn::parse2::<syn::LitStr>(tokens.clone()) {
                                Ok(lit) => combined.push_str(&lit.value()),
                                Err(_) => {
                                    return Err(ParseError {
                                        span: *style_span,
                                        message: String::from(
                                            "html!: <style primal:style> content must be a \
                                             quoted string literal",
                                        ),
                                    })
                                }
                            }
                        }
                        ParsedNode::Element { .. }
                        | ParsedNode::Either { .. }
                        | ParsedNode::BranchValue(_)
                        | ParsedNode::Fragment { .. }
                        | ParsedNode::Show { .. }
                        | ParsedNode::For { .. } => {
                            return Err(ParseError {
                                span: *style_span,
                                message: String::from(
                                    "html!: <style primal:style> content must be a \
                                     quoted string literal",
                                ),
                            })
                        }
                    }
                    combined.push('\n');
                }
                continue; // style element removed from the tree
            }
        }
        kept.push(child);
    }
    if !combined.is_empty() {
        let identity = identity.as_deref().unwrap_or("#?");
        out.push(ScopedStyle {
            css: transform_scoped_css(&combined, identity),
        });
    }
    *children = kept;
    for child in children.iter_mut() {
        extract_styles_walk(child, out)?;
    }
    Ok(())
}

/// `#id`, else `.first-class`, else None (feature 09 §2 — id wins).
fn parent_identity(attrs: &[ParsedAttr]) -> Option<String> {
    for attr in attrs {
        if let ParsedAttr::Static { name, value, .. } = attr {
            if name == "id" {
                return Some(format!("#{value}"));
            }
        }
    }
    for attr in attrs {
        if let ParsedAttr::Static { name, value, .. } = attr {
            if name == "class" {
                let first = value.split_whitespace().next()?;
                return Some(format!(".{first}"));
            }
        }
    }
    None
}

/// What the expansion needs to know about one node, after numbering.
struct Numbered {
    node: ParsedNode,
    /// Element-only spec numbering (None for text/slots).
    element_id: Option<u32>,
    /// All-nodes numbering (reactive wire id = __base + this).
    runtime_index: u32,
    children: Vec<Numbered>,
}

/// One `Part` to record at the root, in document order.
enum PartSpec {
    Text { node_id: u32 },
    Attribute { node_id: u32, attr_name: String },
    Event { node_id: u32, event_name: String },
}

/// Numbering + collection state for one expansion.
#[derive(Default)]
struct Plan {
    next_element: u32,
    next_runtime: u32,
    parts: Vec<PartSpec>,
}

/// Number a tree and collect parts — slots need their PARENT's element id, so
/// the walk happens here rather than inside `Plan::number`.
fn build_plan(root: ParsedNode, start: u32, mode: BuildMode) -> (Plan, Numbered) {
    fn walk(
        plan: &mut Plan,
        node: ParsedNode,
        parent_element: Option<u32>,
        mode: BuildMode,
    ) -> Numbered {
        // Fragments/Show/For are directives, not nodes — they consume no
        // ids (Show/For allocate their own anchors at runtime).
        let runtime_index = plan.next_runtime;
        if !matches!(
            node,
            ParsedNode::Either { .. }
                | ParsedNode::Fragment { .. }
                | ParsedNode::Show { .. }
                | ParsedNode::For { .. }
        ) {
            plan.next_runtime += 1;
        }

        let leaf = match node {
            ParsedNode::Element {
                tag,
                tag_span,
                attrs,
                children,
            } => {
                let element_id = plan.next_element;
                plan.next_element += 1;

                for attr in &attrs {
                    if let ParsedAttr::Dynamic { name, .. } = attr {
                        plan.parts.push(PartSpec::Attribute {
                            node_id: element_id,
                            attr_name: name.clone(),
                        });
                    }
                }
                for attr in &attrs {
                    if let ParsedAttr::Event { event_name, .. } = attr {
                        plan.parts.push(PartSpec::Event {
                            node_id: element_id,
                            event_name: event_name.clone(),
                        });
                    }
                }

                let children = children
                    .into_iter()
                    .map(|c| walk(plan, c, Some(element_id), mode))
                    .collect();
                return Numbered {
                    node: ParsedNode::Element {
                        tag,
                        tag_span,
                        attrs,
                        children: Vec::new(),
                    },
                    element_id: Some(element_id),
                    runtime_index,
                    children,
                };
            }
            ParsedNode::Either {
                condition,
                left,
                right,
            } => ParsedNode::BranchValue(branch_value(
                &condition,
                left,
                right,
                match mode {
                    BuildMode::Reactive { .. } => BuildMode::Reactive {
                        attached: parent_element.is_some(),
                    },
                    pure @ BuildMode::Pure { .. } => pure,
                },
                &mut plan.next_element,
            )),
            ParsedNode::Slot(tokens) => {
                plan.parts.push(PartSpec::Text {
                    node_id: parent_element.expect("slots always sit under an element root"),
                });
                ParsedNode::Slot(tokens)
            }
            leaf => leaf,
        };
        Numbered {
            node: leaf,
            element_id: None,
            runtime_index,
            children: Vec::new(),
        }
    }

    let mut plan = Plan {
        next_element: start,
        ..Plan::default()
    };
    let parent = matches!(mode, BuildMode::Reactive { attached: true }).then_some(0);
    let numbered = walk(&mut plan, root, parent, mode);
    (plan, numbered)
}

/// Generate the PURE form: one `Html` expression.
pub(crate) fn generate_pure(mut root: ParsedNode, frame_view: bool) -> TokenStream {
    mark_authored_text(&mut root);
    pure_from(root, frame_view, &mut 0)
}

fn authored_text(ui: &TokenStream, source: &str) -> TokenStream {
    quote! {
        #ui::Html::message(#ui::__macro::Message::from_key(#ui::__macro::MessageKey::from_source(
            #ui::__macro::package_namespace!(), #source,
        )))
    }
}

#[derive(Clone, Copy)]
enum BuildMode {
    Pure { frame_view: bool },
    Reactive { attached: bool },
}

/// Compile each branch in its own scope. Rust evaluates only the selected expression.
fn branch_value(
    condition: &TokenStream,
    left: Vec<ParsedNode>,
    right: Vec<ParsedNode>,
    mode: BuildMode,
    next_id: &mut u32,
) -> TokenStream {
    let ui = foundation_ui_traits_path();
    let mut branch = |nodes: Vec<ParsedNode>| {
        if nodes.is_empty() {
            return quote!(#ui::__macro::Vec::new());
        }
        let inserts = nodes.into_iter().map(|node| {
            if let ParsedNode::Either {
                condition,
                left,
                right,
            } = node
            {
                let values = branch_value(&condition, left, right, mode, next_id);
                return quote!(__children.extend(#values););
            }
            let value = match mode {
                BuildMode::Reactive { attached } => reactive_tree(
                    &quote!(__ctx),
                    &quote!(__rcv),
                    node,
                    attached.then(|| quote!(__either_parent)).as_ref(),
                ),
                BuildMode::Pure { frame_view } => match node {
                    ParsedNode::Slot(tokens) => quote!(#ui::IntoHtml::into_html((#tokens))),
                    ParsedNode::Text(text, _) => quote!(#ui::Html::text(#text)),
                    ParsedNode::AuthoredText(source, _) => authored_text(&ui, &source),
                    other => pure_from(other, frame_view, next_id),
                },
            };
            quote!(__children.push(#value);)
        });
        quote!({ let mut __children = #ui::__macro::Vec::new(); #(#inserts)* __children })
    };
    let left = branch(left);
    let right = branch(right);
    quote! {{
        let __condition: bool = { #condition };
        let __selected: #ui::__macro::Vec<#ui::Html> = if __condition { #right } else { #left };
        __selected
    }}
}

fn group_value(values: &TokenStream, ui: &TokenStream) -> TokenStream {
    quote! {{
        let mut __values: #ui::__macro::Vec<#ui::Html> = #values;
        if __values.len() == 1 {
            __values.pop().expect("one branch child")
        } else {
            #ui::IntoHtml::into_html(__values)
        }
    }}
}

fn pure_from(mut root: ParsedNode, frame_view: bool, next_id: &mut u32) -> TokenStream {
    let styles = match extract_scoped_styles(&mut root) {
        Ok(styles) => styles,
        Err(err) => {
            let message = err.message;
            let span = err.span;
            return quote::quote_spanned! {span=> compile_error!(#message) };
        }
    };
    let (plan, numbered) = build_plan(root, *next_id, BuildMode::Pure { frame_view });
    // A branch reserves its synthetic text and style identifiers before its next sibling.
    *next_id =
        plan.next_element + plan.next_runtime + u32::try_from(styles.len()).expect("style count");
    let ui = foundation_ui_traits_path();

    let mut handler_index = 0usize;
    let mut prelude = TokenStream::new();
    collect_handler_bindings(&numbered, &mut prelude, &mut handler_index);

    let mut handler_cursor = 0usize;
    let html = gen_html_node(
        &numbered,
        &ui,
        Mode::Pure {
            synthetic_base: frame_view.then_some(plan.next_element),
        },
        &mut handler_cursor,
    );
    let parts = gen_parts(&plan.parts, &ui);

    let style_children = styles.iter().enumerate().map(|(index, style)| {
        let id = (u64::from(plan.next_element) + u64::from(plan.next_runtime) + index as u64)
            .to_string();
        let attr =
            frame_view.then(|| quote!((#ui::AttrName::from_static("primal-id"), #id.into()),));
        let css = &style.css;
        quote! {
            __html.children.push(#ui::Html {
                runtime_id: ::core::option::Option::None,
                tag: ::core::option::Option::Some(#ui::HtmlTag::from_static("style")),
                attributes: #ui::__macro::vec![#attr (
                    #ui::AttrName::from_static("data-primal-scoped"),
                    "true".into(),
                )],
                children: #ui::__macro::vec![#ui::Html::text(#css)],
                text: ::core::option::Option::None,
                parts: #ui::__macro::Vec::new(),
            });
        }
    });

    quote! {{
        #prelude
        let mut __html = #html;
        __html.parts.append(&mut #parts);
        #(#style_children)*
        __html
    }}
}

/// Generate the REACTIVE form: build `Html`, queue the DOM build, wire effects.
pub(crate) fn generate_reactive(
    ctx: &TokenStream,
    receiver: &TokenStream,
    root: ParsedNode,
) -> TokenStream {
    reactive_tree(ctx, receiver, root, None)
}

fn reactive_tree(
    ctx: &TokenStream,
    receiver: &TokenStream,
    mut root: ParsedNode,
    parent: Option<&TokenStream>,
) -> TokenStream {
    if parent.is_none() && !matches!(root, ParsedNode::Element { .. } | ParsedNode::Either { .. }) {
        return quote!(compile_error!(
            "html!: a mounted template requires one root element"
        ));
    }
    let styles = match extract_scoped_styles(&mut root) {
        Ok(styles) => styles,
        Err(err) => {
            let message = err.message;
            let span = err.span;
            return quote::quote_spanned! {span=> compile_error!(#message) };
        }
    };
    let (plan, numbered) = build_plan(
        root,
        0,
        BuildMode::Reactive {
            attached: parent.is_some(),
        },
    );
    if let ParsedNode::BranchValue(values) = &numbered.node {
        let result = group_value(values, &foundation_ui_traits_path());
        let bind_parent = parent.map(|id| quote!(let __either_parent = #id;));
        return quote! {{
            #bind_parent
            let __ctx = &(#ctx);
            let __rcv = (#receiver).clone();
            #result
        }};
    }
    let ui = foundation_ui_traits_path();
    // Scoped styles take ids past the node block (feature 09 §8.3 — they ship
    // to <head>, reserved ambient id 0, as part of the same batch).
    let style_count = u32::try_from(styles.len()).expect("style count");
    let total = plan.next_runtime + style_count;

    let mut handler_index = 0usize;
    let mut prelude = TokenStream::new();
    collect_handler_bindings(&numbered, &mut prelude, &mut handler_index);

    let mut handler_cursor = 0usize;
    let html = gen_html_node(&numbered, &ui, Mode::Reactive, &mut handler_cursor);
    let parts = gen_parts(&plan.parts, &ui);

    let mut ops = TokenStream::new();
    let mut effects = TokenStream::new();
    let mut handler_cursor = 0usize;
    gen_mount_ops(
        &numbered,
        parent,
        &ui,
        &mut ops,
        &mut effects,
        &mut handler_cursor,
    );

    let node_total = plan.next_runtime;
    let renderer = foundation_wasm_ui_path();
    let style_ops = styles.iter().enumerate().map(|(i, style)| {
        let css = &style.css;
        let idx = node_total + u32::try_from(i).expect("style index");
        quote! {
            __rcv.queue(#renderer::ops::create_element(__base + #idx, &#ui::HtmlTag::from_static("style"), ""));
            __rcv.queue(#renderer::ops::register_node(__base + #idx));
            __rcv.queue(#renderer::ops::set_text(__base + #idx, #css));
            // Reserved ambient id 0 = <head> (JS NodeRegistry seed).
            __rcv.queue(#renderer::ops::append_child(0, __base + #idx));
        }
    });

    quote! {{
        let __ctx = &(#ctx);
        let __rcv = (#receiver).clone();
        let __base: u32 = __ctx.allocate_id_block(#total);
        #prelude
        let mut __html = #html;
        __html.parts = #parts;
        // The root's registered wire id — how mount_fragment recognizes an
        // already-mounted fragment (spec-42 feature 00).
        __html.runtime_id = ::core::option::Option::Some(__base);
        #ops
        #(#style_ops)*
        #effects
        __html
    }}
}

#[derive(Clone, Copy)]
enum Mode {
    Pure { synthetic_base: Option<u32> },
    Reactive,
}

/// Hoist every event handler ONCE: `let __hN = {tokens}; let __cbN = MaybeCallback...`.
/// The `MaybeCallback` trait lives in `foundation_wasm_ui` (G21) — its path is
/// only emitted when the template actually has handlers.
fn collect_handler_bindings(node: &Numbered, out: &mut TokenStream, index: &mut usize) {
    if let ParsedNode::Element { attrs, .. } = &node.node {
        for attr in attrs {
            if let ParsedAttr::Event { tokens, .. } = attr {
                let h = format_ident!("__h{index}");
                let cb = format_ident!("__cb{index}");
                let wui = foundation_wasm_ui_path();
                out.extend(quote! {
                    let #h = { #tokens };
                    let #cb: ::core::option::Option<u64> =
                        #wui::MaybeCallback::maybe_callback_id(&#h);
                });
                *index += 1;
            }
        }
    }
    for child in &node.children {
        collect_handler_bindings(child, out, index);
    }
}

/// The `Html` literal for one node.
// One arm per node kind × mode — splitting would obscure the generated-tree
// layout this function exists to define (same justification as gen_mount_ops).
#[allow(clippy::too_many_lines)]
fn gen_html_node(
    node: &Numbered,
    ui: &TokenStream,
    mode: Mode,
    handler_cursor: &mut usize,
) -> TokenStream {
    match &node.node {
        ParsedNode::Element { tag, attrs, .. } => {
            let element_id = node.element_id.expect("element");

            // primal-id: compile id (pure) or runtime block id (reactive).
            let pid_value = match mode {
                Mode::Pure { .. } => {
                    let s = element_id.to_string();
                    quote! { #ui::__macro::Cow::<str>::Borrowed(#s) }
                }
                Mode::Reactive => {
                    let ridx = node.runtime_index;
                    quote! { #ui::__macro::Cow::<str>::Owned(
                        #ui::__macro::ToString::to_string(&(__base + #ridx))
                    ) }
                }
            };

            let mut attr_stmts = vec![quote! {
                __attrs.push((
                    #ui::AttrName::from_static("primal-id"),
                    (#pid_value).into(),
                ));
            }];

            for attr in attrs {
                match attr {
                    ParsedAttr::StateMarker(_) => {}
                    ParsedAttr::Static {
                        name,
                        value,
                        authored,
                        ..
                    } => {
                        let value = if *authored {
                            quote!(#ui::HtmlText::template_attribute(#name, #ui::__macro::package_namespace!(), #value))
                        } else {
                            quote!(#ui::HtmlText::from(#value))
                        };
                        attr_stmts.push(quote! {
                            __attrs.push((
                                #ui::AttrName::from_static(#name),
                                #value,
                            ));
                        });
                    }
                    // Both forms build the SAME Html literal: pure evaluates
                    // once; reactive carries a placeholder (the value is set by
                    // an effect for `{}` / once at mount for `[]`).
                    ParsedAttr::Dynamic { name, tokens }
                    | ParsedAttr::StaticDynamic { name, tokens } => match mode {
                        // Pure: evaluate once; `None` omits the attribute
                        // (presence contract, §8.2), `Some` sets it.
                        Mode::Pure { .. } => attr_stmts.push(quote! {
                            if let ::core::option::Option::Some(__v) =
                                #ui::IntoAttrValue::into_attr_value((#tokens))
                            {
                                __attrs.push((#ui::AttrName::from_static(#name), __v.into()));
                            }
                        }),
                        // Reactive: the value is set on the wire (effect or
                        // one-shot mount op); the tree carries a placeholder.
                        Mode::Reactive => attr_stmts.push(quote! {
                            __attrs.push((
                                #ui::AttrName::from_static(#name),
                                "".into(),
                            ));
                        }),
                    },
                    ParsedAttr::Action { event, target } => {
                        let (name, value) = action_attribute(tag, event, target, ui);
                        attr_stmts.push(quote! {
                            let __value: #ui::__macro::Cow<'static, str> = #value;
                            __attrs.push((#ui::AttrName::from_static(#name), __value.into()));
                        });
                    }
                    ParsedAttr::Event { event_name, .. } => {
                        let marker = format!("primal:on{event_name}");
                        let cb = format_ident!("__cb{handler_cursor}");
                        *handler_cursor += 1;
                        attr_stmts.push(quote! {
                            __attrs.push((
                                #ui::AttrName::from_static(#marker),
                                "true".into(),
                            ));
                            if let ::core::option::Option::Some(__id) = #cb {
                                __attrs.push((
                                    #ui::AttrName::from_static("primal:setter"),
                                    #ui::__macro::ToString::to_string(&__id).into(),
                                ));
                            }
                        });
                    }
                }
            }

            let children: Vec<TokenStream> = node
                .children
                .iter()
                .map(|child| {
                    if core_tag(tag) && matches!(mode, Mode::Pure { .. }) {
                        if let ParsedNode::Slot(tokens) = &child.node {
                            return quote!(#ui::IntoHtml::into_html((#tokens)));
                        }
                    }
                    gen_html_node(child, ui, mode, handler_cursor)
                })
                .collect();
            let children = if matches!(mode, Mode::Pure { .. })
                && node
                    .children
                    .iter()
                    .any(|n| matches!(n.node, ParsedNode::BranchValue(_)))
            {
                let inserts = children.iter().zip(&node.children).map(|(child, source)| {
                    if let ParsedNode::BranchValue(values) = &source.node {
                        quote!(__children.extend(#values);)
                    } else {
                        quote!(__children.push(#child);)
                    }
                });
                quote!({ let mut __children = #ui::__macro::Vec::new(); #(#inserts)* __children })
            } else {
                quote!(#ui::__macro::vec![#(#children),*])
            };
            let marker = attrs.iter().find_map(|attr| {
                matches!(attr, ParsedAttr::StateMarker(_))
                    .then(|| quote!(#ui::Part::state_marker(#element_id)))
            });

            quote! {{
                let mut __attrs: #ui::__macro::Vec<(
                    #ui::AttrName,
                    #ui::HtmlText,
                )> = #ui::__macro::Vec::new();
                #(#attr_stmts)*
                #ui::Html {
                    tag: ::core::option::Option::Some(#ui::HtmlTag::from_static(#tag)),
                    attributes: __attrs,
                    children: #children,
                    text: ::core::option::Option::None,
                    parts: #ui::__macro::vec![#marker],
                    runtime_id: ::core::option::Option::None,
                }
            }}
        }
        ParsedNode::Either { .. } => unreachable!("branches have generated expressions"),
        ParsedNode::BranchValue(values) => match mode {
            Mode::Pure { .. } => group_value(values, ui),
            Mode::Reactive => quote!(#ui::Html::new()),
        },
        ParsedNode::Text(text, _) => quote! { #ui::Html::text(#text) },
        ParsedNode::AuthoredText(source, _) => authored_text(ui, source),
        ParsedNode::Slot(tokens) => match mode {
            // Pure: text-shaped values wrap in the slot <span> (the morph
            // contract — spec-42 feature 00 §4: BOTH forms render text slots
            // as spans); element/fragment values inline as before.
            Mode::Pure { synthetic_base } => {
                let attr = synthetic_base.map(|base| {
                    let id = (u64::from(base) + u64::from(node.runtime_index)).to_string();
                    quote!((#ui::AttrName::from_static("primal-id"), #id.into()))
                });
                quote! {{
                    let __v = #ui::IntoHtml::into_html((#tokens));
                    if __v.tag.is_none() && __v.children.is_empty() {
                        #ui::Html {
                            tag: ::core::option::Option::Some(#ui::HtmlTag::from_static("span")),
                            attributes: #ui::__macro::vec![#attr],
                            children: #ui::__macro::vec![__v],
                            text: ::core::option::Option::None,
                            parts: #ui::__macro::Vec::new(),
                            runtime_id: ::core::option::Option::None,
                        }
                    } else {
                        __v
                    }
                }}
            }
            // Reactive: span placeholder — the slot effect renders into it.
            Mode::Reactive => quote! { #ui::Html {
                tag: ::core::option::Option::Some(#ui::HtmlTag::from_static("span")),
                attributes: #ui::__macro::Vec::new(),
                children: #ui::__macro::Vec::new(),
                text: ::core::option::Option::None,
                parts: #ui::__macro::Vec::new(),
                runtime_id: ::core::option::Option::None,
            } },
        },
        ParsedNode::Show { span, .. } | ParsedNode::For { span, .. } => match mode {
            // Structural reactivity needs a receiver to mount through; a
            // pure tree is a VALUE — conditionals/lists in pure trees are
            // plain Rust around the macro (feature 01 §4).
            Mode::Pure { .. } => {
                let message =
                    "html!: <Show>/<For> require the reactive form (html! { ctx, receiver, … })";
                quote::quote_spanned! {*span=> compile_error!(#message) }
            }
            Mode::Reactive => quote! { #ui::Html::new() },
        },
        ParsedNode::Fragment { exprs } => match mode {
            // Pure: inline — a tagless wrapper, same shape Vec<Html> slots
            // produce (to_markup flattens it transparently).
            Mode::Pure { .. } => quote! { #ui::Html {
                tag: ::core::option::Option::None,
                attributes: #ui::__macro::Vec::new(),
                children: #ui::__macro::vec![
                    #(#ui::IntoHtml::into_html((#exprs))),*
                ],
                text: ::core::option::Option::None,
                parts: #ui::__macro::Vec::new(),
                runtime_id: ::core::option::Option::None,
            } },
            // Reactive: the content mounts through ops; the VALUE side is an
            // empty grouping node.
            Mode::Reactive => quote! { #ui::Html::new() },
        },
    }
}

/// The root `parts` vector (compile-time element ids, spec numbering).
fn gen_parts(parts: &[PartSpec], ui: &TokenStream) -> TokenStream {
    let entries = parts.iter().map(|part| match part {
        PartSpec::Text { node_id } => quote! {
            #ui::Part::Text(#ui::TextPart { node_id: #node_id })
        },
        PartSpec::Attribute { node_id, attr_name } => quote! {
            #ui::Part::Attribute(#ui::AttrPart {
                node_id: #node_id,
                attr_name: #ui::__macro::String::from(#attr_name),
            })
        },
        PartSpec::Event {
            node_id,
            event_name,
        } => quote! {
            #ui::Part::Event(#ui::EventPart {
                node_id: #node_id,
                event_name: #ui::__macro::String::from(#event_name),
            })
        },
    });
    quote! { #ui::__macro::vec![#(#entries),*] }
}

/// Reactive mode: queue the DOM build ops (document order, F01 registry
/// semantics — explicit `RegisterNode`, `AppendChild` after both ends exist) and
/// one effect per slot / dynamic attribute.
// One arm per node kind, ops in document order — splitting would obscure the
// generated-stream layout this function exists to define.
#[allow(clippy::too_many_lines)]
fn gen_mount_ops(
    node: &Numbered,
    parent_runtime: Option<&TokenStream>,
    ui: &TokenStream,
    ops: &mut TokenStream,
    effects: &mut TokenStream,
    handler_cursor: &mut usize,
) {
    let renderer = foundation_wasm_ui_path();
    let ridx = node.runtime_index;
    match &node.node {
        ParsedNode::Element { tag, attrs, .. } => {
            // Class rides CreateElement (op 0's value column).
            let class_value = attrs.iter().find_map(|a| match a {
                ParsedAttr::Static { name, value, .. } if name == "class" => Some(value.clone()),
                _ => None,
            });
            let class = class_value.unwrap_or_default();

            ops.extend(quote! {
                __rcv.queue(#renderer::ops::create_element(__base + #ridx, &#ui::HtmlTag::from_static(#tag), #class));
                __rcv.queue(#renderer::ops::register_node(__base + #ridx));
                __rcv.queue(#renderer::ops::set_attribute(__base + #ridx, &#ui::AttrName::from_static("primal-id"), &#ui::__macro::ToString::to_string(&(__base + #ridx))));
            });

            for attr in attrs {
                match attr {
                    ParsedAttr::Static { name, value, .. } if name != "class" => {
                        ops.extend(quote! {
                            __rcv.queue(#renderer::ops::set_attribute(__base + #ridx, &#ui::AttrName::from_static(#name), #value));
                        });
                    }
                    ParsedAttr::Action { event, target } => {
                        let (name, value) = action_attribute(tag, event, target, ui);
                        ops.extend(quote! {
                            __rcv.queue(#renderer::ops::set_attribute(__base + #ridx, &#ui::AttrName::from_static(#name), #ui::__macro::Cow::<str>::as_ref(&(#value))));
                        });
                    }
                    ParsedAttr::StateMarker(_) | ParsedAttr::Static { .. } => {}
                    ParsedAttr::StaticDynamic { name, tokens } => {
                        // `name=[expr]`: evaluate ONCE at mount, no effect. The
                        // expression is moved exactly once (no `FnMut`), so
                        // callers pass owned values without `.clone()`. `None`
                        // omits (presence contract).
                        ops.extend(quote! {
                            if let ::core::option::Option::Some(__value) =
                                #ui::IntoAttrValue::into_attr_value((#tokens))
                            {
                                __rcv.queue(#renderer::ops::set_attribute(__base + #ridx, &#ui::AttrName::from_static(#name), &__value));
                            }
                        });
                    }
                    ParsedAttr::Dynamic { name, tokens } => {
                        // The effect owns the expression; immediate run queues
                        // the initial Set/RemoveAttribute (decision 008). An
                        // `Option`-valued expression removes on `None` — the
                        // presence data-attribute contract (§8.2).
                        effects.extend(quote! {{
                            let __r = __rcv.clone();
                            __ctx.effect(move || {
                                match #ui::IntoAttrValue::into_attr_value((#tokens)) {
                                    ::core::option::Option::Some(__value) => {
                                        __r.queue(#renderer::ops::set_attribute(__base + #ridx, &#ui::AttrName::from_static(#name), &__value));
                                    }
                                    ::core::option::Option::None => {
                                        __r.queue(#renderer::ops::remove_attribute(__base + #ridx, &#ui::AttrName::from_static(#name)));
                                    }
                                }
                            });
                        }});
                    }
                    ParsedAttr::Event { event_name, .. } => {
                        let cb = format_ident!("__cb{handler_cursor}");
                        *handler_cursor += 1;
                        ops.extend(quote! {
                            __rcv.queue(#renderer::ops::add_event_listener(__base + #ridx, &#ui::AttrName::from_static(#event_name)));
                            if let ::core::option::Option::Some(__id) = #cb {
                                __rcv.queue(#renderer::ops::set_attribute(__base + #ridx, &#ui::AttrName::from_static("primal:setter"), &#ui::__macro::ToString::to_string(&__id)));
                            }
                        });
                    }
                }
            }

            for child in &node.children {
                gen_mount_ops(
                    child,
                    Some(&quote!(__base + #ridx)),
                    ui,
                    ops,
                    effects,
                    handler_cursor,
                );
            }

            if let Some(parent) = parent_runtime {
                ops.extend(quote! {
                    __rcv.queue(#renderer::ops::append_child(#parent, __base + #ridx));
                });
            }
        }
        ParsedNode::Text(text, _) | ParsedNode::AuthoredText(text, _) => {
            let parent = parent_runtime.expect("text under root element");
            ops.extend(quote! {
                __rcv.queue(#renderer::ops::create_text_node(__base + #ridx, #text));
                __rcv.queue(#renderer::ops::register_node(__base + #ridx));
                __rcv.queue(#renderer::ops::append_child(#parent, __base + #ridx));
            });
        }
        ParsedNode::Slot(tokens) => {
            let parent = parent_runtime.expect("slot under root element");
            // Dedicated <span primal-id> per slot (spec-42 feature 00 §4):
            // SetText targets IT, so siblings are never clobbered, and —
            // unlike a bare text node — the span carries an id, so MorphDom
            // preserves the slot's wiring across server patches.
            ops.extend(quote! {
                __rcv.queue(#renderer::ops::create_element(__base + #ridx, &#ui::HtmlTag::from_static("span"), ""));
                __rcv.queue(#renderer::ops::register_node(__base + #ridx));
                __rcv.queue(#renderer::ops::set_attribute(__base + #ridx, &#ui::AttrName::from_static("primal-id"), &#ui::__macro::ToString::to_string(&(__base + #ridx))));
                __rcv.queue(#renderer::ops::append_child(#parent, __base + #ridx));
            });
            effects.extend(quote! {{
                let __r = __rcv.clone();
                __ctx.effect(move || {
                    let __html = #ui::IntoHtml::into_html((#tokens));
                    let __text = __html
                        .text
                        .map(|__c| __c.into_owned())
                        .unwrap_or_default();
                    __r.queue(#renderer::ops::set_text(__base + #ridx, &__text));
                });
            }});
        }
        ParsedNode::Show { when, content, .. } => {
            let parent = parent_runtime.expect("Show under root element");
            let wui = foundation_wasm_ui_path();
            ops.extend(quote! {
                #wui::reactive::mount_show(
                    __ctx,
                    &__rcv,
                    #parent,
                    move || (#when),
                    (#content),
                );
            });
        }
        ParsedNode::For {
            each, key, render, ..
        } => {
            let parent = parent_runtime.expect("For under root element");
            let wui = foundation_wasm_ui_path();
            ops.extend(quote! {
                #wui::reactive::mount_for(
                    __ctx,
                    &__rcv,
                    #parent,
                    move || (#each),
                    (#key),
                    (#render),
                );
            });
        }
        ParsedNode::Either { .. } => unreachable!("branches have generated expressions"),
        ParsedNode::BranchValue(values) => {
            let parent = parent_runtime.expect("root branches expand separately");
            ops.extend(quote! {{
                let __either_parent = #parent;
                let _ = #values;
            }});
        }
        ParsedNode::Fragment { exprs } => {
            let parent = parent_runtime.expect("Fragment under root element");
            // Once at mount, never in an effect: already-mounted fragments
            // (runtime_id set) splice by AppendChild; pure fragments are
            // built with a fresh id block (mount_fragment, feature 00 §6).
            let wui = foundation_wasm_ui_path();
            for tokens in exprs {
                ops.extend(quote! {{
                    let __fragment = #ui::IntoHtml::into_html((#tokens));
                    let _ = #wui::mount_fragment(
                        __ctx,
                        &__rcv,
                        __fragment,
                        #parent,
                    );
                }});
            }
        }
    }
}

fn action_attribute(
    tag: &str,
    event: &str,
    target: &ActionTarget,
    ui: &TokenStream,
) -> (String, TokenStream) {
    let name = if core_tag(tag) {
        format!("ewe:on:{event}")
    } else {
        let dom_event = if event == "tap" { "click" } else { event };
        format!("primal:on{dom_event}")
    };
    let value = match target {
        ActionTarget::Rust(path) => {
            let runtime = foundation_ui_runtime_path();
            quote!(#ui::__macro::Cow::Owned(#runtime::view::typed_action_reference::<#path, _>()))
        }
        ActionTarget::Host(name) => quote!(#ui::__macro::Cow::Borrowed(#name)),
    };
    (name, value)
}
