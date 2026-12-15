---
id: desktop-form-keyboard
trigger: workbench
scope: Time segment keyboard actions and questionnaire validation focus
---

# Check desktop time and questionnaire input

Run the simulated desktop keyboard tests.

```sh
cargo test --locked --offline --profile uat -p foundation_ui_native \
  --features desktop-headless-tests --test desktop_language forms_keyboard
```

Press Tab to enter the time field. Press Right to select minutes.
Press Up at 10:59. Check that the time is 10:00 and the action runs once.
Press Tab to leave the field.
Type two valid digits in one segment. Verify that only the complete value reaches the action.
Reject an invalid pair. Enable advance and verify that focus goes to the next named segment.

Submit the questionnaire with one unanswered required item.
Check focus on that named item and read its error.
Enter the answer and submit again. Check that one submission includes the earlier answer.

[Results](progress.md) · [Findings](learnings.md)
