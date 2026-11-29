# Embed files and list mobile assets

Run these commands from the repository root.

```sh
cargo test --locked --profile uat -p foundation_macros --test test_macros_embeddeders
```

The following fixtures give the setup and assertions.

- [Use file and directory placeholders](../../tests/test_macros_embeddeders.rs)
- [Read generated mobile file metadata](../../tests/test_macros_embeddeders.rs)

The workspace fixture embeds the same file and directory from the root selected by Cargo.
It also checks the crate alias and a relative path.
The separate packages check explicit workspace membership and a standalone package excluded from its workspace.
The mobile fixture uses the manifest directory path.

The text fixture selects Unicode Transformation Format 16 (UTF-16).
The binary fixture checks the raw bytes. It does not request a text conversion.
