# Start specification 99

The owner approves direct source integration on 2026-12-10.

1. Read the [requirements](requirements.md) and [source findings](learnings.md).
2. Select one stable upstream revision for the submodule, installer, and generated driver interface.
3. Link upstream startup into a private child of the Linux host executable.
4. Check the release security filters and the child lifecycle.
5. Boot two guests on each supported Linux architecture.
6. Record network checks, package sizes, and lean guest results in [progress](progress.md).
7. Verify [versioned package installation](full-operator-package.md) and both Linux drivers before publishing.

Use Linux Docker or Dark Tower for Linux builds.
Use Dark Tower for the AMD64 guest tests.
Use an Arm64 Linux host with virtualization for the Arm64 guest tests.
