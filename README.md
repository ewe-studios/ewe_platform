# Ewe Platform

When I started Ewe Platform, I wanted a framework that reflected how I like to build applications. I tried to keep my own way of putting an application together separate from the pieces someone else could reuse. I had no plans to build an event execution engine from scratch or an artificial intelligence (AI) framework.

[Valtron](backends/foundation_core/README.md) and my [AI framework](backends/foundation_ai/README.md) grew out of what I learned while building the platform. My approach to asynchronous work spread into the standalone crates as I reused them. I want those crates to work with async Rust and with ordinary synchronous code where each fits.

I worked through many of the original designs by hand. Later, AI helped me revisit those designs, find bugs in them, and work through changes. I still make the design decisions and take responsibility for what ships.

One alpha label for the whole platform feels wrong to me. Many crates are stable and useful on their own. Other parts are still changing. Check the crate you plan to use for its current interface and supported targets.

## Runtime and Rust foundations

Start here for the executor, shared types, and other Rust building blocks.
See the [full crate catalog](CRATES.md) for networking, storage, user interfaces, deployment, and development tools.

- [`foundation_core`](backends/foundation_core/Cargo.toml) — Valtron executor, task and stream primitives, and shared runtime utilities.
- [`foundation_compact`](backends/foundation_compact/Cargo.toml) — Cross-platform clocks, entropy, random values, and identifiers.
- [`foundation_conditional`](backends/foundation_conditional/Cargo.toml) — Macros that select blocks of Rust code by feature.
- [`foundation_config`](backends/foundation_config/Cargo.toml) — Load typed configuration from TOML files.
- [`foundation_context`](backends/foundation_context/Cargo.toml) — Typed context for application services such as clocks and randomness.
- [`foundation_errstacks`](backends/foundation_errstacks/Cargo.toml) — Error traces that carry context and work without the standard library.
- [`foundation_logging`](backends/foundation_logging/Cargo.toml) — Structured tracing with configurable filters and output formats.
- [`foundation_macros`](backends/foundation_macros/Cargo.toml) — Procedural macros for runtime, schema, test, and user interface code.
- [`foundation_nostd`](backends/foundation_nostd/Cargo.toml) — Shared primitives for Rust code with or without the standard library.
- [`foundation_signals`](backends/foundation_signals/Cargo.toml) — Reactive signals and computed values without a renderer dependency.

## Contributions

For now, I take contributions through [GitHub issues](https://github.com/ewe-studios/ewe_platform/issues). I welcome bug reports and ideas, and I handle the implementation with AI assistance. The [contribution guide](CONTRIBUTION.md) explains what to include.

## Thanks

Thanks to [Tokio](https://tokio.rs/), [smol](https://github.com/smol-rs/smol), [Tauri](https://tauri.app/), and [Turso](https://turso.tech/). I appreciate the work behind these projects and what I have learned from them.

## License

Licensed under either of

- [Apache License, Version 2.0](LICENSE_APACHE) ([license text](https://www.apache.org/licenses/LICENSE-2.0))
- [MIT license](LICENSE_MIT) ([license text](https://opensource.org/licenses/MIT))
