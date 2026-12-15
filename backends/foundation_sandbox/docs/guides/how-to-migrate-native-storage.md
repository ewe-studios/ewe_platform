# Bind existing native sandbox storage

Run these commands on the native host that owns the records and workload files.
Use an operator build that includes `migrate-native-storage`. Stop the control service before the upgrade.
Keep the host registry and its identity. Keep the existing state and cache settings.

To build a native operator from the source checkout, run this command on the native host:

```sh
mise exec -- cargo build --locked --profile uat -p foundation_sandbox \
  --no-default-features --features operator-cli --bin ewe_sandbox
```

If you built from source, use `target/uat/ewe_sandbox` in place of `ewe_sandbox` below.
For existing unbound data, normal startup directs you to `ewe_sandbox migrate-native-storage`.

## Show the binding

```sh
ewe_sandbox migrate-native-storage --show
```

For an upgrade the command shows the verified host identity and both canonical directories.
Check that the identity, state directory, and cache directory belong to this host.
The display command leaves the directories unbound.

## Confirm the upgrade

In a terminal on the host, run:

```sh
ewe_sandbox migrate-native-storage
```

Check the displayed values and type `yes` to confirm them.
For a non-interactive upgrade, use the exact values from the display command:

```sh
ewe_sandbox migrate-native-storage \
  --host-id "$verified_host_id" \
  --state-dir "$canonical_state_dir" \
  --cache-dir "$canonical_cache_dir"
```

The command reports that native storage is bound. Existing records and files stay in place.
Start the service with its usual settings. It verifies both roots before it restores workloads.
A fresh installation binds empty directories on first use. The upgrade command is unnecessary for a fresh host.

## Recover an interrupted upgrade

Run the display command again with the same registry and directories. Repeat confirmation if the command shows a pending migration.
The same explicit confirmation can be repeated safely after completion.
If the host or either path differs, restore the original configuration before you retry.
If a binding is missing, damaged, or belongs to a different host, keep both directories and their binding files for recovery.
The migration compares the saved enrollment identity with the configured native host identity before it binds either directory.
If the identities differ, or the configured registry has no matching identity, the command reports the mismatch and stops before binding.
Keep the saved credentials, registry, state directory, and cache directory unchanged. Report the mismatch to the operator who owns the host.
The migration requires no file cleanup. Keep the state, cache, and registry directories after the upgrade.

The [native migration checks](../../tests/cli/storage.rs) pass on Apple Silicon macOS with the operator and smaller native command builds.
They cover a command without a terminal, mismatched confirmation, file preservation, and restart.
The operator tests also reopen the saved enrollment certificate and verify a managed listener.
A startup check on the same Mac confirms that unbound existing state reports the upgrade command before it binds either directory.
The [native storage test](../../tests/native_storage.rs) for a distinct saved enrollment identity also passes on the same Mac.
