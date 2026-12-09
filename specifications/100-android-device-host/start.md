# Goal

Give Rust applications and the screen driver one handle for an Android emulator or phone.
Supply the device operations through one reusable Kotlin component in our Android library.
Let Rust use that component inside its process or through one persistent helper.
Compare both modes before choosing a default.

Read the [requirements](requirements.md) for the agreed device operations and ownership rules.
See [verification status](progress.md) for the results of the two host probes.
