# wasm_clock

Worktree: .worktrees/sandbox-agent-closure

Workbench: sandbox-agent-closure

## Assignment

Fix the blocking WebAssembly clock mismatch in #2641 for the configured sandbox checks. Preserve native behavior.

## 1 · active

Fix the blocking WebAssembly clock mismatch in #2641 for the configured sandbox checks. Preserve native behavior.

## 2 · completed

Use the injected clock type across the network stack for #2641. Native polling keeps its standard time type.

Evidence: The WebAssembly network check passes. Ten native data plane tests pass. The existing privileged device test stays excluded.
