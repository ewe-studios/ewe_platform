# Todo verification map

This directory is the maintained source for verifying the user-facing behavior of the Todo example.
Read this index before you drive the app.
Then use the matching feature file as the recipe.

## Baseline preconditions

- Run `node .claude/skills/verify-ui_todo/scripts/doctor.mjs` and require exit code 0.
- Use the prebuilt pair, unless the change needs a new build.
- Use a fresh SQLite store for each run. The drive helper creates one under `$TMPDIR`.
- Use a loopback address. The server rejects other addresses.
- Never drive an instance that this run did not start.

## Driving conventions

- Start every recipe from the baseline state, unless its preconditions say otherwise.
- Prefer the stable handles in `../SKILL.md` over DOM position.
- Treat every command as literal. Keep quoted values unchanged.
- Run browser actions through `scripts/drive.mjs`.
- Run the health check through `scripts/doctor.mjs`.
- Wait for a named state. Do not use a fixed sleep.
- Restore the seeded data after a mutation. Keep the proof artifacts in `Cleanup`.

## Proof and skip reporting

- Capture the user action and the resulting state, not only the final screen.
- UI proof includes a screenshot with the app identity visible.
- Mutation proof includes a read-only view of the SQLite store.
- Record the feature ID and the entry point with every artifact.
- Report an unreachable path with the attempted command and the unmet precondition.
- Do not report a skipped entry point as verified through a different path.

## Feature entry contract

Each feature file starts with an H1 title and one paragraph of user-visible behavior.
It then uses exactly four H2 sections in this order.

1. `Sub-features` lists short IDs with one line for each behavior.
2. `How to get to it (user POV)` lists every user entry point.
3. `Driving it with drive.mjs` starts with `Preconditions:` and pairs each user action with a command and an observable result.
4. `Gotchas` lists traps that can invalidate a run.

Keep implementation details out of the map.
Name only user paths, stable handles, required state, commands and observable proof.

## Features

- [Add a todo](./add-todo.md) covers the dialog, the save, the confirmation, the count and persistence.
- [Complete a todo](./complete-todo.md) covers completion, reopening, the count and the Done filter.
- [Delete a todo](./delete-todo.md) covers the delete dialog, the confirm and the store.
- [Filter and search](./filter-search.md) covers All, Open, Done and the title search.
- [Live count](./live-sync.md) covers two tabs on one origin and the live count push.
