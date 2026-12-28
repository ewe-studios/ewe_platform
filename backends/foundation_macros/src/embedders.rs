extern crate proc_macro;
use flate2::write::GzEncoder;
use flate2::Compression;
use foundation_nostd::embeddable::{DataCompression, DirectoryInfo, FsInfo, OwnedFileInfo};
use new_mime_guess::MimeGuess;
use quote::{quote, ToTokens};
use sha2::{Digest, Sha256};
use std::io::prelude::*;
use std::iter;
use std::time::SystemTime;
use std::{
    env, error, fs,
    path::{Path, PathBuf},
};
use syn::Data;
use syn::{parse_macro_input, Expr, Lit, Meta};

use proc_macro2::{Literal, Punct, Spacing, TokenStream, TokenTree};

#[allow(unused)]
#[derive(Debug)]
pub enum GenError {
    UnableToGetModifiedDate,
    UnableToGetMimeType,
    Any(Box<dyn error::Error>),
}

impl From<Box<dyn error::Error>> for GenError {
    fn from(value: Box<dyn error::Error>) -> Self {
        Self::Any(value)
    }
}

impl std::error::Error for GenError {}
impl core::fmt::Display for GenError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self:?}")
    }
}

pub fn embed_directory_on_struct(item: proc_macro::TokenStream) -> proc_macro::TokenStream {
    let ast = parse_macro_input!(item as syn::DeriveInput);

    match &ast.data {
        Data::Struct(_) => {}
        _ => panic!("Please use the macro on a struct only"),
    }

    let with_utf16 = has_attr(&ast, "with_utf16");
    let gzip_compression = has_attr(&ast, "gzip_compression");
    let brottli_compression = has_attr(&ast, "brottli_compression");

    assert!(
        !(gzip_compression && brottli_compression),
        "You can only use brotli or gzip compression and not both"
    );

    let compression = if gzip_compression && !brottli_compression {
        foundation_nostd::embeddable::DataCompression::GZIP
    } else if !gzip_compression && brottli_compression {
        foundation_nostd::embeddable::DataCompression::BROTTLI
    } else {
        foundation_nostd::embeddable::DataCompression::NONE
    };

    let Some(file_path) = get_attr(&ast, "source") else {
        panic!("A #[path=\"...\"] is required for this macro")
    };

    proc_macro::TokenStream::from(impl_embeddable_directory(
        &ast.ident,
        file_path.as_str(),
        with_utf16,
        has_attr(&ast, "always_embed"),
        &compression,
    ))
}

pub fn embed_file_on_struct(item: proc_macro::TokenStream) -> proc_macro::TokenStream {
    let ast = parse_macro_input!(item as syn::DeriveInput);

    match &ast.data {
        Data::Struct(_) => {}
        _ => {
            panic!("Only declaration on Struct is allowed")
        }
    }

    let with_utf16 = has_attr(&ast, "with_utf16");
    let gzip_compression = has_attr(&ast, "gzip_compression");
    let brottli_compression = has_attr(&ast, "brottli_compression");

    assert!(
        !(gzip_compression && brottli_compression),
        "You can only use brotli or gzip compression and not both"
    );

    let compression = if gzip_compression && !brottli_compression {
        foundation_nostd::embeddable::DataCompression::GZIP
    } else if !gzip_compression && brottli_compression {
        foundation_nostd::embeddable::DataCompression::BROTTLI
    } else {
        foundation_nostd::embeddable::DataCompression::NONE
    };

    let Some(file_path) = get_attr(&ast, "source") else {
        panic!("A #[path=\"...\"] is required for this macro")
    };

    proc_macro::TokenStream::from(impl_embeddable_file(
        &ast.ident,
        file_path.as_str(),
        with_utf16,
        &compression,
    ))
}

fn has_attr(ast: &syn::DeriveInput, attr_name: &str) -> bool {
    ast.attrs
        .iter()
        .filter(|value| value.path().is_ident(attr_name))
        .map(|value| &value.meta)
        .take(1)
        .next()
        .is_some()
}

fn get_attr(ast: &syn::DeriveInput, attr_name: &str) -> Option<String> {
    let attributed: Option<&syn::Meta> = ast
        .attrs
        .iter()
        .filter(|value| value.path().is_ident(attr_name))
        .map(|value| &value.meta)
        .take(1)
        .next();

    match attributed {
        Some(Meta::NameValue(item)) => match &item.value {
            Expr::Lit(lit) => match &lit.lit {
                Lit::Str(inner) => Some(inner.value().clone()),
                _ => None,
            },
            _ => None,
        },
        _ => None,
    }
}

static ROOT_WORKSPACE_MATCHER: &str = "$ROOT_CRATE";
static CURRENT_CRATE_MATCHER: &str = "$CURRENT_CRATE";
static CURRENT_CRATE_ALT_MATCHER: &str = "$CRATE";

#[derive(serde::Deserialize)]
struct CargoProject {
    root: PathBuf,
}

fn workspace_manifest(manifest_dir: &Path) -> PathBuf {
    let manifest = manifest_dir.join("Cargo.toml");
    let cargo = env::var_os("CARGO").unwrap_or_else(|| {
        panic!(
            "Cannot locate the Cargo workspace for {}: CARGO is missing",
            manifest.display()
        )
    });
    // Let Cargo apply its workspace rules, including explicit package membership.
    let output = std::process::Command::new(cargo)
        .args([
            "locate-project",
            "--workspace",
            "--message-format",
            "json",
            "--manifest-path",
        ])
        .arg(&manifest)
        .stderr(std::process::Stdio::inherit())
        .output()
        .unwrap_or_else(|error| {
            panic!(
                "Cannot locate the Cargo workspace for {}: {error}",
                manifest.display()
            )
        });
    assert!(
        output.status.success(),
        "Cannot locate the Cargo workspace for {}: Cargo exited with {}",
        manifest.display(),
        output.status
    );
    let project: CargoProject = serde_json::from_slice(&output.stdout).unwrap_or_else(|error| {
        panic!(
            "Invalid Cargo workspace response for {}: {error}",
            manifest.display()
        )
    });
    project.root
}

