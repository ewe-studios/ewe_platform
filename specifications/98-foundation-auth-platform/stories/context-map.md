# How the stories fit together

A request describes what someone wants. An event records what actually happens.
An invitation can reach its recipient before that person becomes a member. Each fact has a different meaning.

| Area | Words with a specific meaning here | Outcome the next story can use |
| --- | --- | --- |
| [Platform ownership](00-platform-ownership/STORY.md) | The provider sets up a login service instance and becomes its sole SuperAdmin. | Ownership begins and first-time setup closes together. The owner can now create a tenant. |
| [Company membership](02-company-access/STORY.md) | An invitation offers membership. A member belongs to one company. A role specifies what that member may do. | Acceptance establishes ordinary membership with a linked sign-in method. Only the platform owner can grant a further role. |
| [Application access](03-company-application-sign-in/STORY.md) | Sign-in identifies the member's company account. Permission answers whether that account may perform a specific action. | The application can recognise the member. The member receives a requested report only when company rules permit it. |

The same person can act in more than one area. In this example, Acme is a company tenant. The instance owner creates Acme through the instance administration app.
Inside Acme, the owner acts through an Acme account. Sam can manage Acme members without gaining authority over the platform.
