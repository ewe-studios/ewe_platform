//! Start the `protoc-gen-connect-ewe` Protocol Buffers compiler plugin.

fn main() -> Result<(), Box<dyn std::error::Error>> {
    foundation_connectrpc_codegen::cli::run_main()
}
