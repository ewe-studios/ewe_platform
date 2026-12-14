# Tower checks learnings

The success line formatted fixed environment and secret names. The scanner flagged the flow as sensitive output, although it exposed no credential value.
A fixed success message removes the formatting flow and avoids claiming that the secret value was displayed.
Test the exact emitted message with a synthetic credential fixture. Do not access a real credential for this check.

Cloudflare documents an opaque registry password. Its credential response does not document effective permissions or expiry.
The registry uses a Basic challenge at `/v2/`. This check proves login only. It does not prove push-only scope.
Use the requested permissions and lifetime in the API call, then apply a local deadline from request start.
Reject a documented identity mismatch, malformed response, explicit conflicting permission or expiry, unexpected Basic challenge, failed login, or redirect.
Disable proxies and redirects so the API token and registry login stay on their fixed endpoints.
Check that the protected GitHub secret does not exist before requesting a credential. Send the new secret only through standard input.
Do not retry after a provider response when validation or storage fails. A temporary credential may remain active.
Test the complete success and failure paths with synthetic transport and credentials. Do not run live auth for these tests.
The 18-test suite covers control characters in API tokens, malformed challenges, redirects, failed login, and secret-storage checks.
