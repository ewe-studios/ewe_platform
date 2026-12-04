# Give each product a shared sign-in service

## North star

I want one reusable OpenID Connect login service to manage sign-in and access for my products.
Each product can use the same service without building its own login system.
I can run one instance of the login service for several products or set up separate instances.

## Context

An instance is one deployment of the login service. As its provider, I set it up and become its sole SuperAdmin.
A tenant is a group of users and access rules that I manage separately within an instance.
A tenant can represent a product, a company, or a marketplace.

A tenant app gives people a way to use their accounts within that tenant.
For example, a product's website and mobile app can both recognise the same tenant account.
The instance can also have its own app. Its administration app uses accounts with access to that instance.

## What we want

- <a id="separate-apps"></a>**As a product owner,** I want one sign-in app for users and a separate administration app for people who manage access.
- <a id="first-time-setup"></a>**As the person who sets up the service,** I want to prove that I hold the setup secret and control the owner’s email address. Once I become the only SuperAdmin, first-time setup closes. The SuperAdmin is the person with authority over the whole service. [Establish ownership](stories/00-platform-ownership/STORY.md)
- <a id="tenant-and-role-management"></a>**As the SuperAdmin,** I want to create tenants, appoint or transfer each tenant's sole TenantOwner, and grant or remove roles. A role defines what a person can do. I can give an administrator access to one tenant, several tenants, or all tenants. [Manage tenant membership](stories/02-company-access/STORY.md)
- <a id="company-invitations"></a>**As an administrator,** I want to invite members and see who belongs to each tenant I manage. Email is the default invitation method. An Admin can invite a Member. The TenantOwner can invite a Member or an Admin. The recipient accepts the invitation and completes sign-in to activate an account with the invited role. [Activate a tenant account](stories/02-company-access/STORY.md)
- <a id="tenant-member-access"></a>**As a member,** I want to sign in to my tenant and use the applications it permits. My membership gives me no access to another tenant or to the central administration app. [Use a tenant app](stories/03-company-application-sign-in/STORY.md)
- <a id="tenant-administrator-access"></a>**As a SuperAdmin or an administrator with permission to help a tenant,** I want to act through my account in that tenant. Its access rules apply to what I can do there.
- <a id="sign-in-methods"></a>**As a user,** I want a choice of sign-in methods. I can use a username and password, Google, Facebook, X, passkeys, or a link or code sent to my email address.
- <a id="application-identity"></a>**As an application owner,** I want my application to recognise the person who signs in and the tenant account they use. [Use a tenant app](stories/03-company-application-sign-in/STORY.md)

## Activities across the stories

The provider establishes ownership. A tenant administrator invites a person. The person accepts the invitation and activates their tenant account.
A tenant app can then recognise that account. The tenant's rules govern access to its information.
The [story map](stories/context-map.md) connects these activities. The [first release](RELEASE.md) describes the launch outcome.

## Longer-term wants

I also want people to sign in with a phone number. This option depends on whether we can deliver verification messages at no cost.

**Enterprise requirements.** I want the service to meet the security and compliance requirements of the enterprises we serve.
I want those customers to have evidence that the service meets their requirements.
