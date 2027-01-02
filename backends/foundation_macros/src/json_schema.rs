//! Rich `#[derive(JsonSchema)]` macro generating `Validatable` and `JsonSchema`.

use proc_macro2::TokenStream as TokenStream2;
use quote::quote;
use syn::parse::ParseStream;
use syn::{
    Attribute, Data, DataEnum, DataStruct, DeriveInput, Expr, Fields, GenericArgument,
    GenericParam, LitStr, Meta, PathArguments, Token, Type, Variant, WherePredicate,
};

use crate::crate_paths::{foundation_jsonschema_path, serde_json_path};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum RenameRule {
    Lowercase,
    Uppercase,
    PascalCase,
    CamelCase,
    SnakeCase,
    ScreamingSnakeCase,
    KebabCase,
    ScreamingKebabCase,
}

impl RenameRule {
    fn from_str(value: &str) -> Option<Self> {
        match value {
            "lowercase" => Some(Self::Lowercase),
            "UPPERCASE" => Some(Self::Uppercase),
            "PascalCase" => Some(Self::PascalCase),
            "camelCase" => Some(Self::CamelCase),
            "snake_case" => Some(Self::SnakeCase),
            "SCREAMING_SNAKE_CASE" => Some(Self::ScreamingSnakeCase),
            "kebab-case" => Some(Self::KebabCase),
            "SCREAMING-KEBAB-CASE" => Some(Self::ScreamingKebabCase),
            _ => None,
        }
    }

    fn apply(self, ident: &str) -> String {
        let trimmed = ident.strip_prefix("r#").unwrap_or(ident);
        match self {
            Self::Lowercase => trimmed.to_ascii_lowercase(),
            Self::Uppercase => trimmed.to_ascii_uppercase(),
            Self::PascalCase => split_words(trimmed)
                .iter()
                .map(|w| capitalize_word(w))
                .collect::<String>(),
            Self::CamelCase => {
                let words = split_words(trimmed);
                let mut iter = words.iter();
                let mut out = String::new();
                if let Some(first) = iter.next() {
                    out.push_str(&first.to_ascii_lowercase());
                }
                for word in iter {
                    out.push_str(&capitalize_word(word));
                }
                out
            }
            Self::SnakeCase => split_words(trimmed)
                .into_iter()
                .map(|w| w.to_ascii_lowercase())
                .collect::<Vec<_>>()
                .join("_"),
            Self::ScreamingSnakeCase => split_words(trimmed)
                .into_iter()
                .map(|w| w.to_ascii_uppercase())
                .collect::<Vec<_>>()
                .join("_"),
            Self::KebabCase => split_words(trimmed)
                .into_iter()
                .map(|w| w.to_ascii_lowercase())
                .collect::<Vec<_>>()
                .join("-"),
            Self::ScreamingKebabCase => split_words(trimmed)
                .into_iter()
                .map(|w| w.to_ascii_uppercase())
                .collect::<Vec<_>>()
                .join("-"),
        }
    }
}

fn split_words(input: &str) -> Vec<String> {
    let mut words = Vec::new();
    let mut current = String::new();
    let chars: Vec<char> = input.chars().collect();

    for (idx, &ch) in chars.iter().enumerate() {
        if ch == '_' || ch == '-' {
            if !current.is_empty() {
                words.push(core::mem::take(&mut current));
            }
            continue;
        }

        if ch.is_ascii_uppercase() && !current.is_empty() {
            let prev_is_lower = chars[idx - 1].is_ascii_lowercase();
            let next_is_lower = chars.get(idx + 1).is_some_and(char::is_ascii_lowercase);
            if prev_is_lower || next_is_lower {
                words.push(core::mem::take(&mut current));
            }
        }
        current.push(ch);
    }

    if !current.is_empty() {
        words.push(current);
    }
    words
}

fn capitalize_word(word: &str) -> String {
    let mut chars = word.chars();
    match chars.next() {
        Some(first) => {
            let mut out = String::new();
            out.push(first.to_ascii_uppercase());
            for ch in chars {
                out.push(ch.to_ascii_lowercase());
            }
            out
        }
        None => String::new(),
    }
}

#[derive(Default)]
struct ContainerSerdeAttrs {
    rename_all: Option<RenameRule>,
    tag: Option<String>,
    content: Option<String>,
    untagged: bool,
    has_default: bool,
}

#[derive(Default)]
struct FieldSerdeAttrs {
    rename: Option<String>,
    skip: bool,
    has_default: bool,
}

