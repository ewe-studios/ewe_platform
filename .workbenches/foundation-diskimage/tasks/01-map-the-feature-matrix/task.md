# Map the test matrix

## Outcome

Record supported crate features and test commands for each platform before implementing the prototype.
This task covers build configuration. The [story](../../stories/01-build-image/STORY.md) covers behaviour.

| Target | Verification |
| --- | --- |
| Apple Silicon | Overlay, builder, independent image inspection and libkrun boot |
| Dark Tower Linux | Overlay, builder, independent image inspection and Firecracker boot |
| Dark Tower Windows | Native overlay and builder tests, then independent inspection of the output on Linux |

Run `cargo metadata --locked --no-deps --format-version 1` to inspect the workspace.
Check the existing overlay tests under `backends/foundation_nativeapis/tests`.
Record the exact commands and features for each crate. Check the package matrix in `ci/packages.toml`.
Count native test cases. Compilation alone cannot pass a test row.
Use isolated scratch files and remove only files that the check creates.
