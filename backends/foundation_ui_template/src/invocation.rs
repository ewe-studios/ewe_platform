use proc_macro2::{Span, TokenStream, TokenTree};
use syn::{
    parse::{ParseStream, Parser},
    Expr, Token,
};

use super::parser::{self, ParseError, ParseResult, ParsedAttr, ParsedNode};

/// The fields and template in a view macro.
pub enum ViewInput {
    /// A template with no receiver or state.
    Pure(ParsedNode),
    /// A template paired with a state expression.
    WithState { state: Expr, tree: ParsedNode },
    /// A template that builds operations for a receiver.
    Receiver {
        context: Box<Expr>,
        receiver: Box<Expr>,
        state: Option<Expr>,
        tree: ParsedNode,
    },
}

/// The operation an update macro sends to a named target.
#[derive(Clone, Copy)]
pub enum Placement {
    Append,
    Before,
    After,
    Swap,
    Remove,
}

/// The fields and optional template in an update macro.
pub struct PlacementInput {
    pub target: Option<Expr>,
    pub child: Option<Expr>,
    pub context: Expr,
    pub receiver: Expr,
    pub state: Option<Expr>,
    pub tree: Option<ParsedNode>,
}

/// Parses a call to the view macros.
///
/// # Errors
///
/// Returns the location and cause of invalid arguments or template syntax.
pub fn parse_view(input: TokenStream, action_view: bool) -> ParseResult<ViewInput> {
    if input.is_empty() || starts_template(&input) {
        let tree = parser::parse_template(input)?;
        reject_unbound_marker(&tree)?;
        return Ok(ViewInput::Pure(tree));
    }
    let (fields, input) = fields(input)?;
    if let [Expr::Assign(binding)] = fields.as_slice() {
        if action_view
            && matches!(binding.left.as_ref(), Expr::Path(key) if key.path.is_ident("state"))
            && !input.is_empty()
        {
            return Ok(ViewInput::WithState {
                state: (*binding.right).clone(),
                tree: parser::parse_template(input)?,
            });
        }
    }
    let [context, receiver, state @ ..] = fields.as_slice() else {
        return Err(form_error());
    };
    if state.len() > 1 || input.is_empty() {
        return Err(form_error());
    }
    let tree = parser::parse_template(input)?;
    let state = state.first();
    if state.is_none_or(bare_none) {
        reject_unbound_marker(&tree)?;
    }
    Ok(ViewInput::Receiver {
        context: Box::new(context.clone()),
        receiver: Box::new(receiver.clone()),
        state: state.cloned(),
        tree,
    })
}

/// Parses a call to a named placement macro.
///
/// # Errors
///
/// Returns the location and cause of invalid arguments or template syntax.
pub fn parse_placement(input: TokenStream, kind: Placement) -> ParseResult<PlacementInput> {
    let (fields, template) = fields(input)?;
    let (target, child, context, receiver, state) = match (kind, fields.as_slice()) {
        (Placement::Before | Placement::After, [target, anchor, context, receiver, rest @ ..])
            if rest.len() <= 1 =>
        {
            (
                Some(target),
                (!bare_none(anchor)).then_some(anchor),
                context,
                receiver,
                rest.first(),
            )
        }
        (Placement::Append, [context, receiver]) => (None, None, context, receiver, None),
        (Placement::Append, [context, receiver, state])
            if bare_none(state)
                || matches!(state, Expr::Call(call) if matches!(call.func.as_ref(), Expr::Path(path) if path.path.is_ident("Some"))) =>
        {
            (None, None, context, receiver, Some(state))
        }
        (Placement::Remove, [target, context, receiver]) if template.is_empty() => {
            (Some(target), None, context, receiver, None)
        }
        (Placement::Append | Placement::Swap, [target, context, receiver, rest @ ..])
            if rest.len() <= 1 =>
        {
            (Some(target), None, context, receiver, rest.first())
        }
        _ => {
            return Err(ParseError::new(
                Span::call_site(),
                "invalid arguments for targeted html macro",
            ));
        }
    };
    let tree = if matches!(kind, Placement::Remove) {
        None
    } else {
        let tree = parser::parse_template(template)?;
        if state.is_none_or(bare_none) {
            reject_unbound_marker(&tree)?;
        }
        Some(tree)
    };
    Ok(PlacementInput {
        target: target.cloned(),
        child: child.cloned(),
        context: context.clone(),
        receiver: receiver.clone(),
        state: state.cloned(),
        tree,
    })
}

fn starts_template(input: &TokenStream) -> bool {
    matches!(input.clone().into_iter().next(), Some(TokenTree::Punct(p)) if p.as_char() == '<')
}

fn fields(input: TokenStream) -> ParseResult<(Vec<Expr>, TokenStream)> {
    (|input: ParseStream<'_>| {
        let mut fields = Vec::new();
        while !input.is_empty() && !input.peek(Token![<]) {
            fields.push(input.parse::<Expr>()?);
            if input.is_empty() {
                break;
            }
            input.parse::<Token![,]>()?;
        }
        Ok((fields, input.parse::<TokenStream>()?))
    })
    .parse2(input)
    .map_err(|error| ParseError::new(error.span(), error.to_string()))
}

/// Reports whether an expression is the bare `None` name.
#[must_use]
pub fn bare_none(expr: &Expr) -> bool {
    matches!(expr, Expr::Path(path) if path.path.is_ident("None"))
}

/// Reports whether a receiver call requires frame generation.
#[must_use]
pub fn requires_frame(tree: &ParsedNode, state: Option<&Expr>) -> bool {
    !state.is_none_or(bare_none) || needs_view(tree)
}

fn needs_view(node: &ParsedNode) -> bool {
    match node {
        ParsedNode::Either { left, right, .. } => left.iter().chain(right).any(needs_view),
        ParsedNode::Element {
            tag,
            attrs,
            children,
            ..
        } => {
            parser::core_tag(tag)
                || attrs.iter().any(|attr| {
                    matches!(attr, ParsedAttr::StateMarker(_) | ParsedAttr::Action { .. })
                })
                || children.iter().any(needs_view)
        }
        _ => false,
    }
}

fn state_marker(node: &ParsedNode) -> Option<Span> {
    if let ParsedNode::Either { left, right, .. } = node {
        return left.iter().chain(right).find_map(state_marker);
    }
    let ParsedNode::Element {
        attrs, children, ..
    } = node
    else {
        return None;
    };
    attrs
        .iter()
        .find_map(|attr| match attr {
            ParsedAttr::StateMarker(span) => Some(*span),
            _ => None,
        })
        .or_else(|| children.iter().find_map(state_marker))
}

fn reject_unbound_marker(tree: &ParsedNode) -> ParseResult<()> {
    if let Some(span) = state_marker(tree) {
        return Err(ParseError::new(
            span,
            "html!: primal::state requires component state",
        ));
    }
    Ok(())
}

fn form_error() -> ParseError {
    ParseError::new(
        Span::call_site(),
        "html!: expected `ctx, receiver, <template>` or `ctx, receiver, Some(&state), <template>`",
    )
}
