# Check the component specification golden set

Use a clean checkout of the accepted revision. Run these commands from the repository root.
Install Python 3 and the uv package manager before running the checks. The first run can download the pinned Gherkin parser.

```sh
bench=.workbenches/foundation_ui_platforms
gate="$bench/checks/golden-set"
uv run --no-project --with gherkin-official==43.1.1 python -B -m unittest discover -s "$gate"
uv run --no-project --with gherkin-official==43.1.1 python -B "$gate/check_all.py"
uv run --no-project --with gherkin-official==43.1.1 python -B "$gate/check.py"
python3 -B "$bench/checks/06-spec-lock/check.py" check . "$bench/spec-lock.json"
```

The [full check](check-all.md) compiles 3,095 cases and checks their placement under Scenarios.
The golden set check matches the component index with the story directories, feature records and gallery cases.
It compiles fenced Gherkin in each gallery record’s Scenarios section.
It compares the compiled case count on each page with the index.
It compiles supplemental cases from all feature records and rejects separate Gherkin files under checks.

Each case needs a name, setup, at least one action and an outcome after the action.
A case can observe the initial state and use multiple actions.
An outline expands each example row into a case. Rows with the same fixed title need distinct compiled steps.
These checks validate the written examples. Run the application to verify the actual results.

Expect 118 stories, 354 feature records, 84 gallery records and 2,035 gallery cases.
Count the 33 supplemental cases separately. The lock must list exactly 592 distinct paths.
Lock each story record, its three feature records and its visual reference map.
Also lock the image and asset inventories.
The separate lock check verifies the working files and their Git history.
Use the [visual reference check](../visual-reference/check.md) to check image contents and assignments.

## List the lock paths

After the owner approves the inputs, use this command to list the files for the [specification lock tool](../06-spec-lock/check.md).
The list uses paths from the repository root.

```sh
uv run --no-project --with gherkin-official==43.1.1 python -B "$gate/check.py" --list-files
```

Use `--lock <path>` to compare a proposed lock with the required membership.
Run the separate lock check on that file to verify its content and history.
