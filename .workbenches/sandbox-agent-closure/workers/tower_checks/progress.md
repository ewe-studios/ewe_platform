# Tower checks progress

## Credential issuer output finding

The high-severity CodeQL finding in [PR #2321](https://github.com/ewe-studios/ewe_platform/pull/2321) concerns the success output in `ci/issue_cloudflare_registry_push_credential.py`.
The output used formatting for fixed names. It did not contain credential data.
The success message is now a fixed literal. A synthetic test checks the exact output.
The credential fixture suite passes 18 tests, and `git diff --check` passes.
No real credentials were read, issued, or stored.

The fix is on branch `fix/2321-codeql-credential-output`, based on `2faf5aa01`.
It awaits review and integration through PR #2321.

## Protected registry credential setup

Responsible worker: `tower_checks`.

Two owner-approved issuance attempts were made. Wrangler 4.144.0 returned a generic validation or storage failure.
Wrangler 4.170.0 used the configured account, `registry.cloudflare.com`, push-only scope, and 129600 requested minutes.
Its response matched the configured account and registry host. Its password decoded as a JWT with a future integer expiry.
The JWT did not provide a verifiable non-empty `access` claim. The check stopped before permission and requested-duration validation.
Neither attempt was confirmed stored. The actual permission and expiry remain unknown for both. Either request may have created a temporary credential that remains valid.
No further request was made. No credential value was printed or saved in a file. No other Cloudflare login or credential was accessed.

The existing release issue [#2076](https://github.com/ewe-studios/ewe_platform/issues/2076#issuecomment-7700646663) records the blocker.
The provider documents only `account_id`, `registry_host`, `username`, and `password` in the credential response.
The issuer now treats the password as opaque, records a conservative local deadline, and checks Basic login at the fixed registry root.
The Basic login proves authentication only. It does not prove the granted permission or provider expiry.
The synthetic suite passes 18 tests. It covers the API request, Basic login, validation, failure, and stdin-only storage path.
No live credential, login, or registry operation ran for this implementation.
