use super::{
    properties::{core_kind, property},
    LowerError, LowerOptions,
};
use foundation_i18n::RenderLanguage;
use foundation_ui_traits::{accepts_author_text, AttrName, Html, HtmlTag};
use foundation_ui_wire::{
    vocab::{is_web_behaviour, shared_behaviour, WEB_EVENTS},
    AppendChildT, BindActionT, CreateNodeT, EventId, NodeKind, OperationT, PropId, SetTextT,
    UiOperationT, WebElementT, WebOperationT, WebRegisterNodeT, WebSetAttributeT, WebTextT,
};
use std::collections::BTreeSet;

pub(super) fn attr<'a>(html: &'a Html, name: &str) -> Option<&'a str> {
    html.attributes
        .iter()
        .find(|(key, _)| key.name() == Some(name))
        .map(|(_, v)| v.as_ref())
}

pub(super) fn ui(op: UiOperationT) -> OperationT {
    table!(OperationT { ui: op })
}

fn web(op: WebOperationT) -> OperationT {
    table!(OperationT { web: op })
}

pub(super) fn append(parent: u32, child: u32) -> OperationT {
    ui(UiOperationT::AppendChild(Box::new(table!(AppendChildT {
        parent_id: parent,
        child_id: child
    }))))
}

pub(super) fn attribute(id: u32, name: &AttrName, value: &str) -> OperationT {
    let (attr_id, custom_attr) = match name {
        AttrName::Id(id) => (*id, None),
        AttrName::Name(text) => (0, Some(text.to_string())),
    };
    web(WebOperationT::WebSetAttribute(Box::new(table!(
        WebSetAttributeT {
            node_id: id,
            attr_id: attr_id,
            custom_attr: custom_attr,
            value: Some(value.to_owned())
        }
    ))))
}

fn register(id: u32) -> OperationT {
    web(WebOperationT::WebRegisterNode(Box::new(table!(
        WebRegisterNodeT { node_id: id }
    ))))
}

pub(super) fn local_id(html: &Html) -> Result<u32, LowerError> {
    attr(html, "primal-id")
        .and_then(|n| n.parse().ok())
        .ok_or(LowerError::MissingId)
}

/// Count identifiers before writing any operation. Independently composed helpers can reuse a local identifier.
#[derive(Default)]
pub(super) struct Layout {
    known: BTreeSet<u32>,
    element_names: BTreeSet<String>,
    extra: u32,
    anchors: BTreeSet<u32>,
}

impl Layout {
    pub(super) fn new(html: &Html) -> Result<Self, LowerError> {
        if html.tag.is_none() {
            return Err(LowerError::NoRootElement);
        }
        let mut layout = Self::default();
        layout.visit(html, false)?;
        Ok(layout)
    }

    pub(super) fn minimum(&self) -> Result<u32, LowerError> {
        self.anchors
            .last()
            .copied()
            .unwrap_or(0)
            .checked_add(1)
            .ok_or(LowerError::IdOverflow)
    }

    fn visit(&mut self, html: &Html, web_parent: bool) -> Result<(), LowerError> {
        let mut web_children = web_parent;
        if let Some(tag) = &html.tag {
            if let Some(name) = attr(html, "id") {
                if !self.element_names.insert(name.to_owned()) {
                    return Err(LowerError::DuplicateName(name.to_owned()));
                }
            }
            if let Some(anchor) = attr(html, "primal:anchor") {
                let id = anchor.parse::<u32>().map_err(|_| LowerError::BadTarget)?;
                if id < 3 || !self.anchors.insert(id) {
                    return Err(LowerError::BadTarget);
                }
            }
            if attr(html, "data-ewe-behaviour").is_some() {
                return Ok(());
            }
            let anonymous =
                attr(html, "primal:script").is_some() && attr(html, "primal-id").is_none();
            if anonymous || !self.known.insert(local_id(html)?) {
                self.extra = self.extra.checked_add(1).ok_or(LowerError::IdOverflow)?;
            }
            if attr(html, "primal:script").is_some() {
                return Ok(());
            }
            web_children = core_kind(tag.name().ok_or(LowerError::MissingId)?).is_none();
        } else if html.text.is_some() && web_parent {
            self.extra = self.extra.checked_add(1).ok_or(LowerError::IdOverflow)?;
        }
        for child in &html.children {
            self.visit(child, web_children)?;
        }
        Ok(())
    }

    pub(super) fn span(&self) -> Result<u32, LowerError> {
        let last = self
            .known
            .last()
            .copied()
            .ok_or(LowerError::NoRootElement)?;
        last.checked_add(self.extra)
            .and_then(|n| n.checked_add(1))
            .ok_or(LowerError::IdOverflow)
    }
}

