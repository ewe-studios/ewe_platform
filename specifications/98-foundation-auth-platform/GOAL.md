# Give each product a shared sign-in service

## North star

I want to give each new product a way to manage sign-in and access without building that service again.
One service should support all the organisations that use a product.
Each organisation should control access to its own people and information.

For example, a marketplace can serve many shops. Each shop is a tenant.
A tenant is an organisation with its own members and access rules.

## What we want

- <a id="separate-apps"></a>**As a product owner,** I want one sign-in app for users and a separate administration app for people who manage access.
- <a id="first-time-setup"></a>**As the person who sets up the service,** I want to prove that I hold the setup secret and control the owner’s email address. Once I become the only SuperAdmin, first-time setup closes. The SuperAdmin is the person with authority over the whole service.
- <a id="tenant-and-role-management"></a>**As the SuperAdmin,** I want to create tenants, invite people, and grant or remove roles. A role defines what a person can do. I can give an administrator access to one tenant, several tenants, or all tenants.
- <a id="company-invitations"></a>**As an administrator,** I want to invite members and see who belongs to each tenant I manage. Each invited person proves they control the invited email address. They join as an ordinary member. Only the SuperAdmin can give them another role.
- <a id="tenant-member-access"></a>**As a member,** I want to sign in to my tenant and use the applications it permits. My membership gives me no access to another tenant or to the central administration app.
- <a id="tenant-administrator-access"></a>**As a SuperAdmin or an administrator with permission to help a tenant,** I want to act through my account in that tenant. Its access rules apply to what I can do there.
- <a id="sign-in-methods"></a>**As a user,** I want a choice of sign-in methods. I can use a username and password, Google, Facebook, X, passkeys, or a link or code sent to my email address.
- <a id="application-identity"></a>**As an application owner,** I want my application to recognise the person who signs in and the tenant account they use.

## Stories

1. The person who sets up the platform becomes its sole owner. The owner can manage the platform before any company exists. [Establish platform ownership](stories/00-platform-ownership/STORY.md)
2. The owner creates a company. The owner can enter that company through a company account. [Create a company](stories/01-create-a-company/STORY.md)
3. A company administrator invites a person. The person accepts and becomes a member of that company. [Join a company](stories/02-company-access/STORY.md)
4. The member signs in to a company application. The company decides what the member may do there. [Sign in to a company application](stories/03-company-application-sign-in/STORY.md)

The [story map](stories/context-map.md) shows who may act, what each request needs, and what its outcome means.

## Longer-term wants

I also want people to sign in with a phone number. This option depends on whether we can deliver verification messages at no cost.

**Enterprise requirements.** I want the service to meet the security and compliance requirements of the enterprises we serve.
I want those customers to have evidence that the service meets their requirements.

Which standards and evidence do our intended enterprise customers require?
