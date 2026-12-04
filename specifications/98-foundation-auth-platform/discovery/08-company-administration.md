# Company administration

## Decision

A tenant has exactly one TenantOwner. The SuperAdmin appoints or transfers the TenantOwner.
A TenantOwner can invite a Member or an Admin and view linked sign-in methods in that tenant.
An Admin can invite a Member and view linked sign-in methods in that tenant.
Only the SuperAdmin grants or removes other tenant roles directly.
Check tenant administration permissions against the tenant session and Cedar policy for the selected tenant.

A transfer replaces all of the former owner's tenant policies. The former owner becomes a Member with only the membership policy. The new owner receives the full TenantOwner policy set. The transfer is atomic.
A suspended tenant denies all tenant app access and keeps membership records and role assignments.

## Example

The Acme TenantOwner can invite a Member or an Admin to Acme and view linked sign-in methods for an Acme member.
An Acme Admin can invite a Member and view linked sign-in methods for an Acme member. The Admin cannot invite an Admin.
Neither account can use the Acme session to perform either operation in Beta.
When the SuperAdmin transfers Acme ownership from the TenantOwner to another Acme member, the former owner becomes a Member. The former owner keeps only the Acme membership policy. The new owner receives every Acme owner policy.

## Check

Verify that the TenantOwner can invite a Member and an Admin in their own tenant. Verify that the Admin can invite a Member and cannot invite an Admin. Deny both operations for a Member and for an administrator from another tenant. Verify that only the SuperAdmin appoints or transfers the TenantOwner, and that a transfer removes every policy from the former owner. Verify that a suspended tenant denies app access and keeps membership. [Ownership and tenancy](02-ownership-and-tenancy.md) · [Sign-in and membership](03-login-and-membership.md)
