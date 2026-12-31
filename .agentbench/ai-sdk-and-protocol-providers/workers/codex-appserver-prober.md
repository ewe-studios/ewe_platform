# codex-appserver-prober

Worktree: .worktrees/ai-sdk-and-protocol-providers

Workbench: ai-sdk-and-protocol-providers

## Assignment

Probe live codex app-server --listen stdio:// JSON-RPC 2.0 handshake, thread/turn methods, model IDs, and streaming notifications.

## 1 · completed

Probed live codex app-server --listen stdio:// --forced-login-method chatgpt.

Evidence: Verified initialize/initialized/thread/start/turn/start/turn/interrupt, model/list (gpt-6.3-astra default), streaming item/agentMessage/delta + thread/tokenUsage/updated + turn/completed with minimal {HOME,PATH,TMPDIR,USER} env.
