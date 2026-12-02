# Give people access to their company

Sam wants Alex to join Acme. Alex wants to accept the invitation and choose how to sign in.

## Before this story

The SuperAdmin has created Acme. The SuperAdmin is the person with authority over the whole service. [Company management goal](../../GOAL.md#tenant-and-role-management)

## What happens

1. The SuperAdmin grants Sam the Acme administrator role. This role lets Sam manage member access within Acme.
2. Sam sends an invitation to Alex’s email address for ordinary membership in Acme.
3. Alex proves control of the invited mailbox.
4. Alex chooses a sign-in method, proves control of that method, and accepts the invitation. Alex can use Google with a different email address.
5. Alex becomes an ordinary Acme member. Acme links the chosen method to Alex’s Acme account.
6. Sam can see Alex and the linked method in Acme’s member list.

## Requests and results

| Actor | Request | What the request needs | Result and meaning |
| --- | --- | --- | --- |
| Platform owner | Grant or remove Sam's Acme administrator role | The owner identifies Sam's company account, Acme, and the role. | Sam gains or loses authority to manage Acme members. Other companies keep their own roles. |
| Acme administrator | Invite Alex | The administrator identifies Acme and Alex's invitation email address. | Alex receives an offer of ordinary Acme membership. Alex still needs to accept it. |
| Invitation recipient | Accept Acme's invitation | Alex proves control of the invited mailbox and the chosen sign-in method. | Alex joins Acme as an ordinary member with that method linked to the Acme account. |
| Acme administrator | View Acme members | The administrator has permission in Acme. | The administrator sees Acme's members and their linked methods. Viewing the list changes no memberships. |

## Where access stops

- Only the SuperAdmin can grant or remove a role. Sam can invite ordinary members and view linked methods within Acme.
- Alex’s membership gives Alex no access to another company or to the central administration app.
- Acme decides what its members can use. Alex can open a report that Acme permits ordinary members to read after signing in. [Sign in to a company application](../03-company-application-sign-in/STORY.md)

## Scenarios and evidence

- [Grant and remove company roles](features/00-company-access.feature)
- [Manage members within one company](features/01-manage-company-members.feature)
- [Accept a company invitation](features/02-accept-a-company-invitation.feature)
- [Company administration decisions](../../discovery/08-company-administration.md)
- [Sign-in and membership decisions](../../discovery/03-login-and-membership.md#sign-in-and-accept-membership)
- [Company access research](research/00-company-access.md)
- [Product goals for inviting members](../../GOAL.md#company-invitations)
