# Tower checks learnings

The success line formatted fixed environment and secret names. The scanner flagged the flow as sensitive output, although it exposed no credential value.
A fixed success message removes the formatting flow and avoids claiming that the secret value was displayed.
Test the exact emitted message with a synthetic credential fixture. Do not access a real credential for this check.

Two owner-approved requests were made. Wrangler 4.144.0 returned a generic failure. Wrangler 4.170.0 returned a response for the configured account and managed registry, but the JWT did not expose the `access` claim expected by the validator.
The response also passed the validator's basic future-expiry check, but its requested lifetime and permissions could not be verified.
No further request was made. Do not retry after a provider response when validation or storage fails. The temporary credential may remain valid, and another request could create an additional credential.
Capture command output only in memory. Validate all fields before sending the JSON secret to GitHub through standard input.
Test each parsing, validation, expiry, and storage failure path with synthetic values before the next owner-approved request.
