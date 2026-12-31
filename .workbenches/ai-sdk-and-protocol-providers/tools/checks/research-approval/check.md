---
id: research-approval
trigger: during-writing
order: 01
scope: every research note
severity: high
---

# Check 01: Every research note has an explicit owner approval

## Purpose

Fail when a research note has no evidence that the owner approved it and understood it.
This check protects the rule that the workbench records only settled work.
A technical decision note includes the agreed decision, its reason, and a short questions and answers section.
The owner confirms the decision and approves the note before the coordinator records it.

## Falsifies

The claim that every research note was discussed with the owner and approved.

## Prerequisites

- The note is a Markdown file under a `research/` directory.
- The session transcript is available under the Claude project directory.

## Required note metadata

Choose a quote that states both approval and understanding.
For example: "I understand this research and I approve it."
The script checks the approval term. The coordinator checks that the quote also shows understanding.

```yaml
---
approved: true
approved-by: user
approval-quote: "Yes, I approve this research note."
session-id: <session identifier>
content-sha256: <hash>
---
```

The hash covers the note body only. It starts after the closing `---` line.
Line endings are normalized to `\n`. The body ends with exactly one newline.

Compute the hash after you write the body:

```bash
python3 .workbenches/<name>/tools/checks/research-approval/check.py --hash \
  stories/<xx-story>/research/<xx-note>.md
```

## Commands

Check one note:

```bash
python3 .workbenches/<name>/tools/checks/research-approval/check.py \
  stories/<xx-story>/research/<xx-note>.md
```

Check every note in the workbench:

```bash
find .workbenches/<name>/stories -path '*/research/*.md' -print0 \
  | xargs -0 -n1 python3 .workbenches/<name>/tools/checks/research-approval/check.py
```

## Expected observation

- exit code `0` for every note
- one `PASS: <note>: approved by user at <time> (<session>)` line for each note

## Failure meaning

- `missing <key>`: the note has no approval metadata.
- `content-sha256 does not match`: the note changed after approval.
- `approval-quote has no approval term`: the quote is not an approval.
- `the quote is not a user message`: the transcript has no matching owner statement.
- `session <id> not found`: the session identifier is wrong or the transcript moved.

## Hook

Add the check as a `PreToolUse` hook. It blocks a write to a note under `research/` when the check fails.

```json
{
  "hooks": {
    "PreToolUse": [
      {
        "matcher": "Write|Edit",
        "hooks": [
          {
            "type": "command",
            "command": "$CLAUDE_PROJECT_DIR/.workbenches/<name>/tools/checks/research-approval/check.py --hook"
          }
        ]
      }
    ]
  }
}
```

The hook reads the tool input from standard input. It exits `0` for a different path.
It exits `2` and prints the reason when the note fails.

## Evidence for the fresh agent

Return:

1. the command
2. the exit code
3. the full output
4. the note path and the matched user message time
