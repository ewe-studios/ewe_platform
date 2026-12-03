# Live count

Live count lets a second tab on the same origin see an item and the open count without a reload.

## Sub-features

- `live-second-tab` opens a second tab on the same server origin.
- `live-row` shows a new item in the second tab.
- `live-count` keeps `#open-count` equal in both tabs.
- `live-resume` replays missed count frames after a reconnect.

## How to get to it (user POV)

- Open the printed address in two tabs.
- Add an item in the first tab.
- Watch the second tab update the row and the open count.

## Driving it with drive.mjs

Preconditions:

- The doctor exits 0.
- No item is titled `Live item`.

- **Open two tabs.** The script opens two pages on one server origin. Both pages set `window.todoReady`.
- **Add in the first tab.** Type `Live item` and submit. The first tab shows the confirmed row.
- **Wait in the second tab.** The script waits for `#page` to include `Live item`.
- **Compare the count.** The script reads `#open-count` in both tabs. The texts are equal.
- **Proof.** The script writes `live-1-second-tab.png` and `evidence.json` to `.verify/ui_todo/<run-id>/`.

Run: `node .claude/skills/verify-ui_todo/scripts/drive.mjs --feature live`.

## Gotchas

- Both tabs share one origin. IndexedDB and local storage are shared, so stale pending state can appear.
- The count stream is `/live`. The server pushes a full count replacement after each mutation.
- The countdown runs in one tab only. Do not drive two countdowns at once.
- A hidden tab can defer updates. Keep the driven tab visible, or wait for the named state.
- The second tab can show a pending row before the server confirms it. Wait for the confirmed row without the `animate-pulse` class.
