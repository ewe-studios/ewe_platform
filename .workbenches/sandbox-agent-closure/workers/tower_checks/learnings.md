# Tower checks learnings

The success line formatted fixed environment and secret names. The scanner flagged the flow as sensitive output, although it exposed no credential value.
A fixed success message removes the formatting flow and avoids claiming that the secret value was displayed.
Test the exact emitted message with a synthetic credential fixture. Do not access a real credential for this check.