pub(super) struct Tree {
    pub root: u32,
    pub ops: Vec<OperationT>,
    pub markers: Vec<u32>,
}

struct Builder<'a> {
    options: LowerOptions<'a>,
    language: Option<&'a RenderLanguage>,
    next_local: u64,
    used: BTreeSet<u32>,
    ops: Vec<OperationT>,
    markers: Vec<u32>,
}

impl Builder<'_> {
    fn next_id(&mut self) -> Result<u32, LowerError> {
        let id = u64::from(self.options.id_base) + self.next_local;
        self.next_local += 1;
        u32::try_from(id).map_err(|_| LowerError::IdOverflow)
    }

    fn id(&mut self, n: u32, root: Option<u32>) -> Result<u32, LowerError> {
        if self.used.insert(n) {
            root.map_or_else(
                || {
                    self.options
                        .id_base
                        .checked_add(n)
                        .ok_or(LowerError::IdOverflow)
                },
                Ok,
            )
        } else {
            self.next_id()
        }
    }

    fn element_id(&mut self, html: &Html, root: Option<u32>) -> Result<u32, LowerError> {
        let local = local_id(html)?;
        let anchor = attr(html, "primal:anchor")
            .map(str::parse::<u32>)
            .transpose()
            .map_err(|_| LowerError::BadTarget)?;
        let generated = self.id(local, root)?;
        if root
            .zip(anchor)
            .is_some_and(|(target, anchor)| target != anchor)
        {
            return Err(LowerError::BadTarget);
        }
        let id = anchor.unwrap_or(generated);
        if html.parts.iter().any(|part| part.marks_state_on(local)) {
            self.markers.push(id);
        }
        Ok(id)
    }

    fn element(
        &mut self,
        html: &Html,
        parent: Option<u32>,
        root: Option<u32>,
    ) -> Result<Option<u32>, LowerError> {
        if let Some(name) = attr(html, "data-ewe-behaviour") {
            let parent = parent.ok_or(LowerError::NoRootElement)?;
            self.behaviour(parent, name, attr(html, "data-ewe-mode"))?;
            return Ok(None);
        }
        let tag = html.tag.as_ref().ok_or(LowerError::NoRootElement)?;
        let script = attr(html, "primal:script").is_some();
        let id = if script && attr(html, "primal-id").is_none() {
            self.next_id()?
        } else {
            self.element_id(html, root)?
        };
        if html.attributes.iter().any(|(k, _)| {
            k.name()
                .is_some_and(|n| n.eq_ignore_ascii_case("primal::state"))
        }) {
            return Err(LowerError::ReservedAttribute);
        }
        let children = flattened(&html.children);
        if script {
            self.ops.push(foundation_ui_wire::ops::scoped_script(
                id,
                parent.unwrap_or(0),
                text_content(&children, None),
            ));
            // ScriptNode attaches itself to its own parent.
            return Ok(parent.is_none().then_some(id));
        }
        if matches!(tag.name(), Some("mount-stream" | "mount-data"))
            && attr(html, "protocol") == Some("frame")
        {
            if !children.is_empty() {
                return Err(LowerError::BadTarget);
            }
            self.live(html, id)?;
            return Ok(Some(id));
        }
        let kind = core_kind(tag.name().ok_or(LowerError::MissingId)?);
        if let Some(kind) = kind {
            self.ops.push(ui(UiOperationT::CreateNode(Box::new(table!(
                CreateNodeT {
                    node_id: id,
                    kind: kind
                }
            )))));
        } else {
            let (tag_id, custom_tag) = match tag {
                HtmlTag::Id(number) => (*number, None),
                HtmlTag::Name(name) => (0, Some(name.to_string())),
            };
            let element = table!(WebElementT {
                node_id: id,
                tag_id: tag_id,
                custom_tag: custom_tag,
                class_name: Some(attr(html, "class").unwrap_or("").into())
            });
            self.ops
                .push(web(WebOperationT::WebElement(Box::new(element))));
            self.ops.push(register(id));
        }
        let core = kind.is_some();
        self.attributes(html, id, core)?;
        let language = self.language.filter(|_| html.accepts_authored_body());
        if core {
            self.core_text(id, &children, language);
        }
        for child in children {
            let child_id = if child.tag.is_some() {
                self.element(child, Some(id), None)?
            } else if let Some(text) = child.text.as_ref().filter(|_| !core) {
                let tid = self.next_id()?;
                let node = table!(WebTextT {
                    node_id: tid,
                    content: Some(text.resolve(language).into_owned())
                });
                self.ops.push(web(WebOperationT::WebText(Box::new(node))));
                self.ops.push(register(tid));
                Some(tid)
            } else {
                None
            };
            if let Some(child_id) = child_id {
                self.ops.push(append(id, child_id));
            }
        }
        Ok(Some(id))
    }

    fn core_text(&mut self, id: u32, children: &[&Html], language: Option<&RenderLanguage>) {
        if children
            .iter()
            .any(|node| node.tag.is_none() && node.text.is_some())
        {
            self.ops
                .push(ui(UiOperationT::SetText(Box::new(table!(SetTextT {
                    node_id: id,
                    text: Some(text_content(children, language))
                })))));
        }
    }

    fn live(&mut self, html: &Html, id: u32) -> Result<(), LowerError> {
        use foundation_ui_wire::{ConnectionSharing, LiveKind, LiveMountT, LiveTransport};
        let invalid = |key: &str| LowerError::BadProp {
            node_id: id,
            prop: key.into(),
            value: attr(html, key).unwrap_or("").into(),
        };
        let data = html.tag.as_ref().and_then(HtmlTag::name) == Some("mount-data");
        let transport = match attr(html, "transport").unwrap_or(if data { "fetch" } else { "sse" })
        {
            "sse" => LiveTransport::Sse,
            "websocket" => LiveTransport::WebSocket,
            "fetch" => LiveTransport::Http,
            "local" => LiveTransport::Local,
            _ => return Err(invalid("transport")),
        };
        self.ops
            .push(ui(UiOperationT::LiveMount(Box::new(table!(LiveMountT {
                node_id: id,
                kind: if data {
                    LiveKind::Data
                } else {
                    LiveKind::Stream
                },
                transport: transport,
                sharing: match attr(html, "data-connection-shared") {
                    None => ConnectionSharing::TransportDefault,
                    Some("true") => ConnectionSharing::Shared,
                    Some("false") => ConnectionSharing::Dedicated,
                    _ => return Err(invalid("data-connection-shared")),
                },
                keep_alive: match attr(html, "data-connection-keep-alive") {
                    None | Some("false") => false,
                    Some("true") => true,
                    _ => return Err(invalid("data-connection-keep-alive")),
                },
                endpoint: Some(attr(html, "api").ok_or_else(|| invalid("api"))?.into()),
                channel_id: attr(html, "data-channel-id")
                    .ok_or_else(|| invalid("data-channel-id"))?
                    .parse()
                    .map_err(|_| invalid("data-channel-id"))?,
                resume_from: attr(html, "data-resume-from")
                    .unwrap_or("0")
                    .parse()
                    .map_err(|_| invalid("data-resume-from"))?
            })))));
        for (name, value) in &html.attributes {
            if !matches!(
                name.name(),
                Some(
                    "primal-id"
                        | "primal:anchor"
                        | "api"
                        | "protocol"
                        | "data-channel-id"
                        | "data-resume-from"
                        | "data-connection-shared"
                        | "data-connection-keep-alive"
                        | "transport"
                )
            ) {
                self.ops.push(attribute(id, name, value));
            }
        }
        Ok(())
    }

    fn attributes(&mut self, html: &Html, id: u32, core: bool) -> Result<(), LowerError> {
        for (name, value) in &html.attributes {
            let key = name.name().ok_or(LowerError::MissingId)?;
            if key == "primal:anchor" {
                continue;
            }
            let event = if let Some(event) = key.strip_prefix("ewe:on:") {
                Some(match event {
                    "tap" => EventId::TAP,
                    "change" => EventId::CHANGE,
                    "submit" => EventId::SUBMIT,
                    "viewport" => EventId::SCROLL_VIEWPORT,
                    "focus" => EventId::FOCUS,
                    "blur" => EventId::BLUR,
                    _ => {
                        return Err(LowerError::BadProp {
                            node_id: id,
                            prop: key.into(),
                            value: value.to_string(),
                        })
                    }
                })
            } else if !core && (value.starts_with("host:") || value.starts_with("server:")) {
                key.strip_prefix("primal:on").and_then(|event| {
                    WEB_EVENTS
                        .iter()
                        .find(|(_, n)| *n == event)
                        .map(|(id, _)| *id)
                })
            } else {
                None
            };
            if let Some(event) = event {
                crate::action::ActionRef::parse(value).map_err(|_| LowerError::BadProp {
                    node_id: id,
                    prop: key.into(),
                    value: value.to_string(),
                })?;
                let binding = table!(BindActionT {
                    node_id: id,
                    event: event,
                    action: Some(value.to_string())
                });
                self.ops
                    .push(ui(UiOperationT::BindAction(Box::new(binding))));
            } else if core {
                if !matches!(key, "primal-id" | "key") {
                    let language = self.language.filter(|_| accepts_author_text(key));
                    let value = value.resolve(language);
                    self.ops.push(ui(UiOperationT::SetProp(Box::new(property(
                        id,
                        key,
                        &value,
                        self.options.tokens,
                    )?))));
                }
            } else if key != "class" {
                self.ops.push(if key == "primal-id" {
                    attribute(id, name, &id.to_string())
                } else {
                    let language = self.language.filter(|_| accepts_author_text(key));
                    attribute(id, name, &value.resolve(language))
                });
            }
        }
        Ok(())
    }

    fn behaviour(&mut self, id: u32, name: &str, mode: Option<&str>) -> Result<(), LowerError> {
        if shared_behaviour(name).is_none() && !is_web_behaviour(name) {
            return Err(LowerError::BadProp {
                node_id: id,
                prop: "data-ewe-behaviour".into(),
                value: name.into(),
            });
        }
        self.ops
            .push(foundation_ui_wire::ops::behaviour(id, name, mode));
        Ok(())
    }
}