pub fn get_target_source_path(manifest_dir: &str, target_source: &str) -> PathBuf {
    let package = Path::new(manifest_dir);
    let path = if target_source.contains(CURRENT_CRATE_MATCHER) {
        target_source.replace(CURRENT_CRATE_MATCHER, manifest_dir)
    } else if target_source.contains(CURRENT_CRATE_ALT_MATCHER) {
        target_source.replace(CURRENT_CRATE_ALT_MATCHER, manifest_dir)
    } else if target_source.contains(ROOT_WORKSPACE_MATCHER) {
        let manifest = workspace_manifest(package);
        let root = manifest
            .parent()
            .and_then(Path::to_str)
            .unwrap_or_else(|| panic!("Invalid workspace manifest path: {}", manifest.display()));
        target_source.replace(ROOT_WORKSPACE_MATCHER, root)
    } else if let Some((variable, suffix)) = target_source
        .strip_prefix('$')
        .and_then(|source| source.split_once('/'))
    {
        let directory = env::var_os(variable.trim_start_matches('$'))
            .unwrap_or_else(|| panic!("Cannot read environment variable {variable}"));
        return package.join(directory).join(suffix);
    } else {
        target_source.to_owned()
    };
    package.join(path)
}

/// `path` relative to `base` when it lies under it, otherwise `path` itself.
///
/// WHY: rustc runs in the workspace root for workspace builds, but in the package
/// directory for registry builds and for `cargo package`/`cargo publish`
/// verification, while `$OUT_DIR` lives under the target directory (which may also be
/// anywhere via `CARGO_TARGET_DIR`). Embedded sources are therefore not always under
/// the working directory; their recorded path then stays absolute instead of the
/// derive panicking.
fn relative_to_or_absolute<'a>(path: &'a Path, base: &Path) -> &'a Path {
    path.strip_prefix(base).unwrap_or(path)
}

