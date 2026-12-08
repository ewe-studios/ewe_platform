# Specification 99 learnings

## 8 December 2026

A build-script cfg stays inside its package. A consumer cannot read it.
A `macro_rules!` macro keeps complete items only. It cannot keep a struct field.
The runtime's role set can be wider than the app's features when a dev-dependency enables extra roles.
For that reason, `ui_todo` keeps the runtime macros as its single source of the decision.
