# Organizations Domain Ownership

**Document ID:** DOM-ORG-001  
**Domain:** Organizations  
**Status:** Draft — Pending Architecture Review  
**Version:** 1.0.0  
**Date:** 2026-12-31  
**Owner:** CoreSite Architecture  
**Related ADRs:** ADR-0001, ADR-0004, ADR-0006, ADR-0007, ADR-0008  
**Related Documents:** Domain Responsibility Matrix, organization-hierarchy.md, authorization-rules.md, resource-scopes.md

---

## 1. Purpose

The Organizations domain owns the identity, classification, lifecycle, and organizational-level configuration of organizations registered within the CoreSite platform.

It provides the authoritative organizational context required by other CoreSite domains to determine:

- Which organization exists.
- What type of organization it represents.
- Whether the organization is active and operational.
- Which organizational relationships are formally established.
- Which organizational context is relevant to a business operation.

The Organizations domain is responsible for organizational records and their lifecycle. It does not own user authentication, credentials, authorization policies, Mall operational records, Tenant operational records, or commercial agreements.

## 2. Architectural Position

Organizations is a business domain within the CoreSite Domain-Oriented Modular Monolith.

It follows the canonical Clean Architecture layers:

1. Domain
2. Application
3. Infrastructure
4. Presentation

The domain must maintain logical ownership of its business rules, application capabilities, and authoritative persistence.

Other domains must not directly access Organizations private repositories, ORM models, or database tables.

Cross-domain interaction must use explicitly defined application capabilities, queries, or versioned integration contracts where appropriate.

## 3. Core Responsibilities

The Organizations domain owns:

1. Organization identity and unique organizational identifiers.
2. Organization classification and organization type.
3. Organization lifecycle and operational status.
4. Organization-level profile and configuration.
5. Organization registration and onboarding state, where applicable.
6. Organization-level suspension and reactivation workflow.
7. Organization-level metadata required by CoreSite business operations.
8. Organization-level relationship references where the relationship is explicitly owned by this domain.
9. Organizational status transition history.
10. Organizational context queries exposed to authorized domains.

The domain must preserve the distinction between organizational identity and the identity of people or service principals interacting with the organization.

## 4. Explicitly Excluded Responsibilities

The Organizations domain does not own:

| Responsibility | Owning domain or capability |
|---|---|
| Human user identity and credentials | Identity — ownership pending decision |
| Authentication and token issuance | Authentication — ownership pending decision |
| Membership lifecycle and membership records | Identity/Membership — ownership pending decision |
| Role and permission definitions | Authorization |
| Role assignment and permission evaluation | Authorization |
| Mall-specific operational records | Malls |
| Tenant-specific operational records | Tenants |
| Leasing agreements and occupancy | Leasing |
| Store records and operations | Stores |
| Subscription lifecycle and billing entitlement | Subscriptions |
| Payment execution and payment ledger | SeyPay |
| Customer profile and classification | Customers |

The exact persistence and deployment boundaries of Identity, Authentication, Membership, and Authorization remain subject to architecture decisions.

## 5. Organization Classification

The domain must support organization classification without treating organization type as an authorization role.

Initial organization categories include:

### 5.1 Mall Organization

Represents an organization responsible for owning or operating a shopping mall or retail center.

The Mall Organization may interact with:

- Malls
- Leasing
- Stores
- Tenants
- Reporting
- Subscriptions

A Mall Organization does not automatically own Tenant Organizations.

### 5.2 Tenant Organization

Represents an independent business organization operating within a mall or retail environment.

The Tenant Organization may interact with:

- Leasing
- Stores
- Catalog
- Inventory
- Pricing
- POS
- Sales
- Refunds
- Settlements
- Reporting
- Subscriptions

A Tenant Organization remains organizationally independent from the Mall Organization with which it has a leasing or occupancy relationship.

### 5.3 Other Organization Types

Additional organization types must not be introduced without a documented business requirement and an architecture review.

Whether CoreSite platform operations should be represented as an Organization type or as a separate platform principal is **TBD — Pending Decision**.

## 6. Organizational Identity and Ownership

Each organization must have a stable, unique identifier.

The organization identifier must remain stable throughout the organization's lifecycle and must not be reused for another organization.

The domain owns:

- Organization ID.
- Organization type.
- Organization status.
- Organization profile.
- Organizational metadata.
- Organization lifecycle timestamps.
- Organizational version or concurrency metadata, if required.

The following concepts must remain separate:

- Organization: a business entity registered in CoreSite.
- Identity: a human or service principal.
- Membership: a relationship between an identity and an organization.
- Role: an authorization classification granted within an allowed scope.
- Permission: an individual capability that can be evaluated by the Authorization system.

An organization must not be treated as an authenticated user.

## 7. Organization Lifecycle

The organization lifecycle must be explicitly controlled by the Organizations domain.

