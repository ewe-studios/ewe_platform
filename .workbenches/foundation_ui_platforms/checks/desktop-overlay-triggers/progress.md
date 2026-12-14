# Desktop overlay trigger results

The first native tests fail to show the hover card and keyboard tooltip.
The first Escape test leaves the anchored popover open.
The corrected macOS run passes all three focused scenarios without ignored tests.

The joint simulated desktop suite passes 172 tests on macOS and Dark Tower Linux.
Desktop Language passes 72, Desktop Visual Components passes 61, and Native Integration passes 39.
No tests are ignored. The Linux fixture verifies the 18 source paths.
The source archive digest is `f5b744889a97111579b2250ef5569e4003b047727b2dd9bf1cbeb0b20cff2be5`.

[Desktop overlay issue #2381](https://github.com/ewe-studios/ewe_platform/issues/2381)
