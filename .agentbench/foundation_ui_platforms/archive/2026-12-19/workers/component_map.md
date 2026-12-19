# component_map

Worktree: .worktrees/foundation_ui

Workbench: foundation_ui_platforms

## Assignment

Check existing component module and composition boundaries before restructuring the story plan.

## 1 · completed

NumberInput composes TextInput and Button. The existing forms file also owns other controls. The Explorer panel count does not count public components.

Evidence: The NumberInput fields and constructor in foundation_ui/src/components/forms.rs show the public child types. The source map distinguishes modules and demonstrations.
