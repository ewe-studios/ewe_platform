use proc_macro2::{Span, TokenStream};
use proc_macro_crate::{crate_name, FoundCrate};
use quote::quote;
use syn::parse::{Parse, ParseStream};
use syn::{braced, Ident, ItemFn, LitStr, Token};

use crate::mcp_tool::{self, McpToolAttr};

struct HttpRouteAttr {
    path: LitStr,
    mcp: Option<McpToolAttr>,
}

impl Parse for HttpRouteAttr {
    fn parse(input: ParseStream<'_>) -> syn::Result<Self> {
        let path: LitStr = input.parse()?;
        let mut mcp: Option<McpToolAttr> = None;

        while input.peek(Token![,]) {
            let _comma: Token![,] = input.parse()?;
            if input.is_empty() {
                break;
            }
            let key: Ident = input.parse()?;
            let _eq: Token![=] = input.parse()?;
            if key == "mcp" {
                if mcp.is_some() {
                    return Err(syn::Error::new(key.span(), "duplicate `mcp` attribute"));
                }
                let content;
                braced!(content in input);
                mcp = Some(content.parse()?);
            } else {
                return Err(syn::Error::new(
                    key.span(),
                    format!("unknown route attribute `{key}`; expected `mcp`"),
                ));
            }
        }

        if !input.is_empty() {
            return Err(input.error("unexpected trailing tokens in route attribute"));
        }

        Ok(Self { path, mcp })
    }
}

pub fn expand(method: &str, attr: TokenStream, item: TokenStream) -> syn::Result<TokenStream> {
    let route_attr: HttpRouteAttr = syn::parse2(attr)?;
    let path = &route_attr.path;
    if !path.value().starts_with('/') {
        return Err(syn::Error::new(
            path.span(),
            "expected an absolute route path",
        ));
    }
    let function: ItemFn = syn::parse2(item)?;
    let sig = &function.sig;
    if sig.inputs.len() != 3 || !sig.generics.params.is_empty() {
        return Err(syn::Error::new_spanned(
            sig,
            "expected a function with context, request, and connection arguments",
        ));
    }
    let name = &sig.ident;
    let vis = &function.vis;
    let attrs = &function.attrs;
    let gates: Vec<_> = attrs
        .iter()
        .filter(|attr| attr.path().is_ident("cfg"))
        .collect();
    let method_ident = Ident::new(method, Span::call_site());
    let package = match crate_name("foundation_http") {
        Ok(FoundCrate::Name(alias)) => alias,
        _ => "foundation_http".to_owned(),
    };
    let package = Ident::new(&package, Span::call_site());
    let mut inner = sig.clone();
    inner.ident = Ident::new("__http_route_body", sig.ident.span());
    let body = &function.block;
    let call = quote!(__http_route_body(ctx, request, connection));
    let result = if sig.asyncness.is_some() {
        quote!(::#package::ConnectionResult::Async(::std::boxed::Box::pin(#call)))
    } else {
        call
    };
    let (mcp_route_method, mcp_impl) = match &route_attr.mcp {
        Some(mcp_attr) => (
            quote! {
                fn mcp_tool(
                    &self,
                ) -> ::core::option::Option<
                    ::std::sync::Arc<dyn ::#package::foundation_mcp::McpTool>,
                > {
                    ::core::option::Option::Some(::std::sync::Arc::new(Self))
                }
            },
            mcp_tool::emit_http_route_mcp_impl(&package, name, &gates, method, path, mcp_attr)?,
        ),
        None => (quote!(), quote!()),
    };
    Ok(quote! {
        #(#attrs)*
        #[allow(non_camel_case_types)]
        #vis struct #name;

        #(#gates)*
        impl ::#package::Route for #name {
            const METHOD: ::#package::SimpleMethod = ::#package::SimpleMethod::#method_ident;
            const PATH: &'static str = #path;
            #mcp_route_method
        }

        #(#gates)*
        impl ::#package::Serve for #name {
            fn serve(
                &self,
                ctx: ::#package::Ctx,
                request: ::#package::SimpleIncomingRequest,
                connection: ::#package::SharedByteBufferStream<::#package::RawStream>,
            ) -> ::#package::ConnectionResult {
                #inner #body
                #result
            }
        }

        #mcp_impl
    })
}
