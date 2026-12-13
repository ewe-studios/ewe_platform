mod template;

use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::Path,
};

use foundation_i18n::pattern_arguments;
use proc_macro2::{Span, TokenStream, TokenTree};
use syn::{
    parse::{Parse, ParseStream},
    spanned::Spanned,
    visit::{self, Visit},
    Expr, Ident, ItemExternCrate, ItemUse, LitStr, Macro, Token, UseTree,
};

use crate::{
    package::Package, CatalogError, IndexedMessage, KeyKind, PackageIndex, SourceLocation,
    FORMAT_VERSION,
};

pub(crate) fn scan(package: &Package) -> Result<PackageIndex, CatalogError> {
    let mut messages = BTreeMap::new();
    for path in package.files()? {
        let path_text = relative_path(&path)?;
        let contents = fs::read_to_string(package.root.join(&path))
            .map_err(|error| CatalogError::at_file(&path_text, error))?;
        let file = syn::parse_file(&contents)
            .map_err(|error| CatalogError::new(location(&path_text, error.span()), error))?;
        let mut scanner = Scanner {
            path: &path_text,
            messages: &mut messages,
            error: None,
        };
        scanner.visit_file(&file);
        if let Some(error) = scanner.error {
            return Err(error);
        }
    }

    Ok(PackageIndex {
        version: FORMAT_VERSION,
        package: package.name.clone(),
        namespace: package.namespace.clone(),
        messages: messages
            .into_values()
            .map(|mut message: IndexedMessage| {
                message.locations.sort();
                message.locations.dedup();
                message
            })
            .collect(),
    })
}

struct Scanner<'a> {
    path: &'a str,
    messages: &'a mut BTreeMap<String, IndexedMessage>,
    error: Option<CatalogError>,
}

impl Scanner<'_> {
    fn collect_call(&mut self, node: &Macro) -> Result<(), CatalogError> {
        let call: Call = syn::parse2(node.tokens.clone())
            .map_err(|error| CatalogError::new(location(self.path, error.span()), error))?;
        let source = call.source.value();
        let (key, kind) = call.key.as_ref().map_or_else(
            || (source.clone(), KeyKind::Source),
            |key| (key.value(), KeyKind::Stable),
        );
        if key.is_empty() && kind == KeyKind::Stable {
            return Err(CatalogError::new(
                location(self.path, node.span()),
                "stable key is empty",
            ));
        }

        let required = pattern_arguments(&source).map_err(|error| {
            CatalogError::new(
                location(self.path, call.source.span()),
                format_args!("malformed source pattern: {error}"),
            )
        })?;
        let mut supplied = BTreeSet::new();
        for (name, _) in &call.arguments {
            let spelling = name.to_string();
            if !required.contains(spelling.as_str()) {
                return Err(CatalogError::new(
                    location(self.path, name.span()),
                    format_args!("unknown argument {spelling:?}"),
                ));
            }
            if !supplied.insert(spelling) {
                return Err(CatalogError::new(
                    location(self.path, name.span()),
                    format_args!("duplicate argument {name:?}"),
                ));
            }
        }
        if let Some(name) = required.into_iter().find(|name| !supplied.contains(*name)) {
            return Err(CatalogError::new(
                location(self.path, node.span()),
                format_args!("missing argument {name:?}"),
            ));
        }

        self.record(
            key,
            kind,
            source,
            supplied.into_iter().collect(),
            node.span(),
        )?;
        self.visit_expr(&call.context);
        for (_, value) in &call.arguments {
            self.visit_expr(value);
        }
        Ok(())
    }

    fn record(
        &mut self,
        key: String,
        kind: KeyKind,
        source: String,
        arguments: Vec<String>,
        span: Span,
    ) -> Result<(), CatalogError> {
        let site = location(self.path, span);
        match self.messages.entry(key.clone()) {
            std::collections::btree_map::Entry::Vacant(entry) => {
                entry.insert(IndexedMessage {
                    key,
                    kind,
                    source,
                    arguments,
                    locations: vec![site],
                });
            }
            std::collections::btree_map::Entry::Occupied(mut entry) => {
                let first = entry.get_mut();
                if first.kind != kind || first.source != source {
                    let prior = &first.locations[0];
                    return Err(CatalogError::new(
                        site,
                        format_args!(
                            "conflicting key {key:?}; first appears at {}:{}:{}",
                            prior.path, prior.line, prior.column
                        ),
                    ));
                }
                first.locations.push(site);
            }
        }

        Ok(())
    }

    fn reject_alias(&mut self, span: Span, guidance: &str) {
        if self.error.is_none() {
            self.error = Some(CatalogError::new(location(self.path, span), guidance));
        }
    }
}

