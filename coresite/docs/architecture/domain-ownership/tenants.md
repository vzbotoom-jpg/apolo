# Tenants Domain Ownership

**Document ID:** DOM-TENANT-001  
**Domain:** Tenants  
**Status:** Draft — Pending Architecture Review  
**Version:** 1.0.0  
**Date:** 2026-12-31  
**Owner:** CoreSite Architecture  
**Related ADRs:** ADR-0001, ADR-0004, ADR-0006, ADR-0007, ADR-0008  
**Related Documents:** Domain Responsibility Matrix, organizations.md, malls.md, leasing.md, stores.md, authorization-rules.md, resource-scopes.md

---

## 1. Purpose

The Tenants domain owns the identity, classification, profile, and organizational lifecycle of tenant businesses registered within CoreSite.

A Tenant represents an independent business organization that operates retail activities within one or more shopping malls or retail environments.

The domain provides authoritative tenant organizational context to other domains that require tenant references.

The Tenants domain does not own:

- CoreSite Organization identity records.
- Human user identities and credentials.
- Membership persistence until explicitly assigned.
- Role and permission definitions.
- Leasing agreements.
- Mall operational records.
- Store operational records.
- Product catalogs.
- Inventory.
- Pricing.
- POS checkout.
- Sales.
- Refunds.
- Settlements.
- Payment execution.

## 2. Architectural Position

Tenants is a business domain within the CoreSite Domain-Oriented Modular Monolith.

It follows the canonical Clean Architecture layers:

1. Domain
2. Application
3. Infrastructure
4. Presentation

The Tenants domain owns its business rules, application capabilities, and authoritative persistence.

Other domains must not directly access Tenants private repositories, ORM models, or database tables.

Cross-domain interactions must use explicit application capabilities, queries, or approved versioned integration contracts.

## 3. Core Responsibilities

The Tenants domain owns:

1. Tenant identity within the CoreSite business domain.
2. Tenant profile and business information.
3. Tenant classification relevant to tenant operations.
4. Tenant operational lifecycle.
5. Tenant registration and onboarding state, where applicable.
6. Tenant-specific business configuration.
7. Tenant-level operational status.
8. Tenant metadata required by CoreSite business operations.
9. Tenant-level lifecycle history.
10. Tenant context queries exposed to authorized domains.

Tenant identity must remain separate from Organization identity and human Identity.

The relationship between a Tenant and its corresponding Tenant Organization must have one authoritative representation.

## 4. Explicitly Excluded Responsibilities

| Responsibility | Owning domain or capability |
|---|---|
| Organization identity and type | Organizations |
| Authentication and credentials | Identity/Authentication — ownership pending decision |
| Membership lifecycle | Identity/Membership — ownership pending decision |
| Role catalog and role grants | Authorization |
| Permission registry and evaluation | Authorization |
| Mall identity and lifecycle | Malls |
| Leasing agreements and occupancy | Leasing |
| Store identity and lifecycle | Stores |
| Product and service identity | Catalog |
| Pricing calculation | Pricing |
| Stock and inventory movements | Inventory |
| Checkout and payment coordination | POS |
| Authoritative sale records | Sales |
| Refund workflow | Refunds |
| CoreSite settlement records | Settlements |
| Payment execution and payment ledger | SeyPay |
| Subscription and entitlement lifecycle | Subscriptions |
| Derived reporting projections | Reporting |

The Tenants domain must not duplicate the authoritative records owned by these domains.

## 5. Tenant Identity

Each tenant must have a stable and unique identifier within the CoreSite tenant domain.

The tenant identifier must remain stable throughout the tenant lifecycle and must not be reused for another tenant.

The Tenants domain owns:

- Tenant ID.
- Tenant profile.
- Tenant classification.
- Tenant business metadata.
- Tenant operational status.
- Tenant lifecycle timestamps.
- Version or concurrency metadata, if required.

