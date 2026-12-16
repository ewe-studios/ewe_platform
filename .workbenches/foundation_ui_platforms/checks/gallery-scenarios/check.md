# Check the gallery examples

Run this command from the workbench directory with Python and the uv package manager.

```sh
uv run --no-project --with gherkin-official==43.1.1 python -B checks/gallery-scenarios/check.py
python3 -B checks/visual-reference/check.py
```

The first command compiles the examples for all 84 gallery pages.
Each example needs setup, one action and a visible result. Each name must identify one example on its page.
The second command checks the Kit images, their links and the section captions.

These commands check documents. They do not operate the application.
For each example, compare the result with the specified values and the matching Kit image.
Record the host, delivery mode and actual result. Keep the case open if a driver cannot observe the result.
