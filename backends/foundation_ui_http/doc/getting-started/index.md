# Getting started

[Crate manual](../index.md)

Use a native Rust host and the default crate features. The exercise builds the view in a test.
Run it from the repository root.

```sh
cargo test --locked --profile uat -p foundation_ui_http --test integration handler_keeps_its_original_tree_and_encodes_a_full_view
```

The public handler returns `Buy milk`. The writer emits a full view with media type `application/vnd.ewe.frame`.
The test reads the frame back and checks its full-view operation. [Route exercise](../../tests/response.rs)

In an application, register a view with `router.mount(initial)?`. Install typed services in the host context before middleware creates the request.
See the existing route and signed view examples for the complete handler. [View routes](../../README.md#foundation-view-routes)
