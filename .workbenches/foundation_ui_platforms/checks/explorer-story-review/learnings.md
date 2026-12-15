# Story review findings

## Quantity guidance

The gallery card used a separate message with a range of 1 to 10.
The order form accepts whole numbers from 1 to 2000.
The preview now uses the same order settings and translated hint as the form.
A named hint lets the desktop test compare both texts before it submits a value.

## Return destination

Five story families displayed “Components” while returning to Stories.
A route test that checks only the destination misses this defect.
The route tests also check the button text. The language test changes the locale while the detail remains open.
