# Change a number within its limits

I can enter a number or change it one step at a time.
When I reach the upper limit, another increase leaves the value unchanged.

## Features

- [Step within the allowed range](features/01-step-limits.md)
- [Recover an incomplete draft, apply grouping and change step size](../../../checks/explorer-coverage/03-forms.md#numberinput)
- [Review the disabled field, suffix and custom controls](../../03-enter/catalog.md)

## Components

`TextInput` supplies the editable field. Two `Button` instances supply the decrease and increase actions.
`NumberInput` owns the range and step rules. The [correction workflow](../../03-enter/STORY.md) uses the result.
The [reference image](../../../design/explorer-review/reference/light/49-numberinput.jpg) shows the examples.
The [desktop record](../../../checks/desktop-number-input-review/progress.md) lists prior checks.
This record indexes existing examples. It adds no implementation approval.
