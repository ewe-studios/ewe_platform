use proc_macro2::{Span, TokenStream};
use proc_macro_crate::{crate_name, FoundCrate};
use quote::{format_ident, quote};
use serde_json::Value;
use syn::parse::{Parse, ParseStream};
use syn::{Expr, ExprLit, FnArg, Ident, Item, ItemFn, ItemStruct, Lit, LitStr, PatType, Token, Type};

/// Parsed key-value arguments for `#[mcp_tool(...)]` and `mcp = { ... }` in HTTP route macros.
pub struct McpToolAttr {
    pub name: Option<LitStr>,
    pub version: LitStr,
    pub description: LitStr,
    pub schema: Option<Expr>,
    pub output_schema: Option<Expr>,
}

impl Parse for McpToolAttr {
    fn parse(input: ParseStream<'_>) -> syn::Result<Self> {
        let mut name: Option<LitStr> = None;
        let mut version: Option<LitStr> = None;
        let mut description: Option<LitStr> = None;
        let mut schema: Option<Expr> = None;
        let mut output_schema: Option<Expr> = None;

        while !input.is_empty() {
            let key: Ident = input.parse()?;
            let _eq: Token![=] = input.parse()?;
            match key.to_string().as_str() {
                "name" => {
                    if name.is_some() {
                        return Err(syn::Error::new(key.span(), "duplicate `name` attribute"));
                    }
                    let lit: LitStr = input.parse()?;
                    if lit.value().trim().is_empty() {
                        return Err(syn::Error::new(lit.span(), "`name` must not be empty"));
                    }
                    name = Some(lit);
                }
                "version" => {
                    if version.is_some() {
                        return Err(syn::Error::new(key.span(), "duplicate `version` attribute"));
                    }
                    let lit: LitStr = input.parse()?;
                    if lit.value().trim().is_empty() {
                        return Err(syn::Error::new(lit.span(), "`version` must not be empty"));
                    }
                    version = Some(lit);
                }
                "description" => {
                    if description.is_some() {
                        return Err(syn::Error::new(
                            key.span(),
                            "duplicate `description` attribute",
                        ));
                    }
                    let lit: LitStr = input.parse()?;
                    if lit.value().trim().is_empty() {
                        return Err(syn::Error::new(
                            lit.span(),
                            "`description` must not be empty",
                        ));
                    }
                    description = Some(lit);
                }
                "schema" => {
                    if schema.is_some() {
                        return Err(syn::Error::new(key.span(), "duplicate `schema` attribute"));
                    }
                    schema = Some(input.parse()?);
                }
                "output_schema" => {
                    if output_schema.is_some() {
                        return Err(syn::Error::new(
                            key.span(),
                            "duplicate `output_schema` attribute",
                        ));
                    }
                    output_schema = Some(input.parse()?);
                }
                other => {
                    return Err(syn::Error::new(
                        key.span(),
                        format!(
                            "unknown MCP attribute `{other}`; expected `name`, `version`, `description`, `schema`, or `output_schema`"
                        ),
                    ));
                }
            }

            if input.peek(Token![,]) {
                let _comma: Token![,] = input.parse()?;
            } else if !input.is_empty() {
                return Err(input.error("expected `,` between MCP attributes"));
            }
        }

        let version = version.ok_or_else(|| {
            syn::Error::new(
                Span::call_site(),
                "missing required `version = \"...\"` attribute",
            )
        })?;
        let description = description.ok_or_else(|| {
            syn::Error::new(
                Span::call_site(),
                "missing required `description = \"...\"` attribute",
            )
        })?;

        Ok(Self {
            name,
            version,
            description,
            schema,
            output_schema,
        })
    }
}

