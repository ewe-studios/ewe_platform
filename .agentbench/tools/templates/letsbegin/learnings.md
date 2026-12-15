# Learnings

## Index

| ID | Topic | Unit | Date |
| --- | --- | --- | --- |
| L1 | <one line> | <unit> | <YYYY-MM-DD> |

An agent reads the index first. It reads only the rows that the current unit needs.

## How to write a learning

Write only a non-obvious finding. If the code or a skill already says it, do not repeat it.
Write one or two lines. State the cause and the effect. Use an arrow for cause → effect.
Show a short example only when it makes the finding clearer.
Link the source, the check, or the commit that proves it.
Do not write a diary. A learning that does not help a later agent is noise.

Good: `The key store reads the KEK before it checks the key id → a rotated key can seal with the old KEK.`

Bad: `We worked on the key store today.`

## L1

<What we learned. State the cause and the effect. One idea per paragraph.>

<Link the source, the check, or the commit that proves it.>
