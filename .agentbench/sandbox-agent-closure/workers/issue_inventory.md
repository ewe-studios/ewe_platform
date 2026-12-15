# issue_inventory

Worktree: .worktrees/sandbox-workstream

Workbench: sandbox-agent-closure

## Assignment

Reconcile the linked issue register with live GitHub states and severity across specifications 77, 83, 92 and 100.

## 1 · completed

Reconciled all 238 unique issue rows in the sandbox and AI remote procedure call progress register against the live GitHub open issue list. GitHub returned 441 open issues; 70 tracked issues remain open and 168 are closed. The open severity totals are 5 high, 37 medium, 27 low, and 1 unspecified. Fourteen rows marked open in the snapshot are now closed: #1580, #1581, #2132, #2289, #2290, #2309, #2310, #2319, #2320, #2324, #2327, #2329, #2330, and #2364. No tracked issues were newly open against the snapshot. The five remaining high-severity issues are #447, #1784, #2076, #2167, and #2317. Issue #1598 has no severity label.

Evidence: gh issue list --state open --limit 1500 --json number,title,labels,state; parsed .workbenches/resumables/sandbox-ai-rpc.progress.md into 238 unique issue rows; live status/severity matched by issue number. No issues or progress rows changed.
