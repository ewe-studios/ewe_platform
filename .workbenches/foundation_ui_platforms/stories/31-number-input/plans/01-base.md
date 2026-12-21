# Plan for NumberInput · Base behavior

Product work remains paused. This revision awaits review. See the [feature](../features/01-base.md) and [Kit image](../../../design/explorer-review/reference/light/49-numberinput.jpg).

## Test plan

1. Count one change from 9 to 10 and none on another increase.
2. Count one change from 1 to 0 and none on another decrease.
3. From 11 reject Plus and accept Minus to 10.
4. Verify both decimal step sizes and the formatted step of 100.

## Implementation plan

Apply the directional bound before stepping. Preserve decimal precision and route Default steps to the application.
