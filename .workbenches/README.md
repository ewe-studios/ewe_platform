# Workbenches

A workbench holds the work for one outcome. It replaces a specification.

Create a workbench with the `letsbegin` skill. The coordinator asks **what are we working on today**, then creates `.workbenches/<name>/` from the skill templates.
The coordinator lives in `.agents/ewe-skills/skills/letsbegin/SKILL.md`.

## Layout

```text
.workbenches/<name>/
├── WORKBENCH.md
├── GOAL.md
├── RELEASE.md
├── progress.md
├── learnings.md
├── stories/
│   └── <xx-story>/
│       ├── STORY.md
│       ├── features/<xx-feature>.md
│       ├── research/<xx-research>.md
│       └── checks/<xx-check>/{check.md, scripts, tools}
├── tasks/
│   └── <xx-task>/{task.md, scripts, tools}
├── checks/
│   └── <xx-check>/{check.md, scripts, tools}
└── tools/
    └── checks/
```

- `WORKBENCH.md` is the order and the gates.
- `progress.md` holds the active unit only. Clear it when the unit closes.
- `learnings.md` holds the lifetime record. Its index is at the top.
- Stories hold user outcomes. Tasks hold work outside a story outcome, such as continuous integration (CI), tooling, dependencies, migrations, and hooks.
- Checks are runnable evidence. A fresh agent runs every check.

## Build tooling

- [Local sccache workbench](sccache/WORKBENCH.md)
- [Set up and use the MacSSD compiler cache](sccache/guide.md)

## Legacy specifications

`specifications/` stays as a read-only record. Move one specification into a workbench only when the owner touches it.
Do not create new work under `specifications/`.