A Tenant ID is not:

- Organization ID.
- User ID.
- Membership ID.
- Mall ID.
- Store ID.

The relationship between Tenant ID and Organization ID must be explicitly defined.

## 6. Relationship with Organizations

A Tenant Organization is an independent organization registered within CoreSite.

Organizations owns the authoritative Organization record and organization classification.

Tenants owns the tenant business profile and tenant operational lifecycle.

Proposed conceptual relationship:

```text
Organizations Domain
       |
       | Organization ID reference
       v
Tenants Domain
       |
       | Tenant ID
       v
Tenant business context
```

A Tenant record must reference the corresponding Organization record through an approved application capability.

The Tenants domain must not:

- Create another Organization record.
- Change Organization type independently.
- Change Organization status independently.
- Treat a Mall Organization as its parent.
- Infer organizational ownership from leasing agreements.
- Duplicate Organization lifecycle history.

Whether every Tenant Organization must have exactly one Tenant domain profile, and whether a Tenant profile can be provisioned automatically during organization onboarding, is TBD — Pending Decision.

## 7. Tenant Classification

The Tenants domain may maintain business classifications required for tenant operations.

Possible classification dimensions include:

- Retail business category.
- Industry classification.
- Brand operating model.
- Tenant business segment.
- Operational characteristics.

These are business classifications and must not be confused with Authorization roles.

Tenant classification must not independently grant permissions.

The final classification taxonomy is TBD — Pending Decision.

## 8. Tenant Lifecycle

The Tenants domain owns tenant business lifecycle.

Proposed lifecycle states:

| State | Meaning |
|---|---|
| Draft | Tenant business profile is being prepared. |
| PendingApproval | Tenant is awaiting required approval. |
| Active | Tenant is operational within CoreSite. |
| Suspended | Tenant operations are restricted. |
| Inactive | Tenant is no longer operational. |
| Deactivated | Tenant profile has been formally deactivated. |

These states are proposed and require business approval.

### 8.1 Proposed State Transitions

- Draft → PendingApproval
- PendingApproval → Active
- PendingApproval → Inactive
- Active → Suspended
- Suspended → Active
- Active → Inactive
- Inactive → Active, if reactivation is permitted
- Inactive → Deactivated

Additional transitions require documented business justification.

### 8.2 Lifecycle Invariants

A lifecycle transition must:

1. Be requested through an authorized application capability.
2. Validate the current tenant state.
3. Validate the requested transition.
4. Record the reason and actor context.
5. Persist the new state atomically with its domain history.
6. Produce a domain event after successful commit.

Tenant suspension must not automatically terminate leasing agreements, delete stores, remove sales history, or erase financial records.

Each affected domain remains responsible for its own business consequences.

## 9. Relationship with Malls and Leasing

Tenant Organizations and Mall Organizations are independent organizations.

A tenant may establish commercial relationships with one or more malls through the Leasing domain, subject to approved business rules.

The Tenants domain does not own the commercial relationship.

Proposed relationship:

```text
Tenant Organization
       |
       | Organization reference
       v
Tenants Domain
       |
       | Tenant reference
       v
Leasing Domain
       |
       | Lease / occupancy agreement
       v
Mall reference
       |
       v
Malls Domain
```

Leasing owns:

- Agreement identity.
- Agreement terms.
- Agreement lifecycle.
- Occupancy relationship.
- Contractual obligations.
- Lease termination and renewal.

The Tenants domain may expose tenant context for Leasing but must not determine contractual occupancy status independently.

## 10. Relationship with Stores

Tenants and Stores are separate domains.

Tenants owns tenant business identity and lifecycle.

Stores owns physical and operational store identity and lifecycle.

A Tenant may operate one or more Stores if the approved business model permits it.

A Store must reference its tenant through an explicit tenant reference.

The exact tenant-to-store cardinality and rules for shared, co-branded, franchised, or jointly operated stores are TBD — Pending Decision.

