# Authentication platform discovery

This index records the launch decisions for specification 98.
Start with the [platform ownership story](../stories/00-platform-ownership/STORY.md).
The focus pages distinguish owner decisions, current code, proposed changes, and checks that still need to pass.

| Focus | Question |
| --- | --- |
| [00 · OpenID Connect login system](../stories/03-company-application-sign-in/research/00-openid-login-system.md) | How does a company member obtain a verified session in an independent application? |
| [01 · Launch scope](01-launch-scope.md) | What belongs in the backend, login app, and administration app? |
| [02 · Ownership and tenancy](02-ownership-and-tenancy.md) | Who owns the service, and how does the owner enter a company? |
| [03 · Login and membership](03-login-and-membership.md) | How does a person join a company and link a sign-in method? |
| [04 · Runtime and storage](04-runtime-and-storage.md) | Where do accounts and sessions live, and which operations require consistent reads or atomic writes? |
| [05 · Runtime acceptance](05-runtime-acceptance.md) | Which checks must pass before the Cloudflare flow is complete? |
| [06 · Interface contracts](06-interface-contracts.md) | Which public interfaces does the platform support? |
| [07 · Pending sign-in expiry](07-pending-sign-in-expiry.md) | When does a callback expire, even if cleanup has yet to run? |
| [08 · Company administration](08-company-administration.md) | Which actions belong to company administrators and the service owner? |
| [09 · Public interface support](09-public-interface-support.md) | What does support for both interface formats mean for application callers? |

The [earlier research](../research.md) preserves the original code review, provider references, and deployment comparison.
The focus pages record later decisions where the original review lists open questions.
