# Desktop date picker results

The first headless test finds no keyboard opener for the date field.
macOS then passes both focused date picker checks without ignored tests.
Enter opens the editor and Escape cancels it once.
A disabled day and an incomplete range cannot commit.
The accepted range survives closing and focus returns to the named trigger.

The full desktop language suite passes 51 tests each on macOS and Dark Tower Linux.
No tests are ignored. The Linux fixture verifies the six source paths against the archive manifest.

[Date picker issue #2366](https://github.com/ewe-studios/ewe_platform/issues/2366)
