# agy-acp-wire-prober

Worktree: .worktrees/ai-sdk-and-protocol-providers

Workbench: ai-sdk-and-protocol-providers

## Assignment

Probe live agy acp stdio JSON-RPC 2.0 handshake and streaming update shapes.

## 1 · completed

Probed live agy acp JSON-RPC 2.0 handshake, streaming notifications, model selection, and minimal env.

Evidence: initialize/session/new/session/prompt succeeded with {PATH,HOME,USER,TMPDIR}; currentModelId=gemini-4-neon-high; sessionUpdate emits agent_thought_chunk, agent_message_chunk, usage_update, available_commands_update, session_info_update, config_option_update.
