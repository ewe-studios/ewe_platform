//! Turns a typed action function into a value that the host can register.

use proc_macro2::TokenStream;
use quote::quote;
use syn::{
    ext::IdentExt, parse::Parser, punctuated::Punctuated, Error, FnArg, GenericArgument, Ident,
    ImplItem, Item, ItemFn, ItemImpl, LitStr, Pat, PatType, PathArguments, ReturnType, Signature,
    Token, Type, TypeReference,
};

use crate::crate_paths::foundation_ui_runtime_path;

pub fn expand(attr: TokenStream, item: TokenStream) -> TokenStream {
    expand_checked(attr, item).unwrap_or_else(Error::into_compile_error)
}

pub fn view_defaults(attr: TokenStream, item: TokenStream) -> TokenStream {
    view_defaults_checked(attr, item).unwrap_or_else(Error::into_compile_error)
}

fn view_defaults_checked(attr: TokenStream, item: TokenStream) -> syn::Result<TokenStream> {
    let mut name = None::<LitStr>;
    syn::meta::parser(|meta| {
        if !meta.path.is_ident("name") {
            return Err(meta.error("expected name = \"...\""));
        }
        if name.is_some() {
            return Err(meta.error("the view name is specified more than once"));
        }
        name = Some(meta.value()?.parse()?);
        Ok(())
    })
    .parse2(attr)?;

    let mut implementation: ItemImpl = syn::parse2(item)?;
    let platform = implementation
        .trait_
        .as_ref()
        .and_then(|(_, path, _)| path.segments.last());
    if platform.is_none_or(|segment| segment.ident != "RenderPlatform") {
        return Err(Error::new_spanned(
            &implementation,
            "#[view_defaults] requires an implementation of RenderPlatform",
        ));
    }

    let explicit_name = implementation
        .items
        .iter()
        .any(|item| matches!(item, ImplItem::Const(item) if item.ident == "NAME"));
    if let (true, Some(name)) = (explicit_name, &name) {
        return Err(Error::new_spanned(
            name,
            "specify the view name with either name or const NAME",
        ));
    }
    if !explicit_name {
        let name = match name {
            Some(name) => name,
            None => {
                let Type::Path(path) = implementation.self_ty.as_ref() else {
                    return Err(Error::new_spanned(
                        &implementation.self_ty,
                        "specify name for a view without a named type",
                    ));
                };
                let ident = &path
                    .path
                    .segments
                    .last()
                    .expect("type path has a segment")
                    .ident;
                let value = crate::connectrpc_service::to_snake_case(&ident.unraw().to_string());
                LitStr::new(&value.to_lowercase(), ident.span())
            }
        };
        implementation.items.push(syn::parse_quote!(
            const NAME: &'static str = #name;
        ));
    }

    let has_type = |name: &str, items: &[ImplItem]| {
        items
            .iter()
            .any(|item| matches!(item, ImplItem::Type(item) if item.ident == name))
    };
    if !has_type("State", &implementation.items) {
        implementation.items.push(syn::parse_quote!(
            type State = ();
        ));
    }
    if !has_type("Input", &implementation.items) {
        implementation.items.push(syn::parse_quote!(
            type Input = ::std::string::String;
        ));
    }
    Ok(quote!(#implementation))
}

fn expand_checked(attr: TokenStream, item: TokenStream) -> syn::Result<TokenStream> {
    let runtime = foundation_ui_runtime_path();
    let (origin, scope, selector) = limits(attr, &runtime)?;
    let Item::Fn(function) = syn::parse2(item.clone())? else {
        return Err(Error::new_spanned(
            item,
            "#[action] can only be used on a function",
        ));
    };
    let ItemFn {
        attrs,
        vis,
        sig,
        block,
    } = function;
    let [context, event] = parameters(&sig)?;
    let Type::Reference(TypeReference {
        lifetime: None,
        mutability: None,
        elem: context_type,
        ..
    }) = &*context.ty
    else {
        return Err(Error::new_spanned(
            &context.ty,
            "the first parameter of an action must be a shared reference, for example &Context",
        ));
    };
    let (state, input) = interaction_types(&event.ty).ok_or_else(|| {
        Error::new_spanned(
            &event.ty,
            "the second parameter must be `Interaction<State>` or `Interaction<State, Input>`",
        )
    })?;
    let input = input.map_or_else(|| quote!(::std::string::String), |typ| quote!(#typ));
    let ReturnType::Type(_, result) = &sig.output else {
        return Err(Error::new_spanned(
            &sig,
            "an action must return `Result<(), ErrorTrace<ActionError>>`",
        ));
    };
    let name = &sig.ident;
    let action_name = name.unraw().to_string();
    let context_name = &context.pat;
    let event_type = &event.ty;
    let gates_and_lints = attrs
        .iter()
        .filter(|attr| {
            attr.path().is_ident("cfg")
                || attr.path().is_ident("allow")
                || attr.path().is_ident("warn")
                || attr.path().is_ident("deny")
                || attr.path().is_ident("forbid")
        })
        .collect::<Vec<_>>();

    Ok(quote! {
        #(#attrs)*
        #[allow(non_camel_case_types)]
        #[derive(Clone, Copy, Debug, Default)]
        #vis struct #name;

        #(#gates_and_lints)*
        const _: ::core::marker::PhantomData<fn(&#context_type, #event_type) -> #result> =
            ::core::marker::PhantomData;

        #(#gates_and_lints)*
        impl #runtime::action::Action<#input> for #name {
            const NAME: &'static str = #action_name;
            type State = #state;
            const IMPLEMENTED: bool = #runtime::#selector!(@enabled);

            fn origin() -> ::core::option::Option<#runtime::action::Origin> { #origin }
            fn scope() -> #runtime::action::Scope { #scope }

            #runtime::#selector! { @items
            fn call<'__action>(&'__action self, #context_name: &'__action #context_type, #event)
                -> #runtime::action::ActionFuture<'__action>
            {
                ::std::boxed::Box::pin(async move {
                    ::core::convert::identity::<#result>((async move #block).await)
                })
            }
            }
        }
    })
}

fn limits(
    attr: TokenStream,
    runtime: &TokenStream,
) -> syn::Result<(TokenStream, TokenStream, Ident)> {
    let invalid = |tokens: &TokenStream| {
        Error::new_spanned(
            tokens,
            format!(
                "unknown action limit `{tokens}`; use `server` or `host`, then `web`, `mobile`, or `desktop`"
            ),
        )
    };
    let tokens = attr.clone();
    let args = Punctuated::<Ident, Token![,]>::parse_terminated
        .parse2(attr)
        .map_err(|_| invalid(&tokens))?;
    let origin = match args.first() {
        None => quote!(::core::option::Option::None),
        Some(value) if value == "server" => {
            quote!(::core::option::Option::Some(#runtime::action::Origin::Server))
        }
        Some(value) if value == "host" => {
            quote!(::core::option::Option::Some(#runtime::action::Origin::Host))
        }
        Some(value) => return Err(invalid(&quote!(#value))),
    };
    let scope = match args.get(1) {
        None => quote!(#runtime::action::Scope::All),
        Some(value) if value == "web" => quote!(#runtime::action::Scope::Web),
        Some(value) if value == "mobile" => quote!(#runtime::action::Scope::Mobile),
        Some(value) if value == "desktop" => quote!(#runtime::action::Scope::Desktop),
        Some(value) => return Err(invalid(&quote!(#value))),
    };
    if let Some(extra) = args.get(2) {
        return Err(Error::new_spanned(
            extra,
            "#[action] takes at most an origin and a scope",
        ));
    }
    if args.trailing_punct() {
        return Err(invalid(&tokens));
    }
    let selector = match args.first().map(Ident::to_string).as_deref() {
        Some("server") => "__ewe_action_server",
        Some("host") => match args.get(1).map(Ident::to_string).as_deref() {
            Some("web") => "__ewe_action_browser",
            Some("mobile") => "__ewe_action_mobile",
            Some("desktop") => "__ewe_action_desktop",
            _ => "__ewe_action_host",
        },
        _ => "__ewe_action_all",
    };
    Ok((
        origin,
        scope,
        Ident::new(selector, proc_macro2::Span::call_site()),
    ))
}

fn parameters(sig: &Signature) -> syn::Result<[&PatType; 2]> {
    if sig.asyncness.is_none() {
        return Err(Error::new_spanned(
            sig.fn_token,
            "#[action] needs an `async fn`",
        ));
    }
    let qualifier = sig
        .constness
        .map(|token| quote!(#token))
        .or_else(|| sig.unsafety.map(|token| quote!(#token)))
        .or_else(|| sig.abi.as_ref().map(|abi| quote!(#abi)));
    if let Some(token) = qualifier {
        return Err(Error::new_spanned(
            token,
            "an action cannot be `const`, `unsafe` or `extern`",
        ));
    }
    if !sig.generics.params.is_empty() {
        return Err(Error::new_spanned(
            &sig.generics,
            "an action cannot have generic parameters",
        ));
    }
    if let Some(clause) = &sig.generics.where_clause {
        return Err(Error::new_spanned(
            clause,
            "an action cannot have generic parameters",
        ));
    }
    if let Some(receiver) = sig.receiver() {
        return Err(Error::new_spanned(
            receiver,
            "an action is a free function; it cannot take self",
        ));
    }
    let mut args = sig.inputs.iter();
    let (Some(FnArg::Typed(context)), Some(FnArg::Typed(event)), None, None) =
        (args.next(), args.next(), args.next(), &sig.variadic)
    else {
        let span = sig.paren_token.span.join();
        return Err(Error::new(
            span,
            "an action takes two parameters: a context reference and an Interaction<T>",
        ));
    };
    for arg in [context, event] {
        if !matches!(&*arg.pat, Pat::Ident(pat) if pat.by_ref.is_none() && pat.subpat.is_none()) {
            return Err(Error::new_spanned(
                &arg.pat,
                "an action parameter must be a plain name",
            ));
        }
    }
    Ok([context, event])
}

fn interaction_types(event: &Type) -> Option<(&Type, Option<&Type>)> {
    let Type::Path(event) = event else {
        return None;
    };
    let segment = event.path.segments.last()?;
    if segment.ident != "Interaction" {
        return None;
    }
    let PathArguments::AngleBracketed(arguments) = &segment.arguments else {
        return None;
    };
    let mut args = arguments.args.iter();
    match (args.next(), args.next(), args.next()) {
        (Some(GenericArgument::Type(state)), None, None) => Some((state, None)),
        (Some(GenericArgument::Type(state)), Some(GenericArgument::Type(input)), None) => {
            Some((state, Some(input)))
        }
        _ => None,
    }
}
