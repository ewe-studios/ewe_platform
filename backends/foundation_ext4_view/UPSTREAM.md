# Upstream source and changes

This crate is based on the `ext4-view` 1.0.0 package from crates.io.
Its upstream repository is [ext4-view-rs](https://github.com/nicholasbishop/ext4-view-rs).
The source revision is [8facbf4c](https://github.com/nicholasbishop/ext4-view-rs/commit/8facbf4c2986b7e2dbdef92514d696f1559a2b90).
The original package SHA-256 digest is `0ecf6379b7cfeace5e109ccc51955afc05f5f7f2466ae0cf2697bda46afd01e6`.

The fork changes `src/timestamp.rs` to read the inode seconds field as signed.
It keeps the upstream check for nanoseconds below one billion.
The source fix addresses [issue 2218](https://github.com/ewe-studios/ewe_platform/issues/2218).
The README records this fork and its purpose.
The `test_data/raw_superblock.bin` test fixture comes from the same upstream revision.
Other source files and the upstream license files remain unchanged.

This package uses the version `1.0.1` and package name `foundation_ext4_view`.
Its Rust library keeps the name `ext4_view` for source compatibility.
The MIT and Apache License, Version 2.0, remain available under their upstream terms.
