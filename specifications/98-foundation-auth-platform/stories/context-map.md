# How the stories fit together

A request describes what someone wants. An event records what actually happens.
An invitation offers access. Accepting it and completing sign-in activates the recipient’s tenant account.

| Area | Words with a specific meaning here | Outcome the next story can use |
| --- | --- | --- |
| [Platform ownership](00-platform-ownership/STORY.md) | The provider sets up a login service instance and becomes its sole SuperAdmin. | Ownership begins and first-time setup closes together. The owner can now create a tenant. |
| [Tenant membership](02-company-access/STORY.md) | A tenant administrator sends an invitation, normally by email. A role defines permitted actions within that tenant. | Accepting the invitation and completing the chosen sign-in method activates ordinary membership. Only the platform owner can grant a further role. |
| [Application access](03-company-application-sign-in/STORY.md) | Sign-in identifies the member's tenant account. Permission answers whether that account may perform a specific action. | The application can recognise the member. The member receives a requested report only when tenant rules permit it. |

The same person can act in more than one area. In this example, Acme is a company tenant. The instance owner creates Acme through the instance administration app.
Inside Acme, the owner acts through an Acme account. Sam can manage Acme members without gaining authority over the platform.
