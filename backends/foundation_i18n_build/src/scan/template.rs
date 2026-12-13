use foundation_i18n::pattern_arguments;
use foundation_ui_template::{
    is_source_code, mark_authored_text, parse_placement, parse_view, requires_frame, ParseError,
    ParsedAttr, ParsedNode, Placement, PlacementInput, ViewInput,
};
use proc_macro2::{Delimiter, Group, Span, TokenStream};
use syn::{spanned::Spanned, visit::Visit, Ident, Macro};

use super::{location, CatalogError, KeyKind, Scanner};

pub(super) enum LanguageMacro {
    Text,
    View(bool),
    Placement(Placement),
}

pub(super) fn recognize(node: &Macro) -> Option<LanguageMacro> {
    let mut names = node.path.segments.iter();
    let package = &names.next()?.ident;
    let name = &names.next()?.ident;
    if names.next().is_some() {
        return None;
    }
    macro_kind(package, name)
}

pub(super) fn macro_kind(package: &Ident, name: &Ident) -> Option<LanguageMacro> {
    if package == "foundation_i18n" {
        return (name == "text").then_some(LanguageMacro::Text);
    }
    if package != "foundation_macros" && package != "foundation_ui_runtime" {
        return None;
    }
    let kind = match name.to_string().as_str() {
        "html" => LanguageMacro::View(package == "foundation_ui_runtime"),
        "html_view" if package == "foundation_macros" => LanguageMacro::View(true),
        "html_add" => LanguageMacro::Placement(Placement::Append),
        "html_add_before" => LanguageMacro::Placement(Placement::Before),
        "html_add_after" => LanguageMacro::Placement(Placement::After),
        "html_swap" => LanguageMacro::Placement(Placement::Swap),
        "html_remove" => LanguageMacro::Placement(Placement::Remove),
        _ => return None,
    };
    Some(kind)
}

impl Scanner<'_> {
    pub(super) fn collect_view(
        &mut self,
        node: &Macro,
        action_view: bool,
    ) -> Result<(), CatalogError> {
        let input = parse_view(node.tokens.clone(), action_view)
            .map_err(|error| self.template_error(node, error))?;
        match input {
            ViewInput::Pure(tree) => self.collect_tree(tree, true),
            ViewInput::WithState { state, tree } => {
                self.visit_expr(&state);
                self.collect_tree(tree, true)
            }
            ViewInput::Receiver {
                context,
                receiver,
                state,
                tree,
            } => {
                self.visit_expr(&context);
                self.visit_expr(&receiver);
                if let Some(state) = &state {
                    self.visit_expr(state);
                }
                let language_aware = action_view || requires_frame(&tree, state.as_ref());
                self.collect_tree(tree, language_aware)
            }
        }
    }

    pub(super) fn collect_placement(
        &mut self,
        node: &Macro,
        kind: Placement,
    ) -> Result<(), CatalogError> {
        let PlacementInput {
            target,
            child,
            context,
            receiver,
            state,
            tree,
        } = parse_placement(node.tokens.clone(), kind)
            .map_err(|error| self.template_error(node, error))?;
        for expression in target
            .iter()
            .chain(&child)
            .chain([&context, &receiver])
            .chain(&state)
        {
            self.visit_expr(expression);
        }
        if let Some(tree) = tree {
            self.collect_tree(tree, true)?;
        }
        Ok(())
    }

    fn template_error(&self, node: &Macro, error: ParseError) -> CatalogError {
        let point = error.span.start();
        let span = if point.line == 1 && point.column == 0 {
            node.span()
        } else {
            error.span
        };
        CatalogError::new(location(self.path, span), error.message)
    }

    fn collect_tree(
        &mut self,
        mut tree: ParsedNode,
        language_aware: bool,
    ) -> Result<(), CatalogError> {
        if language_aware {
            mark_authored_text(&mut tree);
        }
        self.collect_node(&tree)
    }

    fn collect_node(&mut self, node: &ParsedNode) -> Result<(), CatalogError> {
        match node {
            ParsedNode::Element { tag, .. } if is_source_code(tag) => {}
            ParsedNode::Element {
                attrs, children, ..
            } => {
                for attr in attrs {
                    match attr {
                        ParsedAttr::Static {
                            value,
                            span,
                            authored: true,
                            ..
                        } => {
                            self.collect_template_message(value, *span)?;
                        }
                        ParsedAttr::Dynamic { tokens, .. }
                        | ParsedAttr::StaticDynamic { tokens, .. } => {
                            self.collect_rust_block(tokens)?;
                        }
                        _ => {}
                    }
                }
                for child in children {
                    self.collect_node(child)?;
                }
            }
            ParsedNode::AuthoredText(source, span) => {
                self.collect_template_message(source, *span)?;
            }
            ParsedNode::Either {
                condition,
                left,
                right,
            } => {
                self.collect_rust_block(condition)?;
                for child in left.iter().chain(right) {
                    self.collect_node(child)?;
                }
            }
            ParsedNode::Slot(tokens) => self.collect_rust_block(tokens)?,
            ParsedNode::Fragment { exprs } => {
                for expression in exprs {
                    self.collect_rust_block(expression)?;
                }
            }
            ParsedNode::Show { when, content, .. } => {
                self.collect_rust_block(when)?;
                self.collect_rust_block(content)?;
            }
            ParsedNode::For {
                each, key, render, ..
            } => {
                for expression in [each, key, render] {
                    self.collect_rust_block(expression)?;
                }
            }
            ParsedNode::Text(..) | ParsedNode::BranchValue(_) => {}
        }
        Ok(())
    }

    fn collect_rust_block(&mut self, tokens: &TokenStream) -> Result<(), CatalogError> {
        let group = Group::new(Delimiter::Brace, tokens.clone());
        let block =
            syn::parse2::<syn::Block>(TokenStream::from(proc_macro2::TokenTree::Group(group)))
                .map_err(|error| CatalogError::new(location(self.path, error.span()), error))?;
        self.visit_block(&block);
        Ok(())
    }

    fn collect_template_message(&mut self, source: &str, span: Span) -> Result<(), CatalogError> {
        let site = location(self.path, span);
        let required = pattern_arguments(source).map_err(|error| {
            CatalogError::new(
                site.clone(),
                format_args!("malformed template message: {error}"),
            )
        })?;
        if let Some(name) = required.first() {
            return Err(CatalogError::new(
                site,
                format_args!("template message has no argument {name:?}; use foundation_i18n::text! for a complete pattern with arguments"),
            ));
        }
        self.record(
            source.to_owned(),
            KeyKind::Source,
            source.to_owned(),
            Vec::new(),
            span,
        )
    }
}