Proposed lifecycle states:

| State | Meaning |
|---|---|
| Pending | Organization registration has started but is not approved or activated. |
| Active | Organization is approved and operational. |
| Suspended | Organization operations are restricted by an authorized decision. |
| Deactivated | Organization is no longer operational. |
| Rejected | Organization registration was rejected. |

These states are proposed and require business approval before implementation.

### 7.1 State Transition Rules

The following transitions are proposed:

- Pending → Active
- Pending → Rejected
- Active → Suspended
- Suspended → Active
- Active → Deactivated
- Suspended → Deactivated

Additional transitions require an explicit business justification.

A lifecycle transition must:

1. Be initiated through an authorized application capability.
2. Validate the current organization state.
3. Validate the requested transition.
4. Record the reason and relevant actor context.
5. Persist the new state atomically with its domain history.
6. Produce a domain event after successful commit.

### 7.2 Suspension and Deactivation

Suspension and deactivation must not automatically delete organizational records.

The effects on active memberships, sessions, subscriptions, leases, stores, financial records, and pending transactions must be defined by their respective owning domains.

The Organizations domain publishes the organizational state change. Each consuming domain determines and enforces its own business consequences.

## 8. Mall and Tenant Organizational Independence

Mall Organizations and Tenant Organizations are independent organizational entities.

A Mall Organization must not be modeled as the parent organization of a Tenant Organization merely because the tenant operates within its mall.

The relationship between Mall and Tenant is established through the Leasing domain.

Conceptual relationship:

```text
Mall Organization
       |
       | organizational context
       v
     Mall
       |
       | leasing / occupancy agreement
       v
     Store
       |
       | operated by
       v
Tenant Organization
```

This diagram is conceptual. The authoritative ownership of Mall, Store, and Leasing records belongs to their respective domains.

The Organizations domain must not:

- Create implicit parent-child ownership between Mall and Tenant Organizations.
- Treat a leasing agreement as organizational membership.
- Automatically grant Mall Organization administrators access to Tenant Organization resources.
- Automatically grant Tenant Organization administrators access to Mall Organization resources.
- Infer authorization from physical or commercial relationships alone.

The Leasing domain owns the commercial relationship and agreement lifecycle.

## 9. Membership Integration

Membership is distinct from organization identity.

The Organizations domain exposes organization context capabilities that a Membership capability can consume.

The exact owner of membership persistence is **TBD — Pending Decision**.

The eventual membership model must support:

- Identity reference.
- Organization reference.
- Membership status.
- Membership lifecycle timestamps.
- Membership scope.
- Suspension or revocation.
- Auditability.

An identity may have memberships in multiple independent organizations, subject to platform policy.

Membership in an organization must not automatically grant a role or permission.

Organization status and membership status must both be considered by the Authorization system.

## 10. Authorization Integration

Organizations provides trusted organization context to Authorization.

Authorization remains responsible for:

- Canonical role catalog.
- Canonical permission registry.
- Role-permission mapping.
- Organization-specific role eligibility.
- Role grant and revocation.
- Resource scope evaluation.
- RBAC and ABAC evaluation.
- Separation of Duties.
- Deny-by-default enforcement.

The Organizations domain must not implement a second authorization engine.

The Authorization system must validate:

1. Organization existence.
2. Organization type.
3. Organization operational status.
4. Membership validity through the designated membership capability.
5. Role eligibility for the organization type.
6. Resource scope and requested permission.

The organization type must not be accepted as sufficient evidence of authorization.

Subscription entitlement is evaluated separately from authorization.

## 11. Data Ownership

Organizations is the authoritative owner of organizational records.

Proposed logical entities:

| Entity | Ownership | Status |
|---|---|---|
| Organization | Organizations | Proposed |
| OrganizationProfile | Organizations | Proposed |
| OrganizationMetadata | Organizations | Proposed |
| OrganizationStatusHistory | Organizations | Proposed |
| OrganizationRegistration | Organizations | Proposed |
| OrganizationRelationshipReference | Organizations | Proposed; exact semantics TBD |

Entity names are conceptual and do not establish final table names or physical schema.

The domain must not own:

- Membership records until ownership is explicitly approved.
- Role assignments.
- Permission records.
- Mall records.
- Tenant operational records.
- Leasing agreements.
- Store records.
- Subscription records.

Each operational record must have one authoritative owning domain.

## 12. Application Capabilities

The following capabilities are proposed:

### Commands

- RegisterOrganization
- ApproveOrganization
- RejectOrganization
- ActivateOrganization
- SuspendOrganization
- ReactivateOrganization
- DeactivateOrganization
- UpdateOrganizationProfile
- UpdateOrganizationMetadata

Command names are proposed and must be reconciled with the central command catalog.

### Queries