impl<'ast> Visit<'ast> for Scanner<'_> {
    fn visit_macro(&mut self, node: &'ast Macro) {
        if self.error.is_some() {
            return;
        }
        let result = match template::recognize(node) {
            Some(template::LanguageMacro::Text) => self.collect_call(node),
            Some(template::LanguageMacro::View(action_view)) => {
                self.collect_view(node, action_view)
            }
            Some(template::LanguageMacro::Placement(kind)) => self.collect_placement(node, kind),
            None => match opaque_call(node.tokens.clone()) {
                Some((span, name)) => Err(CatalogError::new(
                    location(self.path, span),
                    format_args!(
                        "{name}! occurs inside an opaque macro; move the call to a Rust expression"
                    ),
                )),
                None => Ok(()),
            },
        };
        if let Err(error) = result {
            self.error = Some(error);
        }
    }

    fn visit_item_use(&mut self, node: &'ast ItemUse) {
        if let Some((span, guidance)) = aliased_import(&node.tree) {
            self.reject_alias(span, guidance);
        }
        visit::visit_item_use(self, node);
    }

    fn visit_item_extern_crate(&mut self, node: &'ast ItemExternCrate) {
        if node.rename.is_some() {
            if let Some(guidance) = macro_path_guidance(&node.ident) {
                self.reject_alias(node.span(), guidance);
            }
        }
        visit::visit_item_extern_crate(self, node);
    }
}

struct Call {
    context: Expr,
    key: Option<LitStr>,
    source: LitStr,
    arguments: Vec<(Ident, Expr)>,
}

impl Parse for Call {
    fn parse(input: ParseStream<'_>) -> syn::Result<Self> {
        let context = input.parse()?;
        input.parse::<Token![,]>()?;
        let key = if input.peek(Ident) && input.peek2(Token![=]) {
            let field: Ident = input.parse()?;
            if field != "key" {
                return Err(syn::Error::new(
                    field.span(),
                    "expected a string literal or key = \"stable-name\"",
                ));
            }
            input.parse::<Token![=]>()?;
            let key = input.parse()?;
            input.parse::<Token![,]>()?;
            Some(key)
        } else {
            None
        };
        let source = input.parse()?;
        let mut arguments = Vec::new();
        while !input.is_empty() {
            input.parse::<Token![,]>()?;
            if input.is_empty() {
                break;
            }
            let name = input.parse()?;
            input.parse::<Token![=]>()?;
            arguments.push((name, input.parse()?));
        }
        Ok(Self {
            context,
            key,
            source,
            arguments,
        })
    }
}

fn macro_path_guidance(package: &Ident) -> Option<&'static str> {
    if package == "foundation_i18n" {
        Some("use the canonical foundation_i18n::text! path for catalog messages")
    } else if package == "foundation_macros" || package == "foundation_ui_runtime" {
        Some("use the qualified template macro path, such as foundation_ui_runtime::html! or foundation_macros::html!")
    } else {
        None
    }
}

fn aliased_import(tree: &UseTree) -> Option<(Span, &'static str)> {
    match tree {
        UseTree::Path(path) => {
            let guidance = macro_path_guidance(&path.ident)?;
            imported_macro(&path.tree, &path.ident).map(|span| (span, guidance))
        }
        UseTree::Rename(rename) => {
            macro_path_guidance(&rename.ident).map(|guidance| (rename.span(), guidance))
        }
        UseTree::Group(group) => group.items.iter().find_map(aliased_import),
        _ => None,
    }
}

fn imported_macro(tree: &UseTree, package: &Ident) -> Option<Span> {
    match tree {
        UseTree::Name(name) if template::macro_kind(package, &name.ident).is_some() => {
            Some(name.span())
        }
        UseTree::Rename(rename)
            if rename.ident == "self" || template::macro_kind(package, &rename.ident).is_some() =>
        {
            Some(rename.span())
        }
        UseTree::Glob(glob) => Some(glob.span()),
        UseTree::Group(group) => group
            .items
            .iter()
            .find_map(|tree| imported_macro(tree, package)),
        _ => None,
    }
}

fn opaque_call(tokens: TokenStream) -> Option<(Span, String)> {
    let tokens: Vec<_> = tokens.into_iter().collect();
    for (index, token) in tokens.iter().enumerate() {
        if let TokenTree::Group(group) = token {
            if let Some(span) = opaque_call(group.stream()) {
                return Some(span);
            }
        } else if let [TokenTree::Ident(package), TokenTree::Punct(first), TokenTree::Punct(second), TokenTree::Ident(name), TokenTree::Punct(bang), TokenTree::Group(_), ..] =
            &tokens[index..]
        {
            if first.as_char() == ':'
                && second.as_char() == ':'
                && bang.as_char() == '!'
                && template::macro_kind(package, name).is_some()
            {
                return Some((package.span(), format!("{package}::{name}")));
            }
        }
    }
    None
}

fn location(path: &str, span: Span) -> SourceLocation {
    let point = span.start();
    SourceLocation::new(path.to_owned(), point.line, point.column + 1)
}

fn relative_path(path: &Path) -> Result<String, CatalogError> {
    path.iter()
        .map(|component| component.to_str())
        .collect::<Option<Vec<_>>>()
        .map(|components| components.join("/"))
        .ok_or_else(|| CatalogError::at_file(path.display(), "source path must use Unicode"))
}
