# Embed files and list mobile assets

Run these commands from the repository root.

```sh
cargo test --locked --profile uat -p foundation_macros --test test_macros_embeddeders
```

The following fixtures give the setup and assertions.

- [Use file and directory placeholders](../../tests/test_macros_embeddeders.rs)
- [Read generated mobile file metadata](../../tests/test_macros_embeddeders.rs)

The fixture uses the current crate and manifest directory paths.
[Issue 1290](https://github.com/ewe-studios/ewe_platform/issues/1290) tracks workspace-root lookup through directories without a manifest.

The text fixture selects Unicode Transformation Format 16 (UTF-16).
The binary fixture checks the raw bytes. It does not request a text conversion.
