# Give each product a shared sign-in service

## North star

I want to give each new product a way to manage sign-in and access without building that service again.
One service should support all the organisations that use a product.
Each organisation should control access to its own people and information.

For example, a marketplace can serve many shops. Each shop is a tenant.
A tenant is an organisation with its own members and access rules.

## What we want

- **As a product owner,** I want one sign-in app for users and a separate administration app for people who manage access.
- **As the person who sets up the service,** I want to prove that I hold the setup secret and control the owner’s email address. Once I become the only SuperAdmin, first-time setup closes. The SuperAdmin is the person with authority over the whole service.
- **As the SuperAdmin,** I want to create tenants, invite people, and grant or remove roles. A role defines what a person can do. I can give an administrator access to one tenant, several tenants, or all tenants.
- **As an administrator,** I want to invite members and see who belongs to each tenant I manage. Each invited person proves they control the invited email address. They join as an ordinary member. Only the SuperAdmin can give them another role.
- **As a member,** I want to sign in to my tenant and use the applications it permits. My membership gives me no access to another tenant or to the central administration app.
- **As a SuperAdmin or an administrator with permission to help a tenant,** I want to act through my account in that tenant. Its access rules apply to what I can do there.
- **As a user,** I want a choice of sign-in methods. I can use a username and password, Google, Facebook, X, or a link or code sent to my email address.
- **As an application owner,** I want my application to recognise the person who signs in and the tenant account they use.

## Longer-term wants

I also want people to sign in with a phone number. This option depends on whether we can deliver verification messages at no cost.

**Enterprise requirements.** I want the service to meet the security and compliance requirements of the enterprises we serve.
I want those customers to have evidence that the service meets their requirements.

Which standards and evidence do our intended enterprise customers require?