fn flattened(children: &[Html]) -> Vec<&Html> {
    fn collect<'a>(children: &'a [Html], out: &mut Vec<&'a Html>) {
        for child in children {
            if child.tag.is_none() && child.text.is_none() {
                collect(&child.children, out);
            } else {
                out.push(child);
            }
        }
    }
    let mut out = Vec::new();
    collect(children, &mut out);
    out
}

fn text_content(children: &[&Html], language: Option<&RenderLanguage>) -> String {
    children
        .iter()
        .filter(|child| child.tag.is_none())
        .filter_map(|child| child.text.as_ref().map(|text| text.resolve(language)))
        .collect()
}

pub(super) fn refresh_properties(
    html: &Html,
    id: u32,
    kind: NodeKind,
    tokens: &super::TokenTable,
    language: Option<&RenderLanguage>,
) -> Result<Vec<OperationT>, LowerError> {
    if html
        .tag
        .as_ref()
        .and_then(HtmlTag::name)
        .and_then(core_kind)
        != Some(kind)
    {
        return Err(LowerError::BadTarget);
    }
    let mut builder = Builder {
        options: LowerOptions { id_base: 0, tokens },
        language,
        next_local: 0,
        used: BTreeSet::new(),
        ops: Vec::new(),
        markers: Vec::new(),
    };
    builder.attributes(html, id, true)?;
    builder.ops.retain(
        |operation| matches!(&operation.ui, UiOperationT::SetProp(prop) if prop.prop != PropId::ID),
    );
    let language = language.filter(|_| html.accepts_authored_body());
    builder.core_text(id, &flattened(&html.children), language);
    Ok(builder.ops)
}