#[derive(Default)]
struct VariantSerdeAttrs {
    rename: Option<String>,
    rename_all: Option<RenameRule>,
    skip: bool,
}

fn consume_unknown_serde_arg(input: ParseStream<'_>) -> syn::Result<()> {
    if input.peek(Token![=]) {
        let _eq: Token![=] = input.parse()?;
        let _expr: Expr = input.parse()?;
    } else if input.peek(syn::token::Paren) {
        let content;
        syn::parenthesized!(content in input);
        let _tokens: TokenStream2 = content.parse()?;
    }
    Ok(())
}

fn parse_container_serde_attrs(attrs: &[Attribute]) -> syn::Result<ContainerSerdeAttrs> {
    let mut out = ContainerSerdeAttrs::default();
    for attr in attrs {
        if !attr.path().is_ident("serde") {
            continue;
        }
        attr.parse_nested_meta(|meta| {
            if meta.path.is_ident("rename_all") {
                let lit: LitStr = meta.value()?.parse()?;
                let val = lit.value();
                out.rename_all = Some(RenameRule::from_str(&val).ok_or_else(|| {
                    syn::Error::new_spanned(lit, format!("unsupported serde rename_all: {val}"))
                })?);
            } else if meta.path.is_ident("tag") {
                let lit: LitStr = meta.value()?.parse()?;
                out.tag = Some(lit.value());
            } else if meta.path.is_ident("content") {
                let lit: LitStr = meta.value()?.parse()?;
                out.content = Some(lit.value());
            } else if meta.path.is_ident("untagged") {
                out.untagged = true;
            } else if meta.path.is_ident("default") {
                out.has_default = true;
                consume_unknown_serde_arg(meta.input)?;
            } else {
                consume_unknown_serde_arg(meta.input)?;
            }
            Ok(())
        })?;
    }
    Ok(out)
}

fn parse_field_serde_attrs(attrs: &[Attribute]) -> syn::Result<FieldSerdeAttrs> {
    let mut out = FieldSerdeAttrs::default();
    for attr in attrs {
        if !attr.path().is_ident("serde") {
            continue;
        }
        attr.parse_nested_meta(|meta| {
            if meta.path.is_ident("rename") {
                let lit: LitStr = meta.value()?.parse()?;
                out.rename = Some(lit.value());
            } else if meta.path.is_ident("skip") {
                out.skip = true;
            } else if meta.path.is_ident("default") {
                out.has_default = true;
                consume_unknown_serde_arg(meta.input)?;
            } else {
                consume_unknown_serde_arg(meta.input)?;
            }
            Ok(())
        })?;
    }
    Ok(out)
}

fn parse_variant_serde_attrs(attrs: &[Attribute]) -> syn::Result<VariantSerdeAttrs> {
    let mut out = VariantSerdeAttrs::default();
    for attr in attrs {
        if !attr.path().is_ident("serde") {
            continue;
        }
        attr.parse_nested_meta(|meta| {
            if meta.path.is_ident("rename") {
                let lit: LitStr = meta.value()?.parse()?;
                out.rename = Some(lit.value());
            } else if meta.path.is_ident("rename_all") {
                let lit: LitStr = meta.value()?.parse()?;
                let val = lit.value();
                out.rename_all = Some(RenameRule::from_str(&val).ok_or_else(|| {
                    syn::Error::new_spanned(lit, format!("unsupported serde rename_all: {val}"))
                })?);
            } else if meta.path.is_ident("skip") {
                out.skip = true;
            } else {
                consume_unknown_serde_arg(meta.input)?;
            }
            Ok(())
        })?;
    }
    Ok(out)
}

fn extract_doc_comment(attrs: &[Attribute]) -> Option<String> {
    let mut lines = Vec::new();
    for attr in attrs {
        if !attr.path().is_ident("doc") {
            continue;
        }
        if let Meta::NameValue(nv) = &attr.meta {
            if let Expr::Lit(expr_lit) = &nv.value {
                if let syn::Lit::Str(lit_str) = &expr_lit.lit {
                    let raw = lit_str.value();
                    let cleaned = raw.strip_prefix(' ').unwrap_or(&raw);
                    lines.push(cleaned.to_owned());
                }
            }
        }
    }
    let joined = lines.join("\n").trim().to_owned();
    if joined.is_empty() {
        None
    } else {
        Some(joined)
    }
}

