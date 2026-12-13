# Local patch for ext4-view 1.0.0

- Upstream repository is [ext4-view-rs](https://github.com/nicholasbishop/ext4-view-rs).
- Release source revision is [8facbf4c](https://github.com/nicholasbishop/ext4-view-rs/commit/8facbf4c2986b7e2dbdef92514d696f1559a2b90).
- Package SHA-256 digest is `0ecf6379b7cfeace5e109ccc51955afc05f5f7f2466ae0cf2697bda46afd01e6`.
- Upstream main at [9e1420e2](https://github.com/nicholasbishop/ext4-view-rs/blob/9e1420e2e72afe62f2824c8cd1316d81fdd3bdec/src/timestamp.rs#L35-L42) has the same unsigned conversion.

This directory keeps the published source, manifest, readme, and both license files.
The only source change is in `src/timestamp.rs`. Interpret the raw seconds as a signed 32-bit value before adding the epoch bits.
Keep the existing nanosecond check. See [issue 2218](https://github.com/ewe-studios/ewe_platform/issues/2218).
The integration removed five trailing spaces from upstream README and metadata diagram lines.
It made no other edits to upstream source files.

Remove the local patch when a stable upstream release includes the signed decoder and passes the sandbox timestamp tests.