The Tenants domain must not own:

- Store location.
- Store operating hours.
- Store POS configuration.
- Store inventory.
- Store-level staff schedules.
- Store checkout sessions.

## 11. Application Capabilities

The following commands are proposed.

### 11.1 Commands

- RegisterTenant
- SubmitTenantForApproval
- ApproveTenant
- ActivateTenant
- SuspendTenant
- ReactivateTenant
- DeactivateTenant
- UpdateTenantProfile
- UpdateTenantClassification
- UpdateTenantMetadata

Command names are proposed and must be reconciled with the central command catalog.

### 11.2 Queries

- GetTenantById
- GetTenantByOrganizationId
- GetTenantProfile
- GetTenantStatus
- GetTenantClassification
- ValidateTenantContext
- ListTenantsForOrganization

All queries must enforce appropriate authorization and resource scope.

ListTenantsForOrganization must not expose tenant records outside the caller's authorized scope.

## 12. Domain Events

Proposed domain events:

- TenantRegistered
- TenantSubmittedForApproval
- TenantApproved
- TenantActivated
- TenantSuspended
- TenantReactivated
- TenantDeactivated
- TenantProfileUpdated
- TenantClassificationUpdated

Events represent committed business facts within the Tenants domain.

Each event must follow the approved event envelope and include the required event identity, tenant reference, schema version, timestamp, and correlation context.

Not every domain event must become an integration event.

The final event definitions belong in `contracts/domain-event-catalog.md`.

## 13. Cross-Domain Interaction

| Consumer | Required capability | Purpose |
|---|---|---|
| Organizations | Organization context query | Validate organization reference |
| Leasing | Tenant context query | Validate tenant context for agreements |
| Stores | Tenant context query | Validate store association |
| Catalog | Approved tenant context contract | Support tenant-scoped catalog policy if approved |
| Inventory | Approved tenant/store context | Support tenant inventory context |
| Pricing | Approved tenant context contract | Support tenant-specific pricing context |
| POS | Approved tenant/store context | Validate checkout context |
| Sales | Approved tenant context | Associate sale records with tenant context |
| Refunds | Approved tenant/sale context | Support refund workflow context |
| Settlements | Approved tenant context | Support settlement allocation and reporting |
| Subscriptions | Tenant organization reference | Associate applicable subscription context |
| Reporting | Approved read contract or event | Build tenant projections |
| Authorization | Tenant resource context | Evaluate tenant-level resource scope |

Consumers must not directly access Tenants private persistence.

## 14. Transaction and Consistency Rules

Tenant lifecycle and profile changes must be committed within the Tenants domain transaction boundary.

The Tenants domain must not write directly to Organizations, Leasing, Stores, or other domain persistence.

Cross-domain workflows must use explicit application contracts or approved events.

Where reliable event propagation is required:

- Follow ADR-0005.
- Use idempotent consumers.
- Define bounded retry behavior.
- Define failure and recovery handling.
- Do not assume exactly-once delivery.

Outbox requirements for individual tenant lifecycle workflows are TBD — Pending Decision.

## 15. Authorization Requirements

All tenant management capabilities require application-level authorization.

Authorization must evaluate:

- Authenticated principal.
- Membership validity.
- Active organization context.
- Organization type.
- Role eligibility.
- Permission.
- Tenant resource scope.
- Applicable ABAC attributes.
- Separation of Duties requirements.

Tenant Organizations may assign only the approved Tenant and Store Operations roles according to ADR-0006 and the approved role grant policy.

The seven Tenant roles are:

1. Tenant Owner.
2. Tenant Administrator.
3. Tenant Manager.
4. Tenant Finance Manager.
5. Tenant Accountant.
6. Tenant Auditor.
7. Brand Manager.

The ten Store Operations roles remain governed by the global role catalog and must only be granted within the permitted Tenant Organization scope.

