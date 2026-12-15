# Desktop correction findings

The desktop detail panel bounds stay fixed even when a row of fixed-width controls extends beyond them.
A wrap utility keeps the original target names and action bindings.

The count badge remains an overlay so a pointer event can reach the attached control.
An icon badge needs its own space to keep a text label readable.
Use the logical end of the text in both reading directions.

An action can replace a correctly styled control with plain content.
The Button check measures its face before and after the update.


EditorDiff text keeps its selectable behavior when a parent cell controls the width.
Applying a column size to the selectable text itself loses that size during native rendering.

The Updated list workflow starts in French.
The return-label test expects the French label for that route and English for the other routes.
