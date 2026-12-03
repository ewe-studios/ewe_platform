# Spec 56 Learnings

## ACME DNS wait (2026-12-04)

- **Do not measure a concurrency property with a total-time bound that
  includes other work.** The ACME DNS wait test compared the whole provision
  time with a 3 s limit. The mock CA HTTP flow added about 1.4 s to the 2 s
  async wait, so the test failed on macOS even though the wait yields.
- **Measure the future that must stay schedulable.** A blocking wait stops the
  heartbeat timers. The heartbeat then takes about 12 s instead of 2 s. This
  measurement does not depend on the HTTP flow time (#1545).
- **A timing test needs a margin larger than the runner's jitter.** On the
  loaded macOS runner the 2 s heartbeat took up to 3.9 s, which overlaps the
  4 s blocking case. A 10 s wait separates the yielding case (near 2 s) from
  the blocking case (near 12 s) (#1545).
