//! WHY: Components want to express DOM structure as HTML, but the framework is
//! WASM-first with zero runtime parsing (decision 001) — so the HTML must
//! become Rust code at compile time, with stable element ids (decision 005)
//! and `Part` descriptors marking every dynamic slot.
//!
//! WHAT: The `html!` proc-macro body. Two forms:
//!
//! See the [runnable HTML scenarios](https://github.com/ewe-studios/ewe_platform/blob/master/backends/foundation_macros/docs/scenarios/network-and-view-macros.md).
//!
//! `Either` selects one branch each time Rust builds the template.
//! `Show` and `For` track changes on a live receiver.
//! `primal:onX={h}` binds a handler. A `SignalSetter` supplies its callback identifier through `primal:setter`.
//!
//! HOW: `parser` walks `TokenTree`s into a template tree; `codegen` numbers it
//! (element ids for `Part`s, runtime indexes for the reactive id block) and
//! emits typed `foundation_ui_traits::Html` construction plus, reactively, the
//! operation build + effects. See each submodule's docs for the details.

mod codegen;
pub(crate) mod scoped_css;

use foundation_ui_template::{
    bare_none, parse_placement, parse_view, requires_frame, ParseResult, PlacementInput, ViewInput,
};
use proc_macro2::TokenStream;
use quote::{quote, ToTokens};
use syn::Expr;

use crate::crate_paths::foundation_ui_runtime_path;

pub(crate) use foundation_ui_template::Placement;

fn output(result: ParseResult<TokenStream>) -> TokenStream {
    result.unwrap_or_else(|error| {
        let message = error.message;
        let span = error.span;
        quote::quote_spanned! {span=> compile_error!(#message) }
    })
}

fn state_expr(state: Option<&Expr>) -> TokenStream {
    match state {
        Some(expr) if !bare_none(expr) => quote!(#expr),
        _ => quote!(::core::option::Option::None::<&()>),
    }
}

pub(crate) fn html(input: TokenStream, action_view: bool) -> TokenStream {
    output(template(input, action_view))
}

fn template(input: TokenStream, action_view: bool) -> ParseResult<TokenStream> {
    let (context, receiver, state, tree) = match parse_view(input, action_view)? {
        ViewInput::Pure(tree) => return Ok(codegen::generate_pure(tree, action_view)),
        ViewInput::WithState { state, tree } => {
            let html = codegen::generate_pure(tree, true);
            return Ok(quote! { (#html, #state) });
        }
        ViewInput::Receiver {
            context,
            receiver,
            state,
            tree,
        } => (context, receiver, state, tree),
    };
    let legacy_receiver = !action_view
        && (proc_macro_crate::crate_name("foundation_wasm_ui").is_ok()
            || proc_macro_crate::crate_name("foundation_ui_runtime").is_err());
    if legacy_receiver && !requires_frame(&tree, state.as_ref()) {
        return Ok(codegen::generate_reactive(
            &context.to_token_stream(),
            &receiver.to_token_stream(),
            tree,
        ));
    }
    let runtime = foundation_ui_runtime_path();
    let html = codegen::generate_pure(tree, true);
    let state = state_expr(state.as_ref());
    Ok(quote! { #runtime::view::render(&(#context), &(#receiver), #html, #state)? })
}

pub(crate) fn targeted(input: TokenStream, kind: Placement) -> TokenStream {
    output(placement(input, kind))
}

fn placement(input: TokenStream, kind: Placement) -> ParseResult<TokenStream> {
    let PlacementInput {
        target,
        child,
        context,
        receiver,
        state,
        tree,
    } = parse_placement(input, kind)?;
    let runtime = foundation_ui_runtime_path();
    let target = target.map_or_else(
        || quote!(#runtime::view::Target::Receiving),
        |target| quote!(#target),
    );
    let child = child.map_or_else(
        || quote!(None),
        |anchor| quote!((#anchor).map(#runtime::view::Target::from)),
    );
    let tree = tree.map_or_else(
        || quote!(None),
        |tree| {
            let tree = codegen::generate_pure(tree, true);
            quote!(Some(#tree))
        },
    );
    let variant = match kind {
        Placement::Append => quote!(Append),
        Placement::Before => quote!(Before),
        Placement::After => quote!(After),
        Placement::Swap => quote!(Swap),
        Placement::Remove => quote!(Remove),
    };
    let state = state_expr(state.as_ref());
    Ok(
        quote!(#runtime::view::place(&(#context), &(#receiver), #runtime::view::PlacementKind::#variant,
        #runtime::view::Target::from(#target), #child, #tree, #state)),
    )
}
