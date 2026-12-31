# Pending sign-in expiry

## Decision

Configure the lifetime of a pending sign-in record. At creation, calculate and store its deadline using the injected wall clock. Allow consumption only while the clock is before the stored deadline. Deny consumption at and after the deadline, even if the record still exists. Each backend chooses how to remove expired records.

## Example

A record created at 10:00 with a five-minute lifetime expires at 10:05. A claim just before 10:05 can succeed. At 10:05 or later, the store denies the claim.

## Check

Use the same test cases for memory, D1, Durable Object SQLite, libSQL, and Turso. Use separate records and test just before, exactly at, and after the deadline. Keep cleanup disabled during these checks. [Storage design](04-runtime-and-storage.md) · [Runtime acceptance](05-runtime-acceptance.md)
