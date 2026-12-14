# Recover a message evidence

[Story](STORY.md) · [Scenarios](features/01-outcome.md) · [Technical plan](plans/01-outcome.md)

The shared attachment state tracks the active retry separately from its identity.
Removing an attachment invalidates its attempt. An old result cannot restore it.
The Explorer replaces the attachment subtree and keeps its draft field mounted.

| Scenario | Application check |
| --- | --- |
| I see one attached file | Retry the failed file. Check one attached file and one completed attempt. |
| The removed file stays absent | Remove the failed file. Edit the same draft after removal. |
| Remove a file during a retry | Start the held attempt, remove the attachment, and deliver that attempt's result. Check zero completed attachments. |

The Explorer uses a controlled completion action with a sample attachment.
Headless Chromium passes all three cases in both delivery modes. It verifies one retry, the absent file after removal and the same editable draft.
Live native hosts, restoring a draft through a full view change, actual file pickers and speech remain open.
