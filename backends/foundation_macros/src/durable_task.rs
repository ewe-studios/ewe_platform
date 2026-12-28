//! Procedural macro `#[valtron::durable_task]` for durable task functions.
//!
//! This macro keeps the original asynchronous function callable in the value namespace.
//! It emits a same-named braced struct in the type namespace that implements `DurableTask`.

use proc_macro2::{Span, TokenStream};
use quote::quote;
use syn::parse::Parser;

use crate::crate_paths::foundation_core_path;

/// Parsed optional attributes for `#[valtron::durable_task]`.
struct DurableTaskArgs {
    name: Option<(String, Span)>,
    version: Option<(String, Span)>,
}

/// Entry point for `#[valtron::durable_task]`.
pub(crate) fn durable_task(attr: TokenStream, item: TokenStream) -> TokenStream {
    let args = match parse_args(attr) {
        Ok(args) => args,
        Err(err) => return err.to_compile_error(),
    };
    let func = match syn::parse2::<syn::ItemFn>(item) {
        Ok(func) => func,
        Err(err) => return err.to_compile_error(),
    };
    expand(&args, &func).unwrap_or_else(|err| err.to_compile_error())
}

/// Parses optional `name = "..."` and `version = "..."` attribute arguments.
fn parse_args(attr: TokenStream) -> syn::Result<DurableTaskArgs> {
    let mut name: Option<(String, Span)> = None;
    let mut version: Option<(String, Span)> = None;

    if attr.is_empty() {
        return Ok(DurableTaskArgs { name, version });
    }

    let parser = syn::meta::parser(|meta| {
        if meta.path.is_ident("name") {
            if name.is_some() {
                return Err(meta.error("duplicate `name` attribute in #[durable_task]"));
            }
            let value: syn::LitStr = meta.value()?.parse()?;
            name = Some((value.value(), value.span()));
            Ok(())
        } else if meta.path.is_ident("version") {
            if version.is_some() {
                return Err(meta.error("duplicate `version` attribute in #[durable_task]"));
            }
            let value: syn::LitStr = meta.value()?.parse()?;
            version = Some((value.value(), value.span()));
            Ok(())
        } else {
            Err(meta.error("unknown #[durable_task] attribute; expected `name` or `version`"))
        }
    });

    parser.parse2(attr)?;
    Ok(DurableTaskArgs { name, version })
}

/// Validates an action name string at compile time.
fn validate_action_name(value: &str, span: Span) -> syn::Result<()> {
    if value.trim().is_empty() {
        return Err(syn::Error::new(
            span,
            "#[durable_task] `name` must not be empty or whitespace",
        ));
    }
    if value
        .chars()
        .any(|ch| ch == '.' || ch == ':' || ch.is_whitespace() || ch.is_control())
    {
        return Err(syn::Error::new(
            span,
            "#[durable_task] `name` must not contain `.`, `:`, whitespace, or control characters",
        ));
    }
    Ok(())
}

/// Validates a version string at compile time.
fn validate_version(value: &str, span: Span) -> syn::Result<()> {
    if value.trim().is_empty() || value != value.trim() {
        return Err(syn::Error::new(
            span,
            "#[durable_task] `version` must be nonempty trimmed text",
        ));
    }
    Ok(())
}

/// Validates the annotated function and emits the braced `DurableTask` struct.
fn expand(args: &DurableTaskArgs, func: &syn::ItemFn) -> syn::Result<TokenStream> {
    if func.sig.asyncness.is_none() {
        return Err(syn::Error::new_spanned(
            &func.sig,
            "#[durable_task] requires an `async fn`",
        ));
    }
    if !func.sig.generics.params.is_empty() || func.sig.generics.where_clause.is_some() {
        return Err(syn::Error::new_spanned(
            &func.sig.generics,
            "#[durable_task] does not support generic functions or where clauses",
        ));
    }
    if func.sig.inputs.len() != 2 {
        return Err(syn::Error::new_spanned(
            &func.sig.inputs,
            "#[durable_task] requires two arguments: `(ctx: TaskContext, payload: PromisePayload)`",
        ));
    }
    for input in &func.sig.inputs {
        if matches!(input, syn::FnArg::Receiver(_)) {
            return Err(syn::Error::new_spanned(
                input,
                "#[durable_task] does not support `self` receivers",
            ));
        }
    }
    if matches!(func.sig.output, syn::ReturnType::Default) {
        return Err(syn::Error::new_spanned(
            &func.sig,
            "#[durable_task] must return `Result<PromisePayload, PromisePayload>`",
        ));
    }

    let fn_ident = &func.sig.ident;
    let vis = &func.vis;

    let (action_name, action_span) = match &args.name {
        Some((value, span)) => (value.clone(), *span),
        None => (fn_ident.to_string(), fn_ident.span()),
    };
    validate_action_name(&action_name, action_span)?;

    let (version, version_span) = match &args.version {
        Some((value, span)) => (value.clone(), *span),
        None => (String::from("0.0.1"), fn_ident.span()),
    };
    validate_version(&version, version_span)?;

    let fc = foundation_core_path();

    Ok(quote! {
        #func

        #[allow(non_camel_case_types)]
        #[derive(Clone, Copy, Debug, Default)]
        #vis struct #fn_ident {}

        impl #fn_ident {
            /// Returns the action name for this durable task.
            pub const ACTION_NAME: &'static str = #action_name;

            /// Returns the version string for this durable task.
            pub const VERSION: &'static str = #version;

            /// Creates a new handle for this durable task.
            #[must_use]
            pub const fn new() -> Self {
                Self {}
            }
        }

        impl #fc::durable::promises::DurableTask for #fn_ident {
            fn action_name(&self) -> &str {
                Self::ACTION_NAME
            }

            fn version(&self) -> &str {
                Self::VERSION
            }

            fn run(
                &self,
                ctx: #fc::durable::promises::TaskContext,
                payload: #fc::durable::promises::PromisePayload,
            ) -> #fc::durable::promises::TaskRunFuture<'_> {
                ::std::boxed::Box::pin(#fn_ident(ctx, payload))
            }
        }
    })
}
