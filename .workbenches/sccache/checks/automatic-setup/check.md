# Check automatic Cargo configuration

Run the [setup guide](../../guide.md#setup) on a Mac with the pinned tools.
Start at the repository root.

```sh
bash .workbenches/sccache/checks/automatic-setup/check.sh
```

The [check](check.sh) uses temporary registration records and simulated active build directories.
It starts an isolated service under the assigned MacSSD storage and removes its own files on exit.
It leaves the live service and registered homes unchanged.

## What the check verifies

- A preview leaves the original home unchanged. Installation enrolls it.
- A build inside a nested worktree defers that worktree. The parent remains eligible.
- Storage setup enrolls a later home with separate package locks and target files.
- Both homes select the same wrapper without a Mise marker or a wrapper variable.
- A second installation keeps the user configuration and skips an unrelated repository.
- Plain Cargo builds the same dependency path in each home with incremental compilation off for acceptance tests.
- Removal keeps user settings intact. A preview of removal leaves the managed settings in place.

## Results on macOS, 2026-12-15

The check moves each target profile aside before a repeat.
Each row shows the result for one library request with sccache 0.18.0.

| Input | Home A | Home B | Program output in both homes |
| --- | --- | --- | --- |
| Original source | Miss | Miss | 41 |
| Same source | Hit | Hit | 41 |
| Changed source | Miss | Miss | 42 |

The service reports two hits, four misses and no cache read or write errors.
The first build in home B misses despite the shared dependency path.
[Issue 2457](https://github.com/ewe-studios/ewe_platform/issues/2457) tracks this limit.
The nested directory regression reproduced before the fix for [issue 2458](https://github.com/ewe-studios/ewe_platform/issues/2458).
