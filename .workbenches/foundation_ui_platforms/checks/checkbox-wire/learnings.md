# Checkbox wire notes

The wire format stores control kinds and properties as numbers.
Append a new number for each addition. Keep the previous vocabulary row and its published bounds.

Checkbox uses the Boolean checked and indeterminate properties.
The mixed flag uses the existing Boolean value type. Switch keeps its current control kind and checked property.

The desktop observer cannot yet report a checkbox state.
The [observer issue](https://github.com/ewe-studios/ewe_platform/issues/2325) tracks that verification gap.