fn mcp_crate_path() -> TokenStream {
    match crate_name("foundation_mcp") {
        Ok(FoundCrate::Itself) => quote!(crate),
        Ok(FoundCrate::Name(name)) => {
            let ident = Ident::new(&name, Span::call_site());
            quote!(::#ident)
        }
        Err(_) => quote!(::foundation_mcp),
    }
}

fn schema_crate_path(mcp_crate: &TokenStream) -> TokenStream {
    match crate_name("foundation_jsonschema") {
        Ok(FoundCrate::Itself) => quote!(crate),
        Ok(FoundCrate::Name(name)) => {
            let ident = Ident::new(&name, Span::call_site());
            quote!(::#ident)
        }
        Err(_) => quote!(#mcp_crate),
    }
}

/// Expands `#[mcp_tool(...)]` on either a standalone function or a struct.
pub fn expand(attr: TokenStream, item: TokenStream) -> syn::Result<TokenStream> {
    let parsed_attr: McpToolAttr = syn::parse2(attr)?;
    let parsed_item: Item = syn::parse2(item)?;

    match parsed_item {
        Item::Fn(function) => expand_fn(&parsed_attr, &function),
        Item::Struct(item_struct) => expand_struct(&parsed_attr, &item_struct),
        other => Err(syn::Error::new_spanned(
            other,
            "#[mcp_tool] can only be applied to a function or struct",
        )),
    }
}

/// Emits `impl McpTool` for an HTTP route struct generated by `#[http_get(..., mcp = { ... })]`.
pub fn emit_http_route_mcp_impl(
    http_package: &Ident,
    struct_ident: &Ident,
    gates: &[&syn::Attribute],
    method_str: &str,
    path_lit: &LitStr,
    attr: &McpToolAttr,
) -> syn::Result<TokenStream> {
    let mcp_crate = quote!(::#http_package::foundation_mcp);
    let schema_crate = quote!(::#http_package::foundation_mcp);
    let tool_name = attr
        .name
        .as_ref()
        .map_or_else(|| struct_ident.to_string(), LitStr::value);
    let version = &attr.version;
    let description = &attr.description;

    let (input_defs, input_ref) =
        build_default_input_schema(attr.schema.as_ref(), &schema_crate)?;
    let (output_defs, output_ref) =
        build_output_schema(attr.output_schema.as_ref(), &schema_crate)?;

    let path_str = path_lit.value();
    Ok(quote! {
        #(#gates)*
        impl #mcp_crate::McpTool for #struct_ident {
            fn meta(&self) -> #mcp_crate::McpToolMeta {
                #input_defs
                #output_defs
                #mcp_crate::McpToolMeta::new_static(
                    #tool_name,
                    #version,
                    #description,
                    #input_ref,
                    #output_ref,
                )
            }

            fn call(
                &self,
                ctx: #mcp_crate::Ctx,
                args: ::serde_json::Value,
            ) -> #mcp_crate::BoxFuture<'_, #mcp_crate::McpResult<#mcp_crate::McpToolOutput>> {
                ::std::boxed::Box::pin(async move {
                    if let ::core::option::Option::Some(dispatcher) =
                        ctx.get::<#mcp_crate::McpRouteDispatcher>()
                    {
                        dispatcher.invoke_route(ctx, #method_str, #path_str, args).await
                    } else {
                        ::core::result::Result::Err(#mcp_crate::ErrorTrace::new(
                            #mcp_crate::McpError::ToolExecution {
                                tool: ::std::string::String::from(#tool_name),
                                message: ::std::string::String::from(
                                    concat!(
                                        "no McpRouteDispatcher installed in Ctx for HTTP route ",
                                        #method_str,
                                        " ",
                                        #path_str
                                    )
                                ),
                            },
                        ))
                    }
                })
            }
        }
    })
}

fn expand_struct(attr: &McpToolAttr, item_struct: &ItemStruct) -> syn::Result<TokenStream> {
    let mcp_crate = mcp_crate_path();
    let schema_crate = schema_crate_path(&mcp_crate);
    let ident = &item_struct.ident;
    let gates: Vec<_> = item_struct
        .attrs
        .iter()
        .filter(|a| a.path().is_ident("cfg"))
        .collect();
    let tool_name = attr
        .name
        .as_ref()
        .map_or_else(|| ident.to_string(), LitStr::value);
    let version = &attr.version;
    let description = &attr.description;

    let (input_defs, input_ref) =
        build_default_input_schema(attr.schema.as_ref(), &schema_crate)?;
    let (output_defs, output_ref) =
        build_output_schema(attr.output_schema.as_ref(), &schema_crate)?;

    Ok(quote! {
        #item_struct

        #(#gates)*
        impl #mcp_crate::McpTool for #ident {
            fn meta(&self) -> #mcp_crate::McpToolMeta {
                #input_defs
                #output_defs
                #mcp_crate::McpToolMeta::new_static(
                    #tool_name,
                    #version,
                    #description,
                    #input_ref,
                    #output_ref,
                )
            }

            fn call(
                &self,
                ctx: #mcp_crate::Ctx,
                args: ::serde_json::Value,
            ) -> #mcp_crate::BoxFuture<'_, #mcp_crate::McpResult<#mcp_crate::McpToolOutput>> {
                ::std::boxed::Box::pin(async move {
                    if let ::core::option::Option::Some(dispatcher) =
                        ctx.get::<#mcp_crate::McpRouteDispatcher>()
                    {
                        dispatcher.invoke_route(ctx, "MCP", #tool_name, args).await
                    } else {
                        ::core::result::Result::Err(#mcp_crate::ErrorTrace::new(
                            #mcp_crate::McpError::ToolExecution {
                                tool: ::std::string::String::from(#tool_name),
                                message: ::std::string::String::from(
                                    concat!(
                                        "no McpRouteDispatcher installed in Ctx for struct tool ",
                                        #tool_name
                                    )
                                ),
                            },
                        ))
                    }
                })
            }
        }
    })
}

