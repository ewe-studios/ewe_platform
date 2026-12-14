# Desktop editor input findings

An input may receive a supplied value before it receives a local draft.
The host reads that value when editing starts.
Editor history follows the control name through a replacement.
History resumes when the application returns the same accepted draft.

Each revision step changes one line position.
The two panes render from that shared position and keep their separate names.