fn unwrap_option_type(ty: &Type) -> Option<&Type> {
    let Type::Path(type_path) = ty else {
        return None;
    };
    let segment = type_path.path.segments.last()?;
    if segment.ident != "Option" {
        return None;
    }
    let PathArguments::AngleBracketed(args) = &segment.arguments else {
        return None;
    };
    match args.args.first()? {
        GenericArgument::Type(inner) => Some(inner),
        _ => None,
    }
}

fn is_vec_u8(ty: &Type) -> bool {
    let Type::Path(type_path) = ty else {
        return false;
    };
    let Some(segment) = type_path.path.segments.last() else {
        return false;
    };
    if segment.ident != "Vec" {
        return false;
    }
    let PathArguments::AngleBracketed(args) = &segment.arguments else {
        return false;
    };
    matches!(
        args.args.first(),
        Some(GenericArgument::Type(Type::Path(inner)))
            if inner.path.segments.last().is_some_and(|s| s.ident == "u8")
    )
}

fn is_system_time(ty: &Type) -> bool {
    let Type::Path(type_path) = ty else {
        return false;
    };
    type_path
        .path
        .segments
        .last()
        .is_some_and(|s| s.ident == "SystemTime")
}

fn field_schema_expr(ty: &Type, jsonschema: &TokenStream2) -> TokenStream2 {
    let effective_ty = unwrap_option_type(ty).unwrap_or(ty);
    if is_vec_u8(effective_ty) {
        quote! { #jsonschema::ConstSchema::string().with_format("binary") }
    } else if is_system_time(effective_ty) {
        quote! { #jsonschema::ConstSchema::string().with_format("date-time") }
    } else {
        quote! { <#effective_ty as #jsonschema::Validatable>::SCHEMA }
    }
}

fn apply_doc(schema_expr: TokenStream2, doc: Option<&str>) -> TokenStream2 {
    match doc {
        Some(text) => quote! { #schema_expr.with_description(#text) },
        None => schema_expr,
    }
}

fn build_named_fields_schema(
    named: &syn::FieldsNamed,
    rename_all: Option<RenameRule>,
    container_default: bool,
    jsonschema: &TokenStream2,
) -> syn::Result<(Vec<TokenStream2>, Vec<String>)> {
    let mut properties = Vec::new();
    let mut required = Vec::new();

    for field in &named.named {
        let serde_attrs = parse_field_serde_attrs(&field.attrs)?;
        if serde_attrs.skip {
            continue;
        }

        let ident = field
            .ident
            .as_ref()
            .ok_or_else(|| syn::Error::new_spanned(field, "expected named field"))?
            .to_string();

        let wire_name = match serde_attrs.rename {
            Some(explicit) => explicit,
            None => match rename_all {
                Some(rule) => rule.apply(&ident),
                None => ident.strip_prefix("r#").unwrap_or(&ident).to_owned(),
            },
        };

        let is_opt = unwrap_option_type(&field.ty).is_some();
        if !is_opt && !serde_attrs.has_default && !container_default {
            required.push(wire_name.clone());
        }

        let value_schema = field_schema_expr(&field.ty, jsonschema);
        let prop_expr = if let Some(doc) = extract_doc_comment(&field.attrs) {
            quote! {
                #jsonschema::ConstProperty::new(#wire_name, &#value_schema).with_description(#doc)
            }
        } else {
            quote! {
                #jsonschema::ConstProperty::new(#wire_name, &#value_schema)
            }
        };
        properties.push(prop_expr);
    }

    Ok((properties, required))
}

fn build_struct_schema(
    ident: &syn::Ident,
    data: &DataStruct,
    attrs: &[Attribute],
    container: &ContainerSerdeAttrs,
    jsonschema: &TokenStream2,
) -> syn::Result<TokenStream2> {
    let title = ident.to_string();
    let doc = extract_doc_comment(attrs);

    let base = match &data.fields {
        Fields::Named(named) => {
            let (props, req) = build_named_fields_schema(
                named,
                container.rename_all,
                container.has_default,
                jsonschema,
            )?;
            quote! {
                #jsonschema::ConstSchema::object()
                    .with_title(#title)
                    .with_properties(&[ #( #props ),* ])
                    .with_required(&[ #( #req ),* ])
            }
        }
        Fields::Unnamed(unnamed) if unnamed.unnamed.len() == 1 => {
            let inner = &unnamed.unnamed[0].ty;
            let inner_schema = field_schema_expr(inner, jsonschema);
            quote! {
                #inner_schema.with_title(#title)
            }
        }
        Fields::Unnamed(unnamed) => {
            let items: Vec<TokenStream2> = unnamed
                .unnamed
                .iter()
                .map(|f| field_schema_expr(&f.ty, jsonschema))
                .collect();
            quote! {
                #jsonschema::ConstSchema::tuple(&[ #( #items ),* ]).with_title(#title)
            }
        }
        Fields::Unit => {
            quote! {
                #jsonschema::ConstSchema::null().with_title(#title)
            }
        }
    };

    Ok(apply_doc(base, doc.as_deref()))
}

enum EnumTagging {
    External,
    Internal { tag: String },
    Adjacent { tag: String, content: String },
    Untagged,
}

fn resolve_enum_tagging(
    input: &DeriveInput,
    container: &ContainerSerdeAttrs,
) -> syn::Result<EnumTagging> {
    if container.untagged {
        if container.tag.is_some() || container.content.is_some() {
            return Err(syn::Error::new_spanned(
                input,
                "#[serde(untagged)] cannot be combined with tag or content",
            ));
        }
        return Ok(EnumTagging::Untagged);
    }

    match (&container.tag, &container.content) {
        (Some(tag), Some(content)) => Ok(EnumTagging::Adjacent {
            tag: tag.clone(),
            content: content.clone(),
        }),
        (Some(tag), None) => Ok(EnumTagging::Internal { tag: tag.clone() }),
        (None, Some(_)) => Err(syn::Error::new_spanned(
            input,
            "#[serde(content = ...)] requires #[serde(tag = ...)]",
        )),
        (None, None) => Ok(EnumTagging::External),
    }
}

fn variant_wire_name(
    variant: &Variant,
    variant_attrs: &VariantSerdeAttrs,
    container_rename_all: Option<RenameRule>,
) -> String {
    if let Some(explicit) = &variant_attrs.rename {
        return explicit.clone();
    }
    let raw = variant.ident.to_string();
    match container_rename_all {
        Some(rule) => rule.apply(&raw),
        None => raw.strip_prefix("r#").unwrap_or(&raw).to_owned(),
    }
}

fn build_enum_schema(
    input: &DeriveInput,
    data: &DataEnum,
    container: &ContainerSerdeAttrs,
    jsonschema: &TokenStream2,
) -> syn::Result<TokenStream2> {
    let title = input.ident.to_string();
    let doc = extract_doc_comment(&input.attrs);
    let tagging = resolve_enum_tagging(input, container)?;

    let mut active_variants: Vec<(&Variant, VariantSerdeAttrs, String)> = Vec::new();
    for variant in &data.variants {
        let v_attrs = parse_variant_serde_attrs(&variant.attrs)?;
        if v_attrs.skip {
            continue;
        }
        let wire = variant_wire_name(variant, &v_attrs, container.rename_all);
        active_variants.push((variant, v_attrs, wire));
    }

    // Externally tagged unit-only enum -> string enum schema.
    if matches!(tagging, EnumTagging::External)
        && !active_variants.is_empty()
        && active_variants
            .iter()
            .all(|(v, _, _)| matches!(v.fields, Fields::Unit))
    {
        let names: Vec<&str> = active_variants.iter().map(|(_, _, w)| w.as_str()).collect();
        let base = quote! {
            #jsonschema::ConstSchema::string()
                .with_title(#title)
                .with_enum_values(&[ #( #names ),* ])
        };
        return Ok(apply_doc(base, doc.as_deref()));
    }

    let mut branch_schemas = Vec::new();
    for (variant, v_attrs, wire_name) in &active_variants {
        let v_doc = extract_doc_comment(&variant.attrs);
        let branch = match &tagging {
            EnumTagging::External => {
                build_external_variant(variant, v_attrs, wire_name, jsonschema)?
            }
            EnumTagging::Internal { tag } => {
                build_internal_variant(variant, v_attrs, wire_name, tag, jsonschema)?
            }
            EnumTagging::Adjacent { tag, content } => {
                build_adjacent_variant(variant, v_attrs, wire_name, tag, content, jsonschema)?
            }
            EnumTagging::Untagged => build_untagged_variant(variant, v_attrs, jsonschema)?,
        };
        branch_schemas.push(apply_doc(branch, v_doc.as_deref()));
    }

    let base = quote! {
        #jsonschema::ConstSchema::one_of(&[ #( #branch_schemas ),* ])
            .with_title(#title)
    };
    Ok(apply_doc(base, doc.as_deref()))
}

fn build_external_variant(
    variant: &Variant,
    v_attrs: &VariantSerdeAttrs,
    wire_name: &str,
    jsonschema: &TokenStream2,
) -> syn::Result<TokenStream2> {
    match &variant.fields {
        Fields::Unit => Ok(quote! {
            #jsonschema::ConstSchema::string().with_const_value(#wire_name)
        }),
        Fields::Unnamed(unnamed) if unnamed.unnamed.len() == 1 => {
            let inner = field_schema_expr(&unnamed.unnamed[0].ty, jsonschema);
            Ok(quote! {
                #jsonschema::ConstSchema::object()
                    .with_properties(&[
                        #jsonschema::ConstProperty::new(#wire_name, &#inner)
                    ])
                    .with_required(&[#wire_name])
                    .with_additional_properties_allowed(false)
            })
        }
        Fields::Unnamed(unnamed) => {
            let elems: Vec<TokenStream2> = unnamed
                .unnamed
                .iter()
                .map(|f| field_schema_expr(&f.ty, jsonschema))
                .collect();
            Ok(quote! {
                #jsonschema::ConstSchema::object()
                    .with_properties(&[
                        #jsonschema::ConstProperty::new(
                            #wire_name,
                            &#jsonschema::ConstSchema::tuple(&[ #( #elems ),* ])
                        )
                    ])
                    .with_required(&[#wire_name])
                    .with_additional_properties_allowed(false)
            })
        }
        Fields::Named(named) => {
            let (props, req) =
                build_named_fields_schema(named, v_attrs.rename_all, false, jsonschema)?;
            Ok(quote! {
                #jsonschema::ConstSchema::object()
                    .with_properties(&[
                        #jsonschema::ConstProperty::new(
                            #wire_name,
                            &#jsonschema::ConstSchema::object()
                                .with_properties(&[ #( #props ),* ])
                                .with_required(&[ #( #req ),* ])
                        )
                    ])
                    .with_required(&[#wire_name])
                    .with_additional_properties_allowed(false)
            })
        }
    }
}

fn build_internal_variant(
    variant: &Variant,
    v_attrs: &VariantSerdeAttrs,
    wire_name: &str,
    tag: &str,
    jsonschema: &TokenStream2,
) -> syn::Result<TokenStream2> {
    let tag_prop = quote! {
        #jsonschema::ConstProperty::new(
            #tag,
            &#jsonschema::ConstSchema::string().with_const_value(#wire_name)
        )
    };

    match &variant.fields {
        Fields::Unit => Ok(quote! {
            #jsonschema::ConstSchema::object()
                .with_properties(&[#tag_prop])
                .with_required(&[#tag])
        }),
        Fields::Named(named) => {
            let (mut props, mut req) =
                build_named_fields_schema(named, v_attrs.rename_all, false, jsonschema)?;
            props.insert(0, tag_prop);
            req.insert(0, tag.to_owned());
            Ok(quote! {
                #jsonschema::ConstSchema::object()
                    .with_properties(&[ #( #props ),* ])
                    .with_required(&[ #( #req ),* ])
            })
        }
        Fields::Unnamed(unnamed) if unnamed.unnamed.len() == 1 => {
            let inner = field_schema_expr(&unnamed.unnamed[0].ty, jsonschema);
            Ok(quote! {
                #jsonschema::ConstSchema::all_of(&[
                    #jsonschema::ConstSchema::object()
                        .with_properties(&[#tag_prop])
                        .with_required(&[#tag]),
                    #inner
                ])
            })
        }
        Fields::Unnamed(_) => Err(syn::Error::new_spanned(
            variant,
            "internally tagged enums do not support multi-field tuple variants",
        )),
    }
}

fn build_adjacent_variant(
    variant: &Variant,
    v_attrs: &VariantSerdeAttrs,
    wire_name: &str,
    tag: &str,
    content: &str,
    jsonschema: &TokenStream2,
) -> syn::Result<TokenStream2> {
    let tag_prop = quote! {
        #jsonschema::ConstProperty::new(
            #tag,
            &#jsonschema::ConstSchema::string().with_const_value(#wire_name)
        )
    };

    match &variant.fields {
        Fields::Unit => Ok(quote! {
            #jsonschema::ConstSchema::object()
                .with_properties(&[#tag_prop])
                .with_required(&[#tag])
        }),
        Fields::Unnamed(unnamed) if unnamed.unnamed.len() == 1 => {
            let inner = field_schema_expr(&unnamed.unnamed[0].ty, jsonschema);
            Ok(quote! {
                #jsonschema::ConstSchema::object()
                    .with_properties(&[
                        #tag_prop,
                        #jsonschema::ConstProperty::new(#content, &#inner)
                    ])
                    .with_required(&[#tag, #content])
            })
        }
        Fields::Unnamed(unnamed) => {
            let elems: Vec<TokenStream2> = unnamed
                .unnamed
                .iter()
                .map(|f| field_schema_expr(&f.ty, jsonschema))
                .collect();
            Ok(quote! {
                #jsonschema::ConstSchema::object()
                    .with_properties(&[
                        #tag_prop,
                        #jsonschema::ConstProperty::new(
                            #content,
                            &#jsonschema::ConstSchema::tuple(&[ #( #elems ),* ])
                        )
                    ])
                    .with_required(&[#tag, #content])
            })
        }
        Fields::Named(named) => {
            let (props, req) =
                build_named_fields_schema(named, v_attrs.rename_all, false, jsonschema)?;
            Ok(quote! {
                #jsonschema::ConstSchema::object()
                    .with_properties(&[
                        #tag_prop,
                        #jsonschema::ConstProperty::new(
                            #content,
                            &#jsonschema::ConstSchema::object()
                                .with_properties(&[ #( #props ),* ])
                                .with_required(&[ #( #req ),* ])
                        )
                    ])
                    .with_required(&[#tag, #content])
            })
        }
    }
}

fn build_untagged_variant(
    variant: &Variant,
    v_attrs: &VariantSerdeAttrs,
    jsonschema: &TokenStream2,
) -> syn::Result<TokenStream2> {
    match &variant.fields {
        Fields::Unit => Ok(quote! { #jsonschema::ConstSchema::null() }),
        Fields::Unnamed(unnamed) if unnamed.unnamed.len() == 1 => {
            Ok(field_schema_expr(&unnamed.unnamed[0].ty, jsonschema))
        }
        Fields::Unnamed(unnamed) => {
            let elems: Vec<TokenStream2> = unnamed
                .unnamed
                .iter()
                .map(|f| field_schema_expr(&f.ty, jsonschema))
                .collect();
            Ok(quote! { #jsonschema::ConstSchema::tuple(&[ #( #elems ),* ]) })
        }
        Fields::Named(named) => {
            let (props, req) =
                build_named_fields_schema(named, v_attrs.rename_all, false, jsonschema)?;
            Ok(quote! {
                #jsonschema::ConstSchema::object()
                    .with_properties(&[ #( #props ),* ])
                    .with_required(&[ #( #req ),* ])
            })
        }
    }
}

pub fn json_schema_derive(item: TokenStream2) -> TokenStream2 {
    let input: DeriveInput = match syn::parse2(item) {
        Ok(i) => i,
        Err(e) => return e.to_compile_error(),
    };

    let container_attrs = match parse_container_serde_attrs(&input.attrs) {
        Ok(attrs) => attrs,
        Err(e) => return e.to_compile_error(),
    };

    let jsonschema = foundation_jsonschema_path();
    let serde = serde_json_path();

    let schema_expr = match &input.data {
        Data::Struct(data) => {
            match build_struct_schema(&input.ident, data, &input.attrs, &container_attrs, &jsonschema)
            {
                Ok(expr) => expr,
                Err(e) => return e.to_compile_error(),
            }
        }
        Data::Enum(data) => match build_enum_schema(&input, data, &container_attrs, &jsonschema) {
            Ok(expr) => expr,
            Err(e) => return e.to_compile_error(),
        },
        Data::Union(_) => {
            return syn::Error::new_spanned(&input, "unions are not supported by JsonSchema")
                .to_compile_error();
        }
    };

    let mut generics = input.generics.clone();
    {
        let where_clause = generics.make_where_clause();
        for param in &input.generics.params {
            if let GenericParam::Type(type_param) = param {
                let ident = &type_param.ident;
                let pred: WherePredicate = syn::parse_quote!(#ident: #jsonschema::Validatable);
                where_clause.predicates.push(pred);
            }
        }
    }

    let struct_name = &input.ident;
    let (impl_generics, ty_generics, where_clause) = generics.split_for_impl();

    quote! {
        impl #impl_generics #jsonschema::Validatable for #struct_name #ty_generics #where_clause {
            const SCHEMA: #jsonschema::ConstSchema = #schema_expr;
        }

        impl #impl_generics #jsonschema::JsonSchema for #struct_name #ty_generics #where_clause {
            fn json_schema() -> #serde::Value {
                <Self as #jsonschema::Validatable>::SCHEMA.to_value()
            }
        }
    }
}