fn build_default_input_schema(
    schema: Option<&Expr>,
    schema_crate: &TokenStream,
) -> syn::Result<(TokenStream, TokenStream)> {
    if let Some(expr) = schema {
        return build_schema_expr(expr, schema_crate, "__MCP_IN");
    }
    let def = quote!(
        static __MCP_IN_ROOT: #schema_crate::ConstSchema = #schema_crate::ConstSchema::object();
    );
    Ok((def, quote!(&__MCP_IN_ROOT)))
}

fn build_output_schema(
    output_schema: Option<&Expr>,
    schema_crate: &TokenStream,
) -> syn::Result<(TokenStream, TokenStream)> {
    if let Some(expr) = output_schema {
        let (defs, expr_ref) = build_schema_expr(expr, schema_crate, "__MCP_OUT")?;
        return Ok((defs, quote!(::core::option::Option::Some(#expr_ref))));
    }
    Ok((quote!(), quote!(::core::option::Option::None)))
}

fn extract_fn_second_arg_type(sig: &syn::Signature) -> syn::Result<Option<&Type>> {
    if !sig.generics.params.is_empty() {
        return Err(syn::Error::new_spanned(
            &sig.generics,
            "#[mcp_tool] functions cannot declare generic parameters",
        ));
    }

    let args_len = sig.inputs.len();
    if args_len != 1 && args_len != 2 {
        return Err(syn::Error::new_spanned(
            &sig.inputs,
            "#[mcp_tool] function must accept `(ctx: Ctx)` or `(ctx: Ctx, args: T)`",
        ));
    }

    if args_len == 1 {
        return Ok(None);
    }

    match &sig.inputs[1] {
        FnArg::Typed(PatType { ty, .. }) => Ok(Some(ty.as_ref())),
        FnArg::Receiver(r) => Err(syn::Error::new_spanned(
            r,
            "#[mcp_tool] standalone functions cannot take `self`",
        )),
    }
}

fn build_fn_input_schema(
    schema: Option<&Expr>,
    second_arg_ty: Option<&Type>,
    schema_crate: &TokenStream,
) -> syn::Result<(TokenStream, TokenStream)> {
    if let Some(expr) = schema {
        return build_schema_expr(expr, schema_crate, "__MCP_IN");
    }
    let def = match second_arg_ty {
        Some(ty) if !is_json_value_type(ty) => quote!(
            static __MCP_IN_ROOT: #schema_crate::ConstSchema =
                <#ty as #schema_crate::Validatable>::SCHEMA;
        ),
        _ => quote!(
            static __MCP_IN_ROOT: #schema_crate::ConstSchema =
                #schema_crate::ConstSchema::object();
        ),
    };
    Ok((def, quote!(&__MCP_IN_ROOT)))
}

fn build_fn_invoke_expr(
    sig: &syn::Signature,
    second_arg_ty: Option<&Type>,
    mcp_crate: &TokenStream,
    tool_name: &str,
) -> TokenStream {
    let await_suffix = sig.asyncness.is_some().then(|| quote!(.await));
    match second_arg_ty {
        None => quote!(__mcp_tool_body(ctx)#await_suffix),
        Some(ty) if is_json_value_type(ty) => quote!(__mcp_tool_body(ctx, args)#await_suffix),
        Some(ty) => quote! {
            let typed_args: #ty = match ::serde_json::from_value(args) {
                ::core::result::Result::Ok(value) => value,
                ::core::result::Result::Err(err) => {
                    return ::core::result::Result::Err(#mcp_crate::ErrorTrace::new(
                        #mcp_crate::McpError::InvalidArguments {
                            tool: ::std::string::String::from(#tool_name),
                            message: ::std::format!("{err}"),
                        },
                    ));
                }
            };
            __mcp_tool_body(ctx, typed_args)#await_suffix
        },
    }
}

fn expand_fn(attr: &McpToolAttr, function: &ItemFn) -> syn::Result<TokenStream> {
    let sig = &function.sig;
    let second_arg_ty = extract_fn_second_arg_type(sig)?;

    let mcp_crate = mcp_crate_path();
    let schema_crate = schema_crate_path(&mcp_crate);
    let ident = &sig.ident;
    let vis = &function.vis;
    let attrs = &function.attrs;
    let gates: Vec<_> = attrs
        .iter()
        .filter(|a| a.path().is_ident("cfg"))
        .collect();
    let tool_name = attr
        .name
        .as_ref()
        .map_or_else(|| ident.to_string(), LitStr::value);
    let version = &attr.version;
    let description = &attr.description;

    let (input_defs, input_ref) =
        build_fn_input_schema(attr.schema.as_ref(), second_arg_ty, &schema_crate)?;
    let (output_defs, output_ref) =
        build_output_schema(attr.output_schema.as_ref(), &schema_crate)?;

    let mut inner_sig = sig.clone();
    inner_sig.ident = Ident::new("__mcp_tool_body", sig.ident.span());
    let body = &function.block;
    let invoke_expr = build_fn_invoke_expr(sig, second_arg_ty, &mcp_crate, &tool_name);

    Ok(quote! {
        #(#attrs)*
        #[allow(non_camel_case_types)]
        #vis struct #ident;

        #(#gates)*
        impl #mcp_crate::McpTool for #ident {
            fn meta(&self) -> #mcp_crate::McpToolMeta {
                #input_defs
                #output_defs
                #mcp_crate::McpToolMeta::new_static(
                    #tool_name,
                    #version,
                    #description,
                    #input_ref,
                    #output_ref,
                )
            }

            fn call(
                &self,
                ctx: #mcp_crate::Ctx,
                args: ::serde_json::Value,
            ) -> #mcp_crate::BoxFuture<'_, #mcp_crate::McpResult<#mcp_crate::McpToolOutput>> {
                #inner_sig #body
                ::std::boxed::Box::pin(async move {
                    #invoke_expr
                })
            }
        }
    })
}

