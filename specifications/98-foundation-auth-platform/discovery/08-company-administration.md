# Company administration

## Decision

A Company Admin can invite ordinary members and view linked sign-in methods within their own company. Only the sole SuperAdmin can grant or revoke roles. Check company administration permissions against the company session and Cedar policy for the selected company.

## Example

An administrator for Company A can invite an ordinary member to Company A. The administrator can view linked sign-in methods for a Company A member. The administrator cannot use that session to perform either operation in Company B or to grant a role in Company A.

## Check

Verify that the Company Admin can perform both operations in their own company. Deny the same operations for an ordinary member and for an administrator from another company. Verify that only the SuperAdmin can grant and revoke roles. [Ownership and tenancy](02-ownership-and-tenancy.md) · [Sign-in and membership](03-login-and-membership.md)
