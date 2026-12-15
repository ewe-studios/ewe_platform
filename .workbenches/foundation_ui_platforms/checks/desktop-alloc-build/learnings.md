# Allocation-only build findings

The desktop feature enables the standard library prelude and hides missing allocation trait imports.
TimeField uses a standard library prelude method to copy a string slice for a named segment action.
An explicit `String::from` uses the same existing allocation type in all builds.

Run the allocation-only library check beside the simulated desktop checks when public rendering changes.
The native package test gates verify the same library through its normal test build.