fn is_json_value_type(ty: &Type) -> bool {
    let Type::Path(type_path) = ty else {
        return false;
    };
    type_path
        .path
        .segments
        .last()
        .is_some_and(|seg| seg.ident == "Value")
}

pub(crate) fn build_schema_expr(
    expr: &Expr,
    schema_crate: &TokenStream,
    prefix: &str,
) -> syn::Result<(TokenStream, TokenStream)> {
    if let Expr::Lit(ExprLit {
        lit: Lit::Str(lit), ..
    }) = expr
    {
        let value: Value = serde_json::from_str(&lit.value()).map_err(|err| {
            syn::Error::new(
                lit.span(),
                format!("invalid JSON in MCP schema string literal: {err}"),
            )
        })?;
        let mut counter = 0usize;
        let mut statics = Vec::new();
        let root_ident = emit_const_schema_from_value(
            &value,
            lit.span(),
            schema_crate,
            prefix,
            &mut counter,
            &mut statics,
        )?;
        return Ok((quote!(#(#statics)*), quote!(&#root_ident)));
    }

    if matches!(expr, Expr::Reference(_)) {
        return Ok((quote!(), quote!(#expr)));
    }

    let root_ident = format_ident!("{prefix}_ROOT");
    let def = quote!(static #root_ident: #schema_crate::ConstSchema = #expr;);
    Ok((def, quote!(&#root_ident)))
}

fn emit_const_schema_from_value(
    value: &Value,
    span: Span,
    schema_crate: &TokenStream,
    prefix: &str,
    counter: &mut usize,
    statics: &mut Vec<TokenStream>,
) -> syn::Result<Ident> {
    let expr = build_const_schema_value_expr(value, span, schema_crate, prefix, counter, statics)?;
    let idx = *counter;
    *counter += 1;
    let ident = format_ident!("{prefix}_{idx}");
    statics.push(quote!(static #ident: #schema_crate::ConstSchema = #expr;));
    Ok(ident)
}

fn const_schema_base_expr(
    type_val: Option<&Value>,
    span: Span,
    schema_crate: &TokenStream,
) -> syn::Result<TokenStream> {
    match type_val {
        None => Ok(quote!(#schema_crate::ConstSchema::any())),
        Some(Value::String(kind)) => match kind.as_str() {
            "null" => Ok(quote!(#schema_crate::ConstSchema::null())),
            "boolean" => Ok(quote!(#schema_crate::ConstSchema::boolean())),
            "integer" => Ok(quote!(#schema_crate::ConstSchema::integer())),
            "number" => Ok(quote!(#schema_crate::ConstSchema::number())),
            "string" => Ok(quote!(#schema_crate::ConstSchema::string())),
            "array" => Ok(quote!(#schema_crate::ConstSchema::new(#schema_crate::ConstType::Array))),
            "object" => Ok(quote!(#schema_crate::ConstSchema::object())),
            other => Err(syn::Error::new(
                span,
                format!("unsupported JSON Schema type `{other}`"),
            )),
        },
        Some(_) => Err(syn::Error::new(
            span,
            "JSON Schema `type` keyword must be a string",
        )),
    }
}

fn apply_const_schema_string_metadata(
    mut expr: TokenStream,
    obj: &serde_json::Map<String, Value>,
    span: Span,
) -> syn::Result<TokenStream> {
    if let Some(title) = expect_opt_str(obj.get("title"), "title", span)? {
        expr = quote!(#expr.with_title(#title));
    }
    if let Some(desc) = expect_opt_str(obj.get("description"), "description", span)? {
        expr = quote!(#expr.with_description(#desc));
    }
    if let Some(format) = expect_opt_str(obj.get("format"), "format", span)? {
        expr = quote!(#expr.with_format(#format));
    }
    if let Some(const_val) = expect_opt_str(obj.get("const"), "const", span)? {
        expr = quote!(#expr.with_const_value(#const_val));
    }
    Ok(expr)
}

fn apply_const_schema_range_bounds(
    mut expr: TokenStream,
    obj: &serde_json::Map<String, Value>,
    span: Span,
) -> syn::Result<TokenStream> {
    let min_length = expect_opt_u64(obj.get("minLength"), "minLength", span)?;
    let max_length = expect_opt_u64(obj.get("maxLength"), "maxLength", span)?;
    if let (Some(min), Some(max)) = (min_length, max_length) {
        if min > max {
            return Err(syn::Error::new(
                span,
                format!("JSON Schema `minLength` ({min}) exceeds `maxLength` ({max})"),
            ));
        }
    }
    if let Some(v) = min_length {
        expr = quote!(#expr.with_min_length(#v));
    }
    if let Some(v) = max_length {
        expr = quote!(#expr.with_max_length(#v));
    }

    let minimum = expect_opt_f64(obj.get("minimum"), "minimum", span)?;
    let maximum = expect_opt_f64(obj.get("maximum"), "maximum", span)?;
    if let (Some(min), Some(max)) = (minimum, maximum) {
        if min > max {
            return Err(syn::Error::new(
                span,
                format!("JSON Schema `minimum` ({min}) exceeds `maximum` ({max})"),
            ));
        }
    }
    if let Some(v) = minimum {
        expr = quote!(#expr.with_minimum(#v));
    }
    if let Some(v) = maximum {
        expr = quote!(#expr.with_maximum(#v));
    }

    let min_items = expect_opt_u64(obj.get("minItems"), "minItems", span)?;
    let max_items = expect_opt_u64(obj.get("maxItems"), "maxItems", span)?;
    if let (Some(min), Some(max)) = (min_items, max_items) {
        if min > max {
            return Err(syn::Error::new(
                span,
                format!("JSON Schema `minItems` ({min}) exceeds `maxItems` ({max})"),
            ));
        }
    }
    if let Some(v) = min_items {
        expr = quote!(#expr.with_min_items(#v));
    }
    if let Some(v) = max_items {
        expr = quote!(#expr.with_max_items(#v));
    }

    Ok(expr)
}

fn push_static_str_array(
    val: &Value,
    keyword: &str,
    suffix: &str,
    span: Span,
    prefix: &str,
    counter: &mut usize,
    statics: &mut Vec<TokenStream>,
) -> syn::Result<Ident> {
    let items = expect_unique_str_array(val, keyword, span)?;
    let len = items.len();
    let idx = *counter;
    *counter += 1;
    let ident = format_ident!("{prefix}_{suffix}_{idx}");
    statics.push(quote!(static #ident: [&'static str; #len] = [#(#items),*];));
    Ok(ident)
}

fn apply_const_schema_object_keywords(
    mut expr: TokenStream,
    obj: &serde_json::Map<String, Value>,
    span: Span,
    schema_crate: &TokenStream,
    prefix: &str,
    counter: &mut usize,
    statics: &mut Vec<TokenStream>,
) -> syn::Result<TokenStream> {
    if let Some(enum_val) = obj.get("enum") {
        let enum_ident =
            push_static_str_array(enum_val, "enum", "ENUM", span, prefix, counter, statics)?;
        expr = quote!(#expr.with_enum_values(&#enum_ident));
    }

    if let Some(props_val) = obj.get("properties") {
        let Some(props_obj) = props_val.as_object() else {
            return Err(syn::Error::new(
                span,
                "JSON Schema `properties` keyword must be an object",
            ));
        };
        let mut prop_entries = Vec::with_capacity(props_obj.len());
        for (prop_name, prop_schema) in props_obj {
            let prop_ident = emit_const_schema_from_value(
                prop_schema,
                span,
                schema_crate,
                prefix,
                counter,
                statics,
            )?;
            prop_entries.push(quote!(#schema_crate::ConstProperty::new(#prop_name, &#prop_ident)));
        }
        let len = prop_entries.len();
        let idx = *counter;
        *counter += 1;
        let props_ident = format_ident!("{prefix}_PROPS_{idx}");
        statics.push(quote!(
            static #props_ident: [#schema_crate::ConstProperty; #len] = [#(#prop_entries),*];
        ));
        expr = quote!(#expr.with_properties(&#props_ident));
    }

    if let Some(req_val) = obj.get("required") {
        let req_ident =
            push_static_str_array(req_val, "required", "REQ", span, prefix, counter, statics)?;
        expr = quote!(#expr.with_required(&#req_ident));
    }

    if let Some(add_val) = obj.get("additionalProperties") {
        match add_val {
            Value::Bool(allowed) => {
                expr = quote!(#expr.with_additional_properties_allowed(#allowed));
            }
            Value::Object(_) => {
                let add_ident = emit_const_schema_from_value(
                    add_val,
                    span,
                    schema_crate,
                    prefix,
                    counter,
                    statics,
                )?;
                expr = quote!(#expr.with_additional_properties(&#add_ident));
            }
            _ => {
                return Err(syn::Error::new(
                    span,
                    "JSON Schema `additionalProperties` must be a boolean or object",
                ));
            }
        }
    }

    Ok(expr)
}

fn apply_const_schema_array_keywords(
    mut expr: TokenStream,
    obj: &serde_json::Map<String, Value>,
    span: Span,
    schema_crate: &TokenStream,
    prefix: &str,
    counter: &mut usize,
    statics: &mut Vec<TokenStream>,
) -> syn::Result<TokenStream> {
    if let Some(items_val) = obj.get("items") {
        let items_ident = emit_const_schema_from_value(
            items_val,
            span,
            schema_crate,
            prefix,
            counter,
            statics,
        )?;
        expr = quote!(#expr.with_items(&#items_ident));
    }

    if let Some(prefix_val) = obj.get("prefixItems") {
        let Some(arr) = prefix_val.as_array() else {
            return Err(syn::Error::new(
                span,
                "JSON Schema `prefixItems` keyword must be an array",
            ));
        };
        let mut elems = Vec::with_capacity(arr.len());
        for elem in arr {
            elems.push(build_const_schema_value_expr(
                elem,
                span,
                schema_crate,
                prefix,
                counter,
                statics,
            )?);
        }
        let len = elems.len();
        let idx = *counter;
        *counter += 1;
        let arr_ident = format_ident!("{prefix}_PREFIX_{idx}");
        statics.push(quote!(
            static #arr_ident: [#schema_crate::ConstSchema; #len] = [#(#elems),*];
        ));
        expr = quote!(#expr.with_prefix_items(&#arr_ident));
    }

    Ok(expr)
}

fn build_const_schema_value_expr(
    value: &Value,
    span: Span,
    schema_crate: &TokenStream,
    prefix: &str,
    counter: &mut usize,
    statics: &mut Vec<TokenStream>,
) -> syn::Result<TokenStream> {
    let Some(obj) = value.as_object() else {
        return Err(syn::Error::new(
            span,
            "MCP JSON Schema literal must be a JSON object",
        ));
    };

    let mut expr = const_schema_base_expr(obj.get("type"), span, schema_crate)?;
    expr = apply_const_schema_string_metadata(expr, obj, span)?;
    expr = apply_const_schema_range_bounds(expr, obj, span)?;
    expr = apply_const_schema_object_keywords(
        expr,
        obj,
        span,
        schema_crate,
        prefix,
        counter,
        statics,
    )?;
    apply_const_schema_array_keywords(expr, obj, span, schema_crate, prefix, counter, statics)
}

fn expect_opt_str<'a>(
    val: Option<&'a Value>,
    keyword: &str,
    span: Span,
) -> syn::Result<Option<&'a str>> {
    match val {
        None => Ok(None),
        Some(Value::String(s)) => Ok(Some(s.as_str())),
        Some(_) => Err(syn::Error::new(
            span,
            format!("JSON Schema `{keyword}` keyword must be a string"),
        )),
    }
}

fn expect_opt_u64(val: Option<&Value>, keyword: &str, span: Span) -> syn::Result<Option<u64>> {
    match val {
        None => Ok(None),
        Some(Value::Number(n)) => n.as_u64().map(Some).ok_or_else(|| {
            syn::Error::new(
                span,
                format!("JSON Schema `{keyword}` keyword must be a non-negative integer"),
            )
        }),
        Some(_) => Err(syn::Error::new(
            span,
            format!("JSON Schema `{keyword}` keyword must be a non-negative integer"),
        )),
    }
}

fn expect_opt_f64(val: Option<&Value>, keyword: &str, span: Span) -> syn::Result<Option<f64>> {
    match val {
        None => Ok(None),
        Some(Value::Number(n)) => {
            let parsed = n.as_f64().ok_or_else(|| {
                syn::Error::new(
                    span,
                    format!("JSON Schema `{keyword}` keyword must be a finite number"),
                )
            })?;
            if !parsed.is_finite() {
                return Err(syn::Error::new(
                    span,
                    format!("JSON Schema `{keyword}` keyword must be finite"),
                ));
            }
            Ok(Some(parsed))
        }
        Some(_) => Err(syn::Error::new(
            span,
            format!("JSON Schema `{keyword}` keyword must be a finite number"),
        )),
    }
}

fn expect_unique_str_array<'a>(
    val: &'a Value,
    keyword: &str,
    span: Span,
) -> syn::Result<Vec<&'a str>> {
    let Some(arr) = val.as_array() else {
        return Err(syn::Error::new(
            span,
            format!("JSON Schema `{keyword}` keyword must be an array of strings"),
        ));
    };
    let mut out = Vec::with_capacity(arr.len());
    for item in arr {
        let Some(s) = item.as_str() else {
            return Err(syn::Error::new(
                span,
                format!("JSON Schema `{keyword}` entries must be strings"),
            ));
        };
        if out.contains(&s) {
            return Err(syn::Error::new(
                span,
                format!("duplicate entry `{s}` in JSON Schema `{keyword}`"),
            ));
        }
        out.push(s);
    }
    Ok(out)
}