#[allow(clippy::too_many_lines)]
fn impl_embeddable_file(
    struct_name: &syn::Ident,
    target_source: &str,
    with_utf16: bool,
    compression: &foundation_nostd::embeddable::DataCompression,
) -> TokenStream {
    let cargo_manifest_dir_env =
        env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR not set");

    let manifest_dir = Path::new(&cargo_manifest_dir_env);
    let working_dir = env::current_dir().expect("get current working directory");

    let project_dir = relative_to_or_absolute(manifest_dir, &working_dir);

    let embed_file_candidate = get_target_source_path(&cargo_manifest_dir_env, target_source);

    let embed_file_path = match std::fs::canonicalize(&embed_file_candidate) {
        Ok(inner) => inner.clone(),
        Err(err) => {
            panic!(
                "Failed to call fs.exists on file: {:} due to {:?}",
                embed_file_candidate.display(),
                err
            );
        }
    };

    let embedded_file_relative_path = relative_to_or_absolute(&embed_file_path, &working_dir);

    let embeddable_file =
        get_file(&embed_file_path, with_utf16).expect("Failed to generate file embeddings");

    // let target_file_abs_tokens = Literal::string(embed_file_path.as_str());
    let target_file_tokens = Literal::string(
        embed_file_path
            .file_name()
            .expect("get name of file")
            .to_str()
            .expect("unwrap as str"),
    );

    let target_file_path_tokens = Literal::string(embed_file_path.to_str().expect("unwrap as str"));

    let etag_tokens = Literal::string(embeddable_file.etag.as_str());
    let hash_tokens = Literal::string(embeddable_file.hash.as_str());
    let project_dir_tokens =
        Literal::string(project_dir.to_str().expect("get path string for file"));
    let embedded_file_relative_path_tokens = Literal::string(
        embedded_file_relative_path
            .to_str()
            .expect("get path string for file"),
    );

    let date_modified_tokens = if let Some(inner) = embeddable_file.date_modified {
        quote! {
            Some(#inner)
        }
    } else {
        quote! {
            None
        }
    };

    let mime_type = if let Some(inner) = embeddable_file.mime_type {
        quote! {
            Some(#inner)
        }
    } else {
        quote! {
            None
        }
    };

    let embeddable_file_tokens = quote! {
        impl #struct_name {
            const _FILE_INFO: &'static foundation_nostd::embeddable::FileInfo = &foundation_nostd::embeddable::FileInfo::create(
                None,
                #target_file_path_tokens,
                #target_file_tokens,
                #embedded_file_relative_path_tokens,
                #embedded_file_relative_path_tokens,
                #project_dir_tokens,
                #hash_tokens,
                #etag_tokens,
                #mime_type,
                #date_modified_tokens,
                false,
            );
        }

        impl foundation_nostd::embeddable::EmbeddableFile for #struct_name {
            fn info(&self) -> &foundation_nostd::embeddable::FileInfo {
                &Self::_FILE_INFO
            }
        }
    };

    let file_data_tokens = match compression {
        DataCompression::NONE => {
            if cfg!(debug_assertions) {
                quote! {
                    impl foundation_nostd::embeddable::HasCompression for #struct_name {
                        fn compression(&self) -> foundation_nostd::embeddable::DataCompression {
                            foundation_nostd::embeddable::DataCompression::NONE
                        }
                    }

                    impl foundation_nostd::embeddable::FileData for #struct_name {
                        fn read_utf8(&self) -> Option<foundation_nostd::alloc::vec::Vec<u8>> {
                            extern crate std;

                            use std::fs::File;
                            use std::io::Read;

                            let mut handle = File::open(#target_file_path_tokens).expect("read target file");
                            let mut data_bytes = std::vec![];
                            handle.read_to_end(&mut data_bytes).expect("should have read file bytes");

                            Some(data_bytes)
                        }

                        fn read_utf16(&self) -> Option<foundation_nostd::alloc::vec::Vec<u8>> {
                            extern crate std;

                            use std::fs::File;
                            use std::io::Read;

                            let mut handle = File::open(#target_file_path_tokens).expect("read target file: #target_file_tokens");
                            let mut data_string = std::string::String::new();
                            handle.read_to_string(&mut data_string).expect("should have read file bytes");

                            Some(data_string.encode_utf16().flat_map(|u| u.to_le_bytes()).collect())
                        }
                    }
                }
            } else {
                let utf8_token_tree = UTF8List(embeddable_file.data.as_slice());
                let utf16_token_tree = embeddable_file
                    .data_utf16
                    .map(UTF8Vec)
                    .map_or(quote! {None}, |v| quote! { Some(#v)});

                quote! {
                    impl #struct_name {
                        /// [`UTF8`] provides the utf-8 byte slices of the file as is
                        /// read from file which uses the endiancess of the native system
                        /// when compiled by rust.
                        const _DATA_U8: &'static [u8] = #utf8_token_tree;

                        /// [`UTF16`] provides the utf-16 byte slices of the file as is
                        /// read from file which uses the endiancess of the native system
                        /// when compiled by rust.
                        const _DATA_UTF16: Option<&'static [u8]> = #utf16_token_tree;
                    }

                    impl foundation_nostd::embeddable::HasCompression for #struct_name {
                        fn compression(&self) -> foundation_nostd::embeddable::DataCompression {
                            foundation_nostd::embeddable::DataCompression::NONE
                        }
                    }

                    impl foundation_nostd::embeddable::FileData for #struct_name {
                        fn read_utf8(&self) -> Option<foundation_nostd::alloc::vec::Vec<u8>> {
                            let mut data: foundation_nostd::alloc::vec::Vec<u8> =
                                foundation_nostd::alloc::vec::Vec::with_capacity(Self::_DATA_U8.len());
                            data.extend_from_slice(Self::_DATA_U8);
                            Some(data)
                        }

                        fn read_utf16(&self) -> Option<foundation_nostd::alloc::vec::Vec<u8>> {
                            if Self::_DATA_UTF16.is_some() {
                                let mut data: foundation_nostd::alloc::vec::Vec<u16> =
                                    foundation_nostd::alloc::vec::Vec::with_capacity(Self::_DATA_U16.len());
                                data.extend_from_slice(Self::_DATA_U16);
                                return Some(data);
                            }
                            None
                        }
                    }
                }
            }
        }
        DataCompression::GZIP => {
            if cfg!(debug_assertions) {
                quote! {
                    impl foundation_nostd::embeddable::HasCompression for #struct_name {
                        fn compression(&self) -> foundation_nostd::embeddable::DataCompression {
                            foundation_nostd::embeddable::DataCompression::GZIP
                        }
                    }

                    impl foundation_nostd::embeddable::FileData for #struct_name {
                        fn read_utf8(&self) -> Option<foundation_nostd::alloc::vec::Vec<u8>> {
                            extern crate std;

                            use std::fs::File;
                            use std::io::Read;
                            use std::io::Write;
                            use flate2::write::GzEncoder;
                            use flate2::Compression;

                            let mut data_bytes: std::vec::Vec<u8> = std::vec![];

                            let mut handle = File::open(#target_file_path_tokens).expect("read target file: #target_file_tokens");
                            handle.read_to_end(&mut data_bytes).expect("should have read file bytes");

                            let mut encoder = GzEncoder::new(std::vec::Vec::new(), Compression::default());
                            encoder.write_all(data_bytes.as_slice()).expect("written data");

                            let generated = encoder.finish().expect("should finish encoding");
                            Some(generated)
                        }

                        fn read_utf16(&self) -> Option<foundation_nostd::alloc::vec::Vec<u8>> {
                            extern crate std;

                            use std::fs::File;
                            use std::io::Read;
                            use std::io::Write;
                            use flate2::write::GzEncoder;
                            use flate2::Compression;

                            let mut data_string = std::string::String::new();

                            let mut handle = File::open(#target_file_path_tokens).expect("read target file: #target_file_tokens");
                            handle.read_to_string(&mut data_string).expect("should have read file bytes");

                            let data_utf16: std::vec::Vec<u8> = data_string.encode_utf16().flat_map(|u| u.to_le_bytes()).collect();

                            let mut encoder = GzEncoder::new(std::vec::Vec::new(), Compression::default());
                            encoder.write_all(data_utf16.as_slice()).expect("written data");

                            Some(encoder.finish().expect("should finish encoding"))
                        }
                    }
                }
            } else {
                let utf8_token_tree = UTF8Vec(gzipped_vec(&embeddable_file.data));
                let utf16_token_tree = embeddable_file
                    .data_utf16
                    .map(|data| UTF8Vec(gzipped_vec(&data)))
                    .map_or(quote! {None}, |v| quote! { Some(#v)});

                quote! {

                    impl #struct_name {
                        /// [`UTF8`] provides the utf-8 byte slices of the file as is
                        /// read from file which uses the endiancess of the native system
                        /// when compiled by rust.
                        const _DATA_UTF8: &'static [u8] = #utf8_token_tree;

                        /// [`UTF16`] provides the utf-16 byte slices of the file as is
                        /// read from file which uses the endiancess of the native system
                        /// when compiled by rust.
                        const _DATA_UTF16: Option<&'static [u8]> = #utf16_token_tree;
                    }

                    impl foundation_nostd::embeddable::HasCompression for #struct_name {
                        fn compression(&self) -> foundation_nostd::embeddable::DataCompression {
                            foundation_nostd::embeddable::DataCompression::GZIP
                        }
                    }

                    impl foundation_nostd::embeddable::FileData for #struct_name {
                        fn read_utf8(&self) -> Option<foundation_nostd::alloc::vec::Vec<u8>> {
                            let mut data: foundation_nostd::alloc::vec::Vec<u8> =
                                foundation_nostd::alloc::vec::Vec::with_capacity(Self::_DATA_U8.len());
                            data.extend_from_slice(Self::_DATA_U8);
                            Some(data)
                        }

                        fn read_utf16(&self) -> Option<foundation_nostd::alloc::vec::Vec<u8>> {
                            if Self::_DATA_UTF16.is_none() {
                                return None;
                            }
                            let mut data: foundation_nostd::alloc::vec::Vec<u16> =
                                foundation_nostd::alloc::vec::Vec::with_capacity(Self::_DATA_UTF16.len());
                            data.extend_from_slice(Self::_DATA_UTF16);
                            Some(data)
                        }
                    }
                }
            }
        }
        DataCompression::BROTTLI => {
            if cfg!(debug_assertions) {
                quote! {
                    impl foundation_nostd::embeddable::HasCompression for #struct_name {
                        fn compression(&self) -> foundation_nostd::embeddable::DataCompression {
                            foundation_nostd::embeddable::DataCompression::BROTTLI
                        }
                    }

                    impl foundation_nostd::embeddable::FileData for #struct_name {
                        fn read_utf8(&self) -> Option<foundation_nostd::alloc::vec::Vec<u8>> {
                            extern crate std;

                            use std::fs::File;
                            use std::io::Read;
                            use std::io::Write;
                            use flate2::write::GzEncoder;
                            use flate2::Compression;

                            let mut data_bytes: std::vec::Vec<u8> = std::vec![];

                            let mut handle = File::open(#target_file_path_tokens).expect("read target file: #target_file_tokens");
                            handle.read_to_end(&mut data_bytes).expect("should have read file bytes");

                            let mut writer = brotli::CompressorWriter::new(std::vec::Vec::new(), 4096, 11, 22);
                            writer.write_all(data_bytes.as_slice()).expect("written data");
                            writer.flush().expect("flushed data");

                            Some(writer.into_inner())
                        }

                        fn read_utf16(&self) -> Option<foundation_nostd::alloc::vec::Vec<u8>> {
                            extern crate std;

                            use std::fs::File;
                            use std::io::Read;
                            use std::io::Write;
                            use flate2::write::GzEncoder;
                            use flate2::Compression;

                            let mut data_string = std::string::String::new();

                            let mut handle = File::open(#target_file_path_tokens).expect("read target file: #target_file_tokens");
                            handle.read_to_string(&mut data_string).expect("should have read file bytes");

                            let data_utf16: std::vec::Vec<u8> = data_string.encode_utf16().flat_map(|u| u.to_le_bytes()).collect();

                            let mut writer = brotli::CompressorWriter::new(std::vec::Vec::new(), 4096, 11, 22);
                            writer.write_all(data_utf16.as_slice()).expect("written data");
                            writer.flush().expect("flushed data");

                            Some(writer.into_inner())
                        }
                    }
                }
            } else {
                let utf8_token_tree = UTF8Vec(brottli_vec(&embeddable_file.data));
                let utf16_token_tree = embeddable_file
                    .data_utf16
                    .map(|data| UTF8Vec(brottli_vec(&data)))
                    .map_or(quote! {None}, |v| quote! { Some(#v)});

                quote! {

                    impl #struct_name {
                        /// [`UTF8`] provides the utf-8 byte slices of the file as is
                        /// read from file which uses the endiancess of the native system
                        /// when compiled by rust.
                        const _DATA_UTF8: &'static [u8] = #utf8_token_tree;

                        /// [`UTF16`] provides the utf-16 byte slices of the file as is
                        /// read from file which uses the endiancess of the native system
                        /// when compiled by rust.
                        const _DATA_UTF16: Option<&'static [u8]> = #utf16_token_tree;
                    }

                    impl foundation_nostd::embeddable::HasCompression for #struct_name {
                        fn compression(&self) -> foundation_nostd::embeddable::DataCompression {
                            foundation_nostd::embeddable::DataCompression::BROTTLI
                        }
                    }

                    impl foundation_nostd::embeddable::FileData for #struct_name {
                        fn read_utf8(&self) -> Option<foundation_nostd::alloc::vec::Vec<u8>> {
                            let mut data: foundation_nostd::alloc::vec::Vec<u8> =
                                foundation_nostd::alloc::vec::Vec::with_capacity(Self::_DATA_U8.len());
                            data.extend_from_slice(Self::_DATA_U8);
                            Some(data)
                        }

                        fn read_utf16(&self) -> Option<foundation_nostd::alloc::vec::Vec<u8>> {
                            if Self::_DATA_UTF16.is_none() {
                                return None;
                            }
                            let mut data: foundation_nostd::alloc::vec::Vec<u16> =
                                foundation_nostd::alloc::vec::Vec::with_capacity(Self::_DATA_UTF16.len());
                            data.extend_from_slice(Self::_DATA_UTF16);
                            Some(data)
                        }
                    }

                }
            }
        }
    };

    quote! {
        #embeddable_file_tokens

        #file_data_tokens
    }
}

