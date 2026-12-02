# Public interface support

Ewe supports web operations described by OpenAPI and remote procedure calls through ConnectRPC using Protocol Buffers.
Both interfaces use the same account, membership, and authorization rules.

For example, consider a company directory request. Each interface that offers this operation must check the caller’s company session and Cedar permissions.
Standard OpenID Connect operations keep their defined web behavior.

The owner has confirmed both public interfaces. The source format for generation remains open.
The [contract research](06-interface-contracts.md) describes the available generators and the scope of each interface.
