# Compile every component case

Run this command from the workbench directory. Use Python and the uv package manager.

```sh
uv run --no-project --with gherkin-official==43.1.1 python -B checks/golden-set/check_all.py
```

The check compiles each Gherkin fence in the 354 component feature documents.
Each fence appears under Scenarios. A Rule fragment uses its document title as the Feature name for compilation.
Each example table row counts as one case. A fence keeps its own setup and effects.

| Source | Compiled cases |
| --- | ---: |
| Marked gallery cases | 2,035 |
| Marked supplemental cases | 33 |
| Additional feature examples | 1,027 |
| Total | 3,095 |

The check fails if a fence is misplaced, cannot compile, or yields no cases.
It also fails when a component feature is missing or a case total changes.
Several fences describe related behavior. Each case counts in the fence that defines it.

Use the [golden set gate](check.md) for the index, marker and lock checks.
The compiler checks the examples. A runtime check must verify the actual results.
