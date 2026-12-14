# Tower checks learnings

The success line formatted fixed environment and secret names. The scanner flagged the flow as sensitive output, although it exposed no credential value.
A fixed success message removes the formatting flow and avoids claiming that the secret value was displayed.
Test the exact emitted message with a synthetic credential fixture. Do not access a real credential for this check.

Two owner-approved requests were made. Wrangler 4.144.0 returned a generic validation or storage failure. Wrangler 4.170.0 matched the configured account and managed registry, but its JWT did not expose the `access` claim expected by the validator.
The 4.170.0 response passed the basic future-expiry check, but its requested lifetime and permissions could not be verified.
Neither request was confirmed stored. Either temporary credential may remain valid. No further request was made. Do not retry when validation or storage fails.
Capture command output only in memory. Validate all fields before sending the JSON secret to GitHub through standard input.
Test each parsing, validation, expiry, and storage failure path with synthetic values before the next owner-approved request.