#[allow(clippy::too_many_lines)]
fn impl_embeddable_directory(
    struct_name: &syn::Ident,
    target_source: &str,
    with_utf16: bool,
    always_embed: bool,
    compression: &foundation_nostd::embeddable::DataCompression,
) -> TokenStream {
    let cargo_manifest_dir_env =
        env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR not set");

    let manifest_dir = Path::new(&cargo_manifest_dir_env);
    let working_dir = env::current_dir().expect("get current working directory");

    let project_dir = relative_to_or_absolute(manifest_dir, &working_dir);
    let project_dir_tokens =
        Literal::string(project_dir.to_str().expect("get path string for file"));

    let embed_directory_candidate = get_target_source_path(&cargo_manifest_dir_env, target_source);

    let embed_directory_full_path = match std::fs::canonicalize(&embed_directory_candidate) {
        Ok(inner) => inner.clone(),
        Err(err) => {
            panic!(
                "Failed to call fs.exists on file: {:} due to {:?}",
                embed_directory_candidate.display(),
                err
            );
        }
    };

    let embed_directory_path = match std::fs::canonicalize(&embed_directory_full_path) {
        Ok(inner) => inner.clone(),
        Err(err) => {
            panic!(
                "Failed to call fs.exists on file: {:} due to {:?}",
                embed_directory_candidate.display(),
                err
            );
        }
    };

    let embedded_date_modified = get_file_modified_date(&embed_directory_path);
    let embedded_date_modified_tokens = if let Some(inner) = embedded_date_modified {
        quote! {
            Some(#inner)
        }
    } else {
        quote! {
            None
        }
    };

    let embedded_directory_name = get_file_name(&embed_directory_path);
    let embedded_directory_name_literal = Literal::string(embedded_directory_name.as_str());

    // let embedded_directory_root = embed_directory_path.parent();
    let embedded_directory_path_literal =
        Literal::string(embed_directory_path.to_str().expect("unwrap as str"));

    let embedded_directory_relative_path =
        relative_to_or_absolute(&embed_directory_path, &working_dir);

    let embedded_directory_relative_path_literal = Literal::string(
        embedded_directory_relative_path
            .to_str()
            .expect("unwrap as str"),
    );

    let mut collected_entries: Vec<FsInfo> = Vec::new();
    visit_dirs(
        &mut collected_entries,
        &embed_directory_path,
        &embed_directory_path,
        0,
    );

    if cfg!(debug_assertions) && !always_embed {
        let file_meta_list: Vec<TokenStream> = collected_entries
            .iter()
            .map(|item| match item {
                FsInfo::File(info) => {
                    let source_file_path = PathBuf::from(info.source_file_path.clone());
                    let file_data = get_file(&source_file_path, with_utf16)
                        .expect("Failed to generate file embeddings");

                    let file_index =
                        Literal::usize_unsuffixed(info.index.expect("should have index"));
                    let file_name = Literal::string(info.source_name.as_str());
                    let file_path_tokens = Literal::string(info.source_path.as_str());
                    let file_path_parent_tokens =
                        Literal::string(info.source_path_from_parent.as_str());
                    let disk_path_tokens = Literal::string(info.source_file_path.as_str());

                    let etag_tokens = Literal::string(file_data.etag.as_str());
                    let hash_tokens = Literal::string(file_data.hash.as_str());

                    let date_modified_tokens = if let Some(inner) = file_data.date_modified {
                        quote! {
                            Some(#inner)
                        }
                    } else {
                        quote! {
                            None
                        }
                    };

                    let mime_type = if let Some(inner) = file_data.mime_type {
                        quote! {
                            Some(#inner)
                        }
                    } else {
                        quote! {
                            None
                        }
                    };

                    quote! {
                        foundation_nostd::embeddable::FileInfo::create(
                            Some(#file_index),
                            #disk_path_tokens,
                            #file_name,
                            #file_path_tokens,
                            #file_path_parent_tokens,
                            #project_dir_tokens,
                            #hash_tokens,
                            #etag_tokens,
                            #mime_type,
                            #date_modified_tokens,
                            false,
                        ),
                    }
                }
                FsInfo::Dir(info) => {
                    let file_index =
                        Literal::usize_unsuffixed(info.index.expect("should have index"));
                    let file_name = Literal::string(info.dir_name.as_str());
                    let file_path_tokens = Literal::string(info.dir_path.as_str());
                    let disk_path_tokens = Literal::string(info.root_dir.as_str());

                    quote! {
                        foundation_nostd::embeddable::FileInfo::create(
                            Some(#file_index),
                            #disk_path_tokens,
                            #file_name,
                            #file_path_tokens,
                            #file_path_tokens,
                            #project_dir_tokens,
                            "",
                            "",
                            None,
                            None,
                            true,
                        ),
                    }
                }
            })
            .collect();

        let embeddable_file_tokens = quote! {
            impl #struct_name {
                const _FILE_INFO: &'static foundation_nostd::embeddable::FileInfo = &foundation_nostd::embeddable::FileInfo::create(
                    None,
                    #embedded_directory_path_literal,
                    #embedded_directory_name_literal,
                    #embedded_directory_relative_path_literal,
                    #embedded_directory_relative_path_literal,
                    #project_dir_tokens,
                    "",
                    "",
                    None,
                    #embedded_date_modified_tokens,
                    true,
                );

                const _ROOT_DIRECTORY: &'static str =  #embedded_directory_path_literal;
            }

            impl foundation_nostd::embeddable::FileData for #struct_name {
                fn read_utf8(&self) -> Option<foundation_nostd::alloc::vec::Vec<u8>> {
                    None
                }

                fn read_utf16(&self) -> Option<foundation_nostd::alloc::vec::Vec<u8>> {
                    None
                }
            }

            impl foundation_nostd::embeddable::EmbeddableFile for #struct_name {
                fn info(&self) -> &foundation_nostd::embeddable::FileInfo {
                    &Self::_FILE_INFO
                }
            }


            impl foundation_nostd::embeddable::EmbeddableDirectory for #struct_name {
                const FILES_METADATA: &'static [foundation_nostd::embeddable::FileInfo] = {
                    static FILES: &[foundation_nostd::embeddable::FileInfo] = &[#(#file_meta_list)*];
                    FILES
                };
            }
        };

        let file_data_tokens = match compression {
            DataCompression::NONE => {
                quote! {
                    impl foundation_nostd::embeddable::HasCompression for #struct_name {
                        fn compression(&self) -> foundation_nostd::embeddable::DataCompression {
                            foundation_nostd::embeddable::DataCompression::NONE
                        }
                    }

                    impl foundation_nostd::embeddable::DirectoryData for #struct_name {
                        const FILES_DATA: &'static [foundation_nostd::embeddable::StaticDirectoryData] = &[];

                        fn read_utf8_for(&self, target: &str) -> Option<foundation_nostd::alloc::vec::Vec<u8>> {
                            extern crate std;

                            use std::fs::File;
                            use std::io::Read;

                            let root_directory = std::path::Path::new(Self::_ROOT_DIRECTORY);
                            let target_location = root_directory.join(target);

                            if !target_location.exists() {
                                return None;
                            }

                            if target_location.is_dir() {
                                return None;
                            }

                            let mut handle = File::open(target_location).expect("read target file");
                            let mut data_bytes = std::vec![];
                            handle.read_to_end(&mut data_bytes).expect("should have read file bytes");

                            Some(data_bytes)
                        }

                        fn read_utf16_for(&self, target: &str) -> Option<foundation_nostd::alloc::vec::Vec<u8>> {
                            extern crate std;

                            use std::fs::File;
                            use std::io::Read;

                            let root_directory = std::path::Path::new(Self::_ROOT_DIRECTORY);
                            let target_location = root_directory.join(target);

                            if !target_location.exists() {
                                return None;
                            }

                            if target_location.is_dir() {
                                return None;
                            }

                            let mut handle = File::open(target_location).expect("read target file");

                            let mut data_string = std::string::String::new();
                            handle.read_to_string(&mut data_string).expect("should have read file bytes");

                            Some(data_string.encode_utf16().flat_map(|u| u.to_le_bytes()).collect())
                        }
                    }
                }
            }
            DataCompression::GZIP => {
                quote! {
                    impl foundation_nostd::embeddable::HasCompression for #struct_name {
                        fn compression(&self) -> foundation_nostd::embeddable::DataCompression {
                            foundation_nostd::embeddable::DataCompression::GZIP
                        }
                    }

                    impl foundation_nostd::embeddable::DirectoryData for #struct_name {
                        const FILES_DATA: &'static [foundation_nostd::embeddable::StaticDirectoryData] = &[];

                        fn read_utf8_for(&self, target: &str) -> Option<foundation_nostd::alloc::vec::Vec<u8>> {
                            extern crate std;

                            use std::fs::File;
                            use std::io::Read;
                            use std::io::Write;
                            use flate2::write::GzEncoder;
                            use flate2::Compression;

                            let mut data_bytes: std::vec::Vec<u8> = std::vec![];

                            let root_directory = std::path::Path::new(Self::_ROOT_DIRECTORY);
                            let target_location = root_directory.join(target);

                            if !target_location.exists() {
                                return None;
                            }

                            if target_location.is_dir() {
                                return None;
                            }

                            let mut handle = File::open(target_location).expect("read target file: #target_file_tokens");
                            handle.read_to_end(&mut data_bytes).expect("should have read file bytes");

                            let mut encoder = GzEncoder::new(std::vec::Vec::new(), Compression::default());
                            encoder.write_all(data_bytes.as_slice()).expect("written data");

                            let generated = encoder.finish().expect("should finish encoding");
                            Some(generated)
                        }

                        fn read_utf16_for(&self, _: &str) -> Option<foundation_nostd::alloc::vec::Vec<u8>> {
                            extern crate std;

                            use std::fs::File;
                            use std::io::Read;
                            use std::io::Write;
                            use flate2::write::GzEncoder;
                            use flate2::Compression;

                            let mut data_string = std::string::String::new();

                            let root_directory = std::path::Path::new(Self::_ROOT_DIRECTORY);
                            let target_location = root_directory.join(target);

                            if !target_location.exists() {
                                return None;
                            }

                            if target_location.is_dir() {
                                return None;
                            }

                            let mut handle = File::open(target_location).expect("read target file: #target_file_tokens");
                            handle.read_to_string(&mut data_string).expect("should have read file bytes");

                            let data_utf16: std::vec::Vec<u8> = data_string.encode_utf16().flat_map(|u| u.to_le_bytes()).collect();

                            let mut encoder = GzEncoder::new(std::vec::Vec::new(), Compression::default());
                            encoder.write_all(data_utf16.as_slice()).expect("written data");

                            Some(encoder.finish().expect("should finish encoding"))
                        }
                    }
                }
            }
            DataCompression::BROTTLI => {
                quote! {
                    impl foundation_nostd::embeddable::HasCompression for #struct_name {
                        fn compression(&self) -> foundation_nostd::embeddable::DataCompression {
                            foundation_nostd::embeddable::DataCompression::BROTTLI
                        }
                    }

                    impl foundation_nostd::embeddable::DirectoryData for #struct_name {
                        const FILES_DATA: &'static [foundation_nostd::embeddable::StaticDirectoryData] = &[];

                        fn read_utf8_for(&self, _: &str) -> Option<foundation_nostd::alloc::vec::Vec<u8>> {
                            extern crate std;

                            use std::fs::File;
                            use std::io::Read;
                            use std::io::Write;
                            use flate2::write::GzEncoder;
                            use flate2::Compression;

                            let mut data_bytes: std::vec::Vec<u8> = std::vec![];

                            let root_directory = std::path::Path::new(Self::_ROOT_DIRECTORY);
                            let target_location = root_directory.join(target);

                            if !target_location.exists() {
                                return None;
                            }

                            if target_location.is_dir() {
                                return None;
                            }

                            let mut handle = File::open(target_location).expect("read target file: #target_file_tokens");
                            handle.read_to_end(&mut data_bytes).expect("should have read file bytes");

                            let mut writer = brotli::CompressorWriter::new(std::vec::Vec::new(), 4096, 11, 22);
                            writer.write_all(data_bytes.as_slice()).expect("written data");
                            writer.flush().expect("flushed data");

                            Some(writer.into_inner())
                        }

                        fn read_utf16_for(&self, _: &str) -> Option<foundation_nostd::alloc::vec::Vec<u8>> {
                            extern crate std;

                            use std::fs::File;
                            use std::io::Read;
                            use std::io::Write;
                            use flate2::write::GzEncoder;
                            use flate2::Compression;

                            let mut data_string = std::string::String::new();

                            let root_directory = std::path::Path::new(Self::_ROOT_DIRECTORY);
                            let target_location = root_directory.join(target);

                            if !target_location.exists() {
                                return None;
                            }

                            if target_location.is_dir() {
                                return None;
                            }

                            let mut handle = File::open(target_location).expect("read target file: #target_file_tokens");
                            handle.read_to_string(&mut data_string).expect("should have read file bytes");

                            let data_utf16: std::vec::Vec<u8> = data_string.encode_utf16().flat_map(|u| u.to_le_bytes()).collect();

                            let mut writer = brotli::CompressorWriter::new(std::vec::Vec::new(), 4096, 11, 22);
                            writer.write_all(data_utf16.as_slice()).expect("written data");
                            writer.flush().expect("flushed data");

                            Some(writer.into_inner())
                        }
                    }
                }
            }
        };

        return quote! {
            #embeddable_file_tokens

            #file_data_tokens
        };
    }

    let embeddable_file_tokens = quote! {
        impl #struct_name {
            const _FILE_INFO: &'static foundation_nostd::embeddable::FileInfo = &foundation_nostd::embeddable::FileInfo::create(
                None,
                #embedded_directory_path_literal,
                #embedded_directory_name_literal,
                #embedded_directory_relative_path_literal,
                #embedded_directory_relative_path_literal,
                #project_dir_tokens,
                "",
                "",
                None,
                #embedded_date_modified_tokens,
                true,
            );

            pub const _ROOT_DIRECTORY: &'static str =  #embedded_directory_path_literal;
        }

        impl foundation_nostd::embeddable::FileData for #struct_name {
            fn read_utf8(&self) -> Option<foundation_nostd::alloc::vec::Vec<u8>> {
                None
            }

            fn read_utf16(&self) -> Option<foundation_nostd::alloc::vec::Vec<u8>> {
                None
            }
        }

        impl foundation_nostd::embeddable::EmbeddableFile for #struct_name {
            fn info(&self) -> &foundation_nostd::embeddable::FileInfo {
                &Self::_FILE_INFO
            }
        }
    };

    let (file_data_list, file_meta_list): (Vec<TokenStream>, Vec<TokenStream>) = collected_entries
        .iter()
        .map(|item| match item {
            FsInfo::File(info) => {
                let source_file_path = PathBuf::from(info.source_file_path.clone());
                let file_data = get_file(&source_file_path, with_utf16)
                    .expect("Failed to generate file embeddings");

                let file_index = Literal::usize_unsuffixed(info.index.expect("should have index"));
                let file_name = Literal::string(info.source_name.as_str());
                let file_path_tokens = Literal::string(info.source_path.as_str());
                let file_path_parent_tokens =
                    Literal::string(info.source_path_from_parent.as_str());
                let disk_path_tokens = Literal::string(info.source_file_path.as_str());

                let etag_tokens = Literal::string(file_data.etag.as_str());
                let hash_tokens = Literal::string(file_data.hash.as_str());

                let date_modified_tokens = if let Some(inner) = file_data.date_modified {
                    quote! {
                        Some(#inner)
                    }
                } else {
                    quote! {
                        None
                    }
                };

                let mime_type = if let Some(inner) = file_data.mime_type {
                    quote! {
                        Some(#inner)
                    }
                } else {
                    quote! {
                        None
                    }
                };

                match compression {
                    DataCompression::NONE => {
                        let utf8_token_tree = UTF8List(file_data.data.as_slice());
                        let utf16_data_line = file_data
                            .data_utf16
                            .map(UTF8Vec)
                            .map_or(quote! {None}, |v| quote! { Some(#v)});

                        (
                            quote! {
                                (
                                    #file_index,
                                    #file_path_tokens,
                                    #file_path_parent_tokens,
                                    #utf8_token_tree,
                                    #utf16_data_line
                                ),
                            },
                            quote! {
                                foundation_nostd::embeddable::FileInfo::create(
                                    Some(#file_index),
                                    #disk_path_tokens,
                                    #file_name,
                                    #file_path_tokens,
                                    #file_path_parent_tokens,
                                    #project_dir_tokens,
                                    #hash_tokens,
                                    #etag_tokens,
                                    #mime_type,
                                    #date_modified_tokens,
                                    false,
                                ),
                            },
                        )
                    }
                    DataCompression::GZIP => {
                        let utf8_token_tree = UTF8Vec(gzipped_vec(&file_data.data));
                        let utf16_token_tree = file_data
                            .data_utf16
                            .map(|data| UTF8Vec(gzipped_vec(&data)))
                            .map_or(quote! {None}, |v| quote! { Some(#v)});

                        (
                            quote! {
                                (
                                    #file_index,
                                    #file_path_tokens,
                                    #file_path_parent_tokens,
                                    #utf8_token_tree,
                                    #utf16_token_tree
                                ),
                            },
                            quote! {
                                foundation_nostd::embeddable::FileInfo::create(
                                    Some(#file_index),
                                    #disk_path_tokens,
                                    #file_name,
                                    #file_path_tokens,
                                    #file_path_parent_tokens,
                                    #project_dir_tokens,
                                    #hash_tokens,
                                    #etag_tokens,
                                    #mime_type,
                                    #date_modified_tokens,
                                    false,
                                ),
                            },
                        )
                    }
                    DataCompression::BROTTLI => {
                        let utf8_token_tree = UTF8Vec(brottli_vec(&file_data.data));
                        let utf16_token_tree = file_data
                            .data_utf16
                            .map(|data| UTF8Vec(brottli_vec(&data)))
                            .map_or(quote! {None}, |v| quote! { Some(#v)});

                        (
                            quote! {
                                (
                                    #file_index,
                                    #file_path_tokens,
                                    #file_path_parent_tokens,
                                    #utf8_token_tree,
                                    #utf16_token_tree
                                ),
                            },
                            quote! {
                                foundation_nostd::embeddable::FileInfo::create(
                                    Some(#file_index),
                                    #disk_path_tokens,
                                    #file_name,
                                    #file_path_tokens,
                                    #file_path_parent_tokens,
                                    #project_dir_tokens,
                                    #hash_tokens,
                                    #etag_tokens,
                                    #mime_type,
                                    #date_modified_tokens,
                                    false,
                                ),
                            },
                        )
                    }
                }
            }
            FsInfo::Dir(info) => {
                let file_index = Literal::usize_unsuffixed(info.index.expect("should have index"));
                let file_name = Literal::string(info.dir_name.as_str());
                let file_path_tokens = Literal::string(info.dir_path.as_str());
                let disk_path_tokens = Literal::string(info.root_dir.as_str());

                (
                    quote! {
                        (
                            #file_index,
                            #file_path_tokens,
                            #file_path_tokens,
                            &[],
                            None
                        ),
                    },
                    quote! {
                        foundation_nostd::embeddable::FileInfo::create(
                            Some(#file_index),
                            #disk_path_tokens,
                            #file_name,
                            #file_path_tokens,
                            #file_path_tokens,
                            #project_dir_tokens,
                            "",
                            "",
                            None,
                            None,
                            true,
                        ),
                    },
                )
            }
        })
        .unzip();

    let file_data_tokens = quote! {
        impl foundation_nostd::embeddable::DirectoryData for #struct_name {
            const FILES_DATA: &'static [foundation_nostd::embeddable::StaticDirectoryData] = {
                static DATA: &[foundation_nostd::embeddable::StaticDirectoryData] = &[#(#file_data_list)*];
                DATA
            };
        }
    };

    let embeddable_directory_tokens = quote! {
        impl foundation_nostd::embeddable::EmbeddableDirectory for #struct_name {
            const FILES_METADATA: &'static [foundation_nostd::embeddable::FileInfo] = {
                static FILES: &[foundation_nostd::embeddable::FileInfo] = &[#(#file_meta_list)*];
                FILES
            };
        }
    };

    let compression_value = match compression {
        foundation_nostd::embeddable::DataCompression::NONE => {
            quote! { foundation_nostd::embeddable::DataCompression::NONE }
        }
        foundation_nostd::embeddable::DataCompression::GZIP => {
            quote! { foundation_nostd::embeddable::DataCompression::GZIP }
        }
        foundation_nostd::embeddable::DataCompression::BROTTLI => {
            quote! { foundation_nostd::embeddable::DataCompression::BROTTLI }
        }
    };

    let has_compression_tokens = quote! {
        impl foundation_nostd::embeddable::HasCompression for #struct_name {
            fn compression(&self) -> foundation_nostd::embeddable::DataCompression {
                #compression_value
            }
        }
    };

    quote! {
        #embeddable_file_tokens

        #has_compression_tokens

        #embeddable_directory_tokens

        #file_data_tokens
    }
}

pub fn visit_dirs(collected: &mut Vec<FsInfo>, dir: &Path, root_dir: &Path, index: usize) {
    if dir.is_dir() {
        let root_parent = root_dir.parent().expect("get root dir");
        let dir_path_string = String::from(dir.to_str().expect("get string"));
        let dir_name = get_file_name(dir);
        let dir_date_modified = get_file_modified_date(dir);

        let directory_relative_path = dir
            .strip_prefix(root_dir)
            .expect("should be able to strip root dir");

        // let directory_relative_path = if root_dir == dir {
        //     dir.strip_prefix(root_parent)
        //         .expect("should be able to strip root dir")
        // } else {
        //     dir.strip_prefix(root_dir)
        //         .expect("should be able to strip root dir")
        // };

        let dir_item = FsInfo::Dir(DirectoryInfo {
            dir_name,
            index: Some(index),
            dir_path: String::from(directory_relative_path.to_str().expect("get string")),
            root_dir: root_dir.to_str().map(String::from).expect("get path"),
            date_modified_since_unix_epoc: dir_date_modified,
        });

        collected.push(dir_item);

        // `read_dir` order is filesystem-dependent; sort by name so the
        // embedded listing (and the generated code) is the same everywhere.
        let mut entries: Vec<fs::DirEntry> = fs::read_dir(dir)
            .expect("to read path")
            .map(|entry| entry.expect("resolve entry"))
            .collect();
        entries.sort_by_key(fs::DirEntry::file_name);

        let mut current_index = index;
        for entry in entries {
            let date_modified = get_file_modified_date(entry.path().as_path());
            let file_path_string = String::from(entry.path().to_str().expect("get string"));
            let file_name = get_file_name(entry.path().as_path());

            let entry_path = entry.path();

            let file_directory_relative = entry_path
                .strip_prefix(root_dir)
                .expect("should be able to strip root dir");

            let file_directory_parent_relative = entry_path
                .strip_prefix(root_parent)
                .expect("should be able to strip root dir");

            if entry_path.is_dir() {
                current_index += 1;
                visit_dirs(collected, entry_path.as_path(), root_dir, current_index);
            } else {
                let file_relative_str =
                    String::from(file_directory_relative.to_str().expect("get path"));
                let file_parent_relative_str =
                    String::from(file_directory_parent_relative.to_str().expect("get path"));
                let file_hash = get_file_hash(entry.path().as_path()).expect("generate hash");
                let file_etag = format!("\"{file_hash}\"");
                let file_mime_type = MimeGuess::from_path(entry.path())
                    .first()
                    .map(|v| v.to_string());

                current_index += 1;
                let file_info = OwnedFileInfo::new(
                    Some(current_index),
                    file_path_string,
                    file_name,
                    file_relative_str,
                    file_parent_relative_str,
                    dir_path_string.clone(),
                    file_hash,
                    file_etag,
                    file_mime_type,
                    date_modified,
                    entry_path.is_dir(),
                );

                collected.push(FsInfo::File(file_info));
            }
        }
    }
}

pub struct EmbeddableFile {
    pub data: Vec<u8>,
    pub data_utf16: Option<Vec<u8>>,
    pub hash: String,
    pub etag: String,
    pub mime_type: Option<String>,
    pub date_modified: Option<i64>,
}

fn get_file_name(target_file: &Path) -> String {
    target_file
        .file_name()
        .map(|value| String::from(value.to_str().expect("to create str")))
        .expect("should be string")
}

fn get_file_modified_date(target_file: &Path) -> Option<i64> {
    let file_metadata = target_file.metadata().expect("ensure to retrieve metadata");
    modified_unix_timestamp(&file_metadata)
}

fn get_file_hash(target_file: &Path) -> Result<String, GenError> {
    let mut file = fs::File::open(target_file).map_err(|err| GenError::Any(Box::new(err)))?;

    let mut file_content: Vec<u8> = Vec::new();
    file.read_to_end(&mut file_content)
        .map_err(|err| GenError::Any(Box::new(err)))?;

    Ok(generate_hash(&file_content))
}

pub fn get_file(target_file: &Path, with_utf16: bool) -> Result<EmbeddableFile, GenError> {
    let mut file = fs::File::open(target_file).map_err(|err| GenError::Any(Box::new(err)))?;

    let mut file_content: Vec<u8> = Vec::new();
    file.read_to_end(&mut file_content)
        .map_err(|err| GenError::Any(Box::new(err)))?;

    let mut file_content_utf16: Option<Vec<u8>> = None;
    if with_utf16 {
        let mut file_content_string = String::new();
        file.seek(std::io::SeekFrom::Start(0))
            .expect("should seek to start");
        file.read_to_string(&mut file_content_string)
            .map_err(|err| GenError::Any(Box::new(err)))?;

        file_content_utf16 = Some(
            file_content_string
                .encode_utf16()
                .flat_map(u16::to_le_bytes)
                .collect(),
        );
    }

    let file_content_hash = generate_hash(&file_content);
    let file_content_etag = format!("\"{file_content_hash}\"");

    let file_metadata = file
        .metadata()
        .map_err(|err| GenError::Any(Box::new(err)))?;

    let file_mime_type = MimeGuess::from_path(target_file)
        .first()
        .map(|v| v.to_string());
    let date_modified = modified_unix_timestamp(&file_metadata);

    Ok(EmbeddableFile {
        date_modified,
        etag: file_content_etag,
        hash: file_content_hash,
        mime_type: file_mime_type,
        data: file_content,
        data_utf16: file_content_utf16,
    })
}

fn generate_hash(content: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(content);
    let hash = hasher.finalize();
    base85rs::encode(&hash[..])
}

fn modified_unix_timestamp(metadata: &std::fs::Metadata) -> Option<i64> {
    metadata.modified().ok().and_then(|modified| {
        modified
            .duration_since(SystemTime::UNIX_EPOCH)
            .ok()
            .and_then(|v| v.as_secs().try_into().ok())
            .or_else(|| {
                SystemTime::UNIX_EPOCH
                    .duration_since(modified)
                    .ok()
                    .and_then(|v| v.as_secs().try_into().ok().map(|v: i64| -v))
            })
    })
}

struct UTF8Vec(Vec<u8>);

impl ToTokens for UTF8Vec {
    fn to_tokens(&self, tokens: &mut TokenStream) {
        let mut items = TokenStream::new();
        for item in &self.0 {
            items.extend(iter::once(TokenTree::from(Literal::u8_unsuffixed(*item))));
            items.extend(iter::once(TokenTree::from(Punct::new(',', Spacing::Joint))));
        }
        tokens.extend(quote! {
            &[#items]
        });
    }
}

struct UTF8List<'a>(&'a [u8]);

impl ToTokens for UTF8List<'_> {
    fn to_tokens(&self, tokens: &mut TokenStream) {
        let mut items = TokenStream::new();
        for item in self.0 {
            items.extend(iter::once(TokenTree::from(Literal::u8_unsuffixed(*item))));
            items.extend(iter::once(TokenTree::from(Punct::new(',', Spacing::Joint))));
        }
        tokens.extend(quote! {
            &[#items]
        });
    }
}

fn gzipped_vec(data: &[u8]) -> Vec<u8> {
    let mut encoder = GzEncoder::new(Vec::new(), Compression::default());
    encoder.write_all(data).expect("written data");
    encoder.finish().expect("should finish encoding")
}

fn brottli_vec(data: &[u8]) -> Vec<u8> {
    let mut writer = brotli::CompressorWriter::new(Vec::new(), 4096, 11, 22);
    writer.write_all(data).expect("written data");
    writer.flush().expect("flushed data");
    writer.into_inner()
}
