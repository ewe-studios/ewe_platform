# Research status

The [discovery index](discovery/index.md) tracks the current research.
The owner defines a launch with one authentication backend, a web login app, and a web administration app.

- The main application manages companies. Each company owns its users, roles, and sessions in a separate boundary.
- The owner selects a one-time setup flow and one service owner. Each company also has a linked local account for that owner.
- The Cloudflare design uses D1 for account records and Durable Object SQLite for session state.
- The owner requires D1 bookmarks across related reads and writes. The storage design also supports reads that need current permissions.
- The owner requires a passing authentication flow in the Cloudflare Workers runtime. This research records no passing combined run.

Discovery remains in progress. The pending sign-in store and the D1 session interface need design review.

The owner confirms async-first trait design. The release checks cover controlled provider tests and live sign-in through each launch method.

Discovery assigns provider operations to `foundation_db` and the generic authentication trait implementation to `foundation_auth`.

The owner confirms constructor injection for the pending sign-in store. Its three asynchronous operations use the stored context.

A Company Admin can invite ordinary members and view linked sign-in methods within their company. Only the SuperAdmin grants or revokes roles.

The owner confirms support for both OpenAPI and Protocol Buffers through ConnectRPC. One shared message definition supports both encodings through Buffa and Serde.

The discovery index links the decisions on pending sign-in expiry, company administration, and public interface support.

The owner confirms that the web and ConnectRPC adapters call the same typed authentication core.

The [OpenID Connect baseline](stories/03-company-application-sign-in/research/00-openid-login-system.md) and its user stories await owner review.

The [company access story](stories/02-company-access/STORY.md) and [application sign-in story](stories/03-company-application-sign-in/STORY.md) link product wants to scenarios and research.

The [platform goal](GOAL.md) awaits owner review before the next story discussion.

The longer-term goals now include enterprise security and compliance.

The company access research now explains OpenID Connect, delegated access, and company permission decisions.

The company access note now starts with the decision about shared sign-in and company control of reports.

The story sequence starts with [platform ownership](stories/00-platform-ownership/STORY.md). Company creation remains a product want until its own discussion begins.

Each story now names the actor, the request, its conditions, and its result. The [story map](stories/context-map.md) connects the discussed outcomes.

The ownership discussion is open. The owner defines the marketplace as the platform in this example. Later story drafts do not establish shared decisions.

The ownership story remains open while we clarify how the owner uses “market” and “shop.”
