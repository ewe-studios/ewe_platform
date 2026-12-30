# adversarial-story-01-r2

Worktree: .worktrees/ai-sdk-and-protocol-providers

Workbench: ai-sdk-and-protocol-providers

## Assignment

Fresh read-only adversarial re-review of revised Story 01 specification

## 1 · completed

Completed second fresh adversarial review. Caught 3 Critical and 5 real High gaps (plus 1 false positive on mandatory Rust runtime section).

Evidence: C1 edge worker sync CPU preemption limit, C2 secret redaction on stream payloads + header/key-name scrubbing + cloud credential fields, C3 DNS rebinding + explicit env map origin (never host OS env), H1 idle timeout pause under backpressure, H2 queued event drain on completion/failure, H3 pending->completed transition, H4 redirect credential stripping + hop limit + canonical host/port/IDN/userinfo, H5 forbid persistent JS storage and eval/new Function.
