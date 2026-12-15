# foundation_ext4_view

This crate reads fourth extended filesystem (ext4) images in Rust.
It keeps the upstream `ext4_view` library name and adds signed inode timestamps.

The crate is a source-compatible fork of upstream `ext4-view` 1.0.0.
It interprets the inode seconds field as a signed 32-bit value.
It keeps the upstream nanosecond range check.
The [source record](UPSTREAM.md) identifies the upstream release and changes.

Use either the MIT License or the Apache License, Version 2.0.
See [LICENSE-MIT](LICENSE-MIT) and [LICENSE-APACHE](LICENSE-APACHE).
