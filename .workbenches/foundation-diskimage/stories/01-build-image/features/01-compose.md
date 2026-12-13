# Feature 01. Compose a Linux disk from an overlay

## Terms and scope

The virtual filesystem (VFS) represents files without requiring a host directory tree.
A deletion marker hides a lower entry. An opaque directory hides its lower children.
The fourth extended filesystem (ext4) stores the resolved tree. A hard link names the same underlying file.

| Entity | Sole writer | Operation and limit |
| --- | --- | --- |
| Input layers | Caller | Supply ordered streams. The builder cannot modify them. |
| Visible tree | Overlay | Apply changes in order. A second removal keeps the entry hidden. |
| Private disk | Image writer | Write through bounded storage. Reject invalid offsets and unsupported metadata. |
| Published disk | Publisher | Replace once after verification. Failure discards only private output. |

Reuse the existing Rust overlay and VFS contracts wherever they preserve these laws.
Keep archive names separate from host paths. Grant the writer access only to the selected private storage.
Use configurable limits for payload buffers, total expansion, entry counts and capacity.
Preserve Linux metadata independently of host pathname rules. Keep device entries inside the image.
The sandbox owns execution. The prototype cannot mount the guest filesystem or invoke imported programs.

## Scenarios and laws

```gherkin
Feature: Compose a guest disk without execution
  @B1
  Rule: Later changes override earlier files
    Scenario: merge ordered layers
      Given a base configuration, a cached file and an unchanged interpreter
      When the next layer replaces the configuration and marks the cached file for deletion
      Then the output keeps the interpreter and the new configuration
      And the base stays unchanged and no cache or marker remains

  @B1
  Rule: An opaque directory hides only older children
    Scenario: apply an opaque directory
      Given a lower directory with an old child
      When an upper layer adds a new child and marks that directory opaque
      Then the new child alone remains visible
      And the result stays identical when the marker comes first

  @B2
  Rule: Names and Linux metadata survive composition
    Scenario: preserve file identities
      Given case distinct names, a hard link pair, a symbolic link and a device record
      When the builder writes the image
      Then independent inspection matches every name, byte, numeric owner, group, mode and device number
      And the hard links share one file and the symbolic link keeps its target

  @B3
  Rule: Input cannot write outside the image
    Scenario: reject unsafe paths
      Given a protected host file and separate traversal and link redirection fixtures
      When the builder processes each fixture
      Then each attempt returns a path error and the host file stays unchanged
      And the builder publishes nothing and runs no imported file

  @B4
  Rule: File length cannot determine buffer allocation
    Scenario: stream large files
      Given a file larger than the configured buffer and a source that returns short reads
      When the overlay copies the file into the writable layer
      Then all requests fit the configured bound and the final bytes match
      And measured payload buffers stay bounded as the file grows

  @B4
  Rule: Expansion cannot exceed the configured limits
    Scenario: enforce expansion limits
      Given separate fixtures that exceed the expanded byte limit and entry count limit
      When the builder consumes each fixture
      Then each build reports the exceeded limit
      And neither build leaves a partial image

  @B5
  Rule: Automatic capacity includes filesystem overhead
    Scenario: size a guest disk
      Given a compressed layer with known expanded contents and a configured free space reserve
      When the builder selects capacity automatically
      Then all files fit and inspection shows at least the requested free space
      And the output reports the guest disk capacity

  @B5
  Rule: Explicit disk capacity controls the result
    Scenario: respect explicit capacity
      Given one sufficient capacity and one capacity too small for the same contents
      When the builder uses each capacity
      Then the first disk has the requested capacity
      And the second build reports insufficient space and publishes nothing

  @B6
  Rule: Only complete verified images become visible
    Scenario: discard incomplete output
      Given an existing image and separate cases for cancellation, truncated input, write failure and failed verification
      When the builder encounters each condition
      Then the caller receives the corresponding failure and the previous image remains intact
      And the builder removes all private work files

  @B7
  Rule: The same file tree works across hosts
    Scenario: verify native images
      Given the same ordered inputs on macOS, Linux and Windows
      When each native builder produces an image without a mount or running guest
      Then independent inspection confirms the same logical tree and a clean filesystem
      And Firecracker and libkrun boot matching images and read the expected files
```

## Acceptance test contract

The following Rust scenarios name the required test operations. The prototype must supply the fixture and independent observations.
These declarations specify the tests. They do not establish a passing result.

```rust
#[scenario]
pub fn merge_ordered_layers(case: &mut ImageCase) {
    case.layered_tree().build().expect_tree(&["interpreter", "new-config"]).expect_base_unchanged();
}

#[scenario]
pub fn apply_an_opaque_directory(case: &mut ImageCase) {
    case.opaque_in_both_orders().build_each().expect_children(&["new"]);
}

#[scenario]
pub fn preserve_file_identities(case: &mut ImageCase) {
    case.linux_tree().build().expect_contents_and_metadata().expect_links_and_device();
}

#[scenario]
pub fn reject_unsafe_paths(case: &mut ImageCase) {
    case.escape_cases().build_each().expect_path_errors().expect_unchanged_host().expect_no_execution().expect_no_output();
}

#[scenario]
pub fn stream_large_files(case: &mut ImageCase) {
    case.growing_files_with_short_reads().copy_each().expect_exact_bytes().expect_bounded_requests_and_buffers();
}

#[scenario]
pub fn enforce_expansion_limits(case: &mut ImageCase) {
    case.excessive_inputs().build_each().expect_limit_errors().expect_no_output();
}

#[scenario]
pub fn size_a_guest_disk(case: &mut ImageCase) {
    case.compressed_tree().auto_size().build().expect_full_tree().expect_reserve().expect_reported_capacity();
}

#[scenario]
pub fn respect_explicit_capacity(case: &mut ImageCase) {
    case.capacity_pair().build_each().expect_exact_capacity_or_space_error().expect_no_partial_output();
}

#[scenario]
pub fn discard_incomplete_output(case: &mut ImageCase) {
    case.interruptions().build_each().expect_matching_errors().expect_old_image().expect_clean_workspace();
}

#[scenario]
pub fn verify_native_images(case: &mut ImageCase) {
    case.platform_images().build_each().expect_no_mount_or_execution().expect_equal_clean_trees().expect_both_boot_proofs();
}
```

## Verification

Implement each named test under `tests/acceptance/`. Use public operations and independent expected values.
Keep platform calls in the test driver. Put fixtures under `tests/infra/fixtures/`.
Use a separate reader to compare file digests, names, modes, owners, links and device numbers.
Measure memory and timing with the [comparison procedure](../../../RELEASE.md). Record unsupported cases as failures or missing evidence.
