//! Create an in-memory platform session and connect the test host it selects.

use proc_macro::TokenStream;
use quote::quote;
use syn::parse::Parser;
use syn::{parse_macro_input, ItemFn, LitStr};

enum TestBackend {
    InMemory,
    Docker(LitStr),
    Headless,
}

fn parse_backend(attr: TokenStream) -> syn::Result<TestBackend> {
    let mut backend = TestBackend::InMemory;
    let parser = syn::meta::parser(|meta| {
        if !matches!(backend, TestBackend::InMemory) {
            return Err(meta.error("select only one platform test host"));
        }
        backend = if meta.path.is_ident("headless") {
            TestBackend::Headless
        } else if meta.path.is_ident("docker") {
            let name = if meta.input.peek(syn::Token![=]) {
                meta.value()?.parse()?
            } else {
                LitStr::new("android", meta.path.require_ident()?.span())
            };
            TestBackend::Docker(name)
        } else {
            return Err(meta.error("expected docker or headless"));
        };
        Ok(())
    });
    parser.parse(attr)?;
    Ok(backend)
}

pub fn platform_test(attr: TokenStream, item: TokenStream) -> TokenStream {
    let backend = match parse_backend(attr) {
        Ok(backend) => backend,
        Err(error) => return error.into_compile_error().into(),
    };
    let ItemFn {
        attrs,
        vis,
        sig,
        block,
    } = parse_macro_input!(item as ItemFn);

    let setup = match backend {
        TestBackend::InMemory => quote! {},
        TestBackend::Docker(name) => quote! {
            #[allow(unused_variables)]
            let docker = ::foundation_testbed::docker::TestEnvironmentBuilder::new(
                #name, session.ctx().clone(),
            )
            .connect()
            .unwrap_or_else(|error| panic!("Platform test Docker container '{}': {}", #name, error));
        },
        TestBackend::Headless => quote! {
            let __platform_test_browser = ::foundation_browser::BrowserDriver::launch_borrowed(
                ::foundation_browser::LaunchConfig::chromium(),
                session.ctx(),
            )
            .unwrap_or_else(|error| panic!("Platform test headless Chromium launch: {}", error));
            #[allow(unused_variables)]
            let page = __platform_test_browser.new_page()
                .unwrap_or_else(|error| panic!("Platform test headless Chromium page: {}", error));
        },
    };
    quote! {
        #(#attrs)*
        #[test]
        #vis #sig {
            #[allow(unused_variables)]
            let session = ::std::sync::Arc::new(
                ::foundation_platform::PlatformSession::new_test(
                    ::std::path::PathBuf::from("."),
                    ::foundation_core::valtron::Ctx::fixed(::std::sync::Arc::new(
                        ::foundation_core::valtron::MonotonicClock::new()
                    )),
                )
            );
            #setup
            #block
        }
    }
    .into()
}