pub(super) fn build(
    html: &Html,
    options: &LowerOptions<'_>,
    layout: &Layout,
    root: Option<u32>,
    language: Option<&RenderLanguage>,
) -> Result<Tree, LowerError> {
    if root.is_some_and(|id| {
        layout.anchors.contains(&id)
            && attr(html, "primal:anchor").and_then(|s| s.parse::<u32>().ok()) != Some(id)
    }) {
        return Err(LowerError::BadTarget);
    }
    if layout
        .anchors
        .last()
        .is_some_and(|id| *id >= options.id_base)
    {
        return Err(LowerError::BadTarget);
    }
    let mut builder = Builder {
        next_local: u64::from(
            layout
                .known
                .last()
                .copied()
                .ok_or(LowerError::NoRootElement)?,
        ) + 1,
        options: *options,
        language,
        ops: Vec::new(),
        used: BTreeSet::new(),
        markers: Vec::new(),
    };
    let root = builder
        .element(html, None, root)?
        .ok_or(LowerError::NoRootElement)?;
    Ok(Tree {
        root,
        ops: builder.ops,
        markers: builder.markers,
    })
}

/// Lowers one element tree without attaching it to a parent.
///
/// # Errors
/// Reports invalid identifiers, bindings, properties, tokens or missing component state.
pub fn lower(html: &Html, options: &LowerOptions<'_>) -> Result<Vec<OperationT>, LowerError> {
    let tree = build(html, options, &Layout::new(html)?, None, None)?;
    if !tree.markers.is_empty() {
        return Err(LowerError::MissingState);
    }
    Ok(tree.ops)
}