A Tenant Owner role is not the same as a Tenant Organization.

Membership or leasing relationships must not automatically grant permissions.

Subscription entitlement is evaluated independently from authorization.

## 16. Security and Audit Requirements

The Tenants domain must enforce:

- Authenticated principal requirements.
- Application-level authorization.
- Tenant resource scope validation.
- Organization reference validation.
- Deny-by-default behavior.
- Audit logging for sensitive lifecycle changes.
- Actor and correlation context.
- Input validation.
- Concurrency protection for lifecycle transitions.

Sensitive changes include:

- Tenant organization association.
- Tenant operational status.
- Tenant profile and classification.
- Tenant lifecycle transitions.

Audit event storage ownership remains subject to ARC-012.

## 17. Open Architecture Decisions

| ID | Decision | Status |
|---|---|---|
| TENANT-DEC-001 | Tenant-to-Organization cardinality | Pending Decision |
| TENANT-DEC-002 | Automatic tenant profile provisioning | Pending Decision |
| TENANT-DEC-003 | Tenant identifier format | Pending Decision |
| TENANT-DEC-004 | Tenant business classification taxonomy | Pending Decision |
| TENANT-DEC-005 | Tenant lifecycle and approval policy | Pending Decision |
| TENANT-DEC-006 | Tenant suspension effects across domains | Pending Decision |
| TENANT-DEC-007 | Tenant-to-store cardinality | Pending Decision |
| TENANT-DEC-008 | Franchise, co-brand, and joint-operation support | Pending Decision |
| TENANT-DEC-009 | Tenant access to multiple malls | Pending Decision |
| TENANT-DEC-010 | Tenant deactivation and data retention | Pending Decision |
| TENANT-DEC-011 | Tenant subscription association | Pending Decision |
| TENANT-DEC-012 | Tenant lifecycle event delivery guarantees | Pending Decision |

All decisions must be resolved through the appropriate ADR or formally approved domain decision record.

## 18. Acceptance Criteria

This document may be considered architecture-approved only when:

- [ ] Tenant purpose and boundaries are approved.
- [ ] Tenant identity is separate from Organization identity.
- [ ] Tenant-to-Organization cardinality is approved.
- [ ] Tenant lifecycle and state transitions are approved.
- [ ] Tenant classification rules are approved.
- [ ] Mall and Tenant organizational independence is preserved.
- [ ] Leasing owns commercial occupancy relationships.
- [ ] Stores owns store identity and lifecycle.
- [ ] Tenant-to-store cardinality is approved.
- [ ] Authorization integration follows ADR-0006.
- [ ] Tenant role eligibility is explicit.
- [ ] Application capabilities are reviewed.
- [ ] Domain events are classified correctly.
- [ ] Transaction and consistency rules are approved.
- [ ] All open decisions have accountable decision owners.
- [ ] No contradiction exists with ADR-0001 through ADR-0008.
- [ ] Domain Responsibility Matrix is updated consistently.

Implementation verification requires tests, architecture checks, and persistence validation.

## 19. Related Architecture Findings

| Finding | Relationship |
|---|---|
| ARC-001 | ADR and domain documentation consistency |
| ARC-002 | Domain ownership and boundaries |
| ARC-005 | Identity and Membership ownership |
| ARC-006 | Authorization and resource scope |
| ARC-010 | Store, Leasing, and Inventory boundaries |
| ARC-011 | Subscription entitlement |
| ARC-012 | Audit and security event ownership |
| ARC-013 | Physical schema ownership |
| ARC-016 | Dependency rules and architecture guards |

This document contributes evidence toward these findings but does not independently close any of them.

## 20. Change History

| Version | Date | Description |
|---|---|---|
| 1.0.0 | 2026-12-31 | Initial proposed Tenants domain ownership specification. |

**Final Status:** Draft — Pending Architecture Review

**Approval:** Not yet granted.