# Company access research

[Acme invites Alex to use its reporting application](../features/00-company-access.feature) depends on three separate decisions.

| Step | Discovery evidence |
| --- | --- |
| Set up the service and create Acme | The deployer proves the setup secret and mailbox access to become the sole SuperAdmin. The SuperAdmin creates Acme and grants Sam the company administrator role. [Ownership and tenancy](../../../discovery/02-ownership-and-tenancy.md) |
| Invite Alex and record membership | Sam can invite Alex as an ordinary member. Alex proves access to the invited mailbox before choosing a sign-in method. The address on the chosen method can differ from the invitation address. [Sign-in and membership](../../../discovery/03-login-and-membership.md) |
| Use the Acme account | Alex signs in as a local Acme user under Acme’s access rules. Sam can see Alex’s linked sign-in methods. Only the SuperAdmin can grant or remove roles. [Company administration](../../../discovery/08-company-administration.md) |

The launch decision calls for separate web apps for sign-in and administration. Existing provider helper tests exercise these functions directly. They give no result for the full company access journey. [Launch scope](../../../discovery/01-launch-scope.md) · [Repository observations](../../../discovery/03-login-and-membership.md#repository-observations)

The full runtime check must show that an ordinary member cannot use company administration and that Acme access cannot grant Beta access. [Runtime acceptance](../../../discovery/05-runtime-acceptance.md)
