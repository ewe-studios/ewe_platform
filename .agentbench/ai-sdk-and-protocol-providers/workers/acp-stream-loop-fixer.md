# acp-stream-loop-fixer

Worktree: .worktrees/ai-sdk-and-protocol-providers

Workbench: ai-sdk-and-protocol-providers

## Assignment

Remove loop {} in AcpModelStream::next (provider.rs line 443) and return Some(Stream::Ignore) for Metadata items per Valtron single-item return rule.

## 1 · completed

Removed loop {} from AcpModelStream::next and returned Some(Stream::Ignore) for Metadata.

Evidence: fmt exit 0, clippy -D warnings exit 0, acp_acceptance (10) + acp_integration (5) + acp_units (10) all passed.