- GetOrganizationById
- GetOrganizationByIdentifier
- GetOrganizationType
- GetOrganizationStatus
- GetOrganizationProfile
- ValidateOrganizationContext

Query authorization and data disclosure rules must be specified before implementation.

## 13. Domain Events

Proposed domain events:

- OrganizationRegistered
- OrganizationApproved
- OrganizationRejected
- OrganizationActivated
- OrganizationSuspended
- OrganizationReactivated
- OrganizationDeactivated
- OrganizationProfileUpdated

Events represent committed business facts.

Every event must include the necessary event identity, organization reference, schema version, timestamp, and correlation context according to the approved event envelope.

Domain events must not automatically become externally published integration events.

The final event definitions belong in `contracts/domain-event-catalog.md`.

## 14. Cross-Domain Interaction

| Consumer | Required capability | Purpose |
|---|---|---|
| Malls | Organization context query | Validate Mall Organization reference |
| Tenants | Organization context query | Validate Tenant Organization reference |
| Leasing | Organization context query | Validate participating organizations |
| Stores | Organization context query | Validate tenant and mall context |
| Authorization | Organization context query | Evaluate organization type and status |
| Subscriptions | Organization context query | Associate subscription with organization |
| Reporting | Approved read contract or event | Build organizational projections |

Cross-domain consumers must not read Organizations private database tables.

## 15. Transaction and Consistency Rules

Organization lifecycle changes must be committed within the Organizations domain transaction boundary.

Cross-domain side effects must not be assumed to occur atomically with an organization state change.

Where reliable propagation is required:

- Use an approved event publication mechanism.
- Make consumers idempotent.
- Define retry and failure handling.
- Define reconciliation for missing or delayed updates.
- Do not assume exactly-once delivery.

Whether Outbox is mandatory for each organizational lifecycle event is **TBD — Pending Decision**, subject to ADR-0005 and ARC-008.

## 16. Security and Audit Requirements

The Organizations domain must enforce:

- Authenticated principal requirements.
- Application-level authorization.
- Organization scope validation.
- Deny-by-default behavior.
- Audit logging for sensitive lifecycle changes.
- Actor and correlation context.
- Input validation.
- Concurrency protection for lifecycle transitions.

No global administrator or developer bypass may be introduced.

Privileged organization operations must follow the approved privileged access and Separation of Duties policies.

## 17. Open Architecture Decisions

| ID | Decision | Status |
|---|---|---|
| ORG-DEC-001 | Final organization type catalog | Pending Decision |
| ORG-DEC-002 | Platform principal versus platform organization model | Pending Decision |
| ORG-DEC-003 | Membership persistence ownership | Pending Decision |
| ORG-DEC-004 | Organization registration approval policy | Pending Decision |
| ORG-DEC-005 | Organization identifier format | Pending Decision |
| ORG-DEC-006 | Organization suspension effects across domains | Pending Decision |
| ORG-DEC-007 | Organization deactivation and retention policy | Pending Decision |
| ORG-DEC-008 | Organization profile and metadata extensibility | Pending Decision |
| ORG-DEC-009 | Organization relationship ownership | Pending Decision |
| ORG-DEC-010 | Organization lifecycle event delivery guarantees | Pending Decision |

These decisions must be resolved through the appropriate ADR or formally approved domain decision record.

## 18. Acceptance Criteria

This document may be considered architecture-approved only when:

- [ ] Organization purpose and boundaries are approved.
- [ ] Organization types are explicitly defined.
- [ ] Mall and Tenant organizational independence is preserved.
- [ ] Organization lifecycle and transition rules are approved.
- [ ] Identity and Membership boundaries are documented.
- [ ] Authorization integration is consistent with ADR-0006.
- [ ] Organization data ownership is explicit.
- [ ] Cross-domain application capabilities are defined.
- [ ] Domain events are classified correctly.
- [ ] Transaction and propagation rules are approved.
- [ ] Security and audit requirements are approved.
- [ ] All open decisions have accountable decision owners.
- [ ] No contradiction exists with ADR-0001 through ADR-0008.
- [ ] Domain Responsibility Matrix is updated consistently.

Implementation verification requires additional evidence, including tests, architecture checks, and persistence validation.

## 19. Related Architecture Findings

| Finding | Relationship |
|---|---|
| ARC-001 | ADR and domain documentation consistency |
| ARC-002 | Domain ownership and boundaries |
| ARC-005 | Identity and Authentication ownership |
| ARC-006 | Authorization and resource scope |
| ARC-013 | Physical schema ownership |
| ARC-016 | Dependency rules and architecture guards |

This document contributes evidence toward these findings but does not independently close any of them.

## 20. Change History

| Version | Date | Description |
|---|---|---|
| 1.0.0 | 2026-12-31 | Initial proposed Organizations domain ownership specification. |

**Final Status:** Draft — Pending Architecture Review

**Approval:** Not yet granted.