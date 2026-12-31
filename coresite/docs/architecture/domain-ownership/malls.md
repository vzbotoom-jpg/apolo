# Malls Domain Ownership

**Document ID:** DOM-MALL-001  
**Domain:** Malls  
**Status:** Draft — Pending Architecture Review  
**Version:** 1.0.0  
**Date:** 2026-12-31  
**Owner:** CoreSite Architecture  
**Related ADRs:** ADR-0001, ADR-0004, ADR-0007, ADR-0008  
**Related Documents:** Domain Responsibility Matrix, organizations.md, tenants.md, leasing.md, stores.md, authorization-rules.md

---

## 1. Purpose

The Malls domain owns the identity, operational lifecycle, configuration, and mall-specific business context of shopping malls and retail centers managed through CoreSite.

It provides authoritative mall information to other domains that need to reference a shopping mall as part of their business operations.

The Malls domain is responsible for mall-level records and rules.

It does not own:

- The organization operating or owning the mall.
- Tenant organizational identity.
- Leasing agreements.
- Store operational identity.
- Inventory.
- Product catalogs.
- Sales transactions.
- Payment execution.
- Authorization policies.

## 2. Architectural Position

Malls is a business domain within the CoreSite Domain-Oriented Modular Monolith.

It follows the canonical Clean Architecture layers:

1. Domain
2. Application
3. Infrastructure
4. Presentation

The Malls domain owns its business rules, application capabilities, and authoritative persistence.

Other domains must not directly access Malls private repositories, ORM models, or database tables.

Cross-domain interaction must use explicit application capabilities, queries, or approved versioned integration contracts.

## 3. Core Responsibilities

The Malls domain owns:

1. Mall identity and unique mall identifiers.
2. Mall profile and descriptive information.
3. Mall operational lifecycle.
4. Mall location and address information.
5. Mall-level operational configuration.
6. Mall facilities and facility metadata, within the agreed domain scope.
7. Mall opening and operating schedule configuration.
8. Mall operational status.
9. Mall-level business rules and invariants.
10. Mall-level configuration changes and history.
11. Mall context queries exposed to authorized domains.

The Malls domain must distinguish mall identity from the identity of the organization that owns or operates the mall.

## 4. Explicitly Excluded Responsibilities

| Responsibility | Owning domain |
|---|---|
| Organization identity and type | Organizations |
| Human identity and credentials | Identity — ownership pending decision |
| Membership lifecycle | Identity/Membership — ownership pending decision |
| Roles and permissions | Authorization |
| Tenant organization identity | Tenants |
| Leasing agreement and occupancy lifecycle | Leasing |
| Store identity and lifecycle | Stores |
| Product and service identity | Catalog |
| Pricing rules and calculation | Pricing |
| Stock and inventory movement | Inventory |
| POS checkout | POS |
| Sale records | Sales |
| Refund workflow | Refunds |
| CoreSite settlement records | Settlements |
| Payment execution and payment ledger | SeyPay |
| Subscription lifecycle | Subscriptions |
| Reporting projections | Reporting |

Malls must not duplicate the authoritative records owned by these domains.

## 5. Mall Identity

Each mall must have a stable and unique identifier.

The identifier must remain stable throughout the mall lifecycle and must not be reused for another mall.

The Malls domain owns:

- Mall ID.
- Mall name.
- Mall code or business identifier, if adopted.
- Mall profile.
- Mall address and location information.
- Mall operational status.
- Mall operational configuration.
- Mall lifecycle timestamps.
- Version or concurrency metadata, if required.

The exact identifier format and uniqueness scope are TBD — Pending Decision.

A mall identifier is not an organization identifier.

## 6. Relationship with Organizations

A mall is a business asset or retail-center entity represented within CoreSite.

An organization is a separate organizational entity.

The Malls domain must reference its responsible Mall Organization through an organization reference, but must not own the organization record.

Proposed relationship:

```text
Organizations Domain
       |
       | Organization ID reference
       v
Malls Domain
       |
       | Mall ID
       v
Mall operational context
```

The exact ownership semantics of mall ownership, management, operation, and delegated administration remain TBD — Pending Decision.

The domain must not assume that:

- Every Mall Organization owns exactly one mall.
- Every mall can have only one organization associated with it.
- Ownership and operational management are always held by the same organization.
- Organization membership automatically grants access to every mall associated with that organization.

These rules require explicit business approval.

### 6.1 Organization Reference Validation

When creating or changing a mall's organization association, the Malls domain must validate the referenced organization through an approved Organizations application capability.

It must not directly query Organizations private tables.

The organization type and status must be validated according to the approved business policy.

Whether a mall can be transferred between organizations, and how that transfer affects leases, stores, subscriptions, and operational records, is TBD — Pending Decision.

## 7. Mall Lifecycle

The Malls domain owns the mall operational lifecycle.

Proposed lifecycle states:

| State | Meaning |
|---|---|
| Draft | Mall record is being prepared. |
| PendingApproval | Mall is awaiting required approval. |
| Active | Mall is approved and operational. |
| Suspended | Mall operations are restricted. |
| Inactive | Mall is no longer operational. |
| Decommissioned | Mall has been formally retired from active operations. |

These states are proposed and require business approval.

### 7.1 Proposed State Transitions

- Draft → PendingApproval
- PendingApproval → Active
- PendingApproval → Inactive
- Active → Suspended
- Suspended → Active
- Active → Inactive
- Inactive → Active, if reactivation is permitted
- Inactive → Decommissioned

Additional transitions require documented business justification.

### 7.2 Lifecycle Invariants

A lifecycle transition must:

1. Be requested through an authorized application capability.
2. Validate the current mall state.
3. Validate the requested transition.
4. Record the reason and actor context.
5. Persist the new state atomically with its domain history.
6. Publish the relevant domain event after successful commit.

A mall must not be physically deleted merely because it becomes inactive or decommissioned.

Retention and deletion policy is TBD — Pending Decision.

## 8. Mall Location and Physical Structure

The Malls domain owns mall-level location and descriptive physical-center information.

Proposed concepts:

- Mall address.
- Geographic location.
- Time zone.
- Mall operating schedule.
- Mall-level facility information.
- Mall-level configuration.

The exact ownership of internal mall structures, such as buildings, floors, wings, zones, and common areas, must be reviewed.

Potential responsibilities must not overlap with Stores or Facility Management.

The following decisions remain open:

- Whether floors and zones are part of Malls.
- Whether units or leasable spaces belong to Malls or Leasing.
- Whether facility assets require a separate domain.
- How mall location changes are versioned and audited.
- How time zones and local operating schedules are represented.

## 9. Relationship with Leasing

Leasing owns commercial agreements and occupancy lifecycle.

Malls may provide mall context to Leasing, but must not own:

- Lease agreement terms.
- Tenant contractual obligations.
- Lease pricing.
- Agreement approval workflow.
- Occupancy lifecycle.
- Lease termination.
- Commercial dispute resolution.

Proposed relationship:

```text
Malls Domain
    |
    | Mall reference
    v
Leasing Domain
    |
    | Agreement and occupancy
    v
Tenant Organization / Store context
```

Leasing is responsible for determining whether a tenant or store has an approved commercial occupancy relationship with a mall.

Malls must not independently infer occupancy from a tenant reference.

## 10. Relationship with Tenants and Stores

The Tenants domain owns Tenant identity and lifecycle.

The Stores domain owns store identity and operational lifecycle.

Malls may expose mall context required by Stores, such as:

- Mall reference.
- Mall operational status.
- Approved physical location context.
- Mall configuration relevant to store operations.

Malls must not own the store record or tenant organization record.

The exact cardinality between Mall, Tenant, and Store is TBD — Pending Decision.

A tenant may have multiple stores only if the approved business rules permit it.

A store's mall association must be validated through the appropriate application contracts.

## 11. Application Capabilities

The following commands are proposed.

### 11.1 Commands

- RegisterMall
- SubmitMallForApproval
- ApproveMall
- ActivateMall
- SuspendMall
- ReactivateMall
- DeactivateMall
- DecommissionMall
- UpdateMallProfile
- UpdateMallLocation
- UpdateMallConfiguration

Command names are proposed and must be reconciled with the central command catalog.

### 11.2 Queries

- GetMallById
- GetMallByIdentifier
- GetMallProfile
- GetMallStatus
- GetMallLocation
- GetMallConfiguration
- ValidateMallContext
- ListMallsForOrganization

Query authorization and disclosure rules must be defined before implementation.

ListMallsForOrganization must not expose malls outside the caller's authorized organization scope.

## 12. Domain Events

Proposed domain events:

- MallRegistered
- MallSubmittedForApproval
- MallApproved
- MallActivated
- MallSuspended
- MallReactivated
- MallDeactivated
- MallDecommissioned
- MallProfileUpdated
- MallLocationUpdated
- MallConfigurationUpdated

These events represent committed facts within the Malls domain.

Every event must use the approved event envelope and contain the required event identity, mall reference, schema version, timestamp, and correlation context.

Not every domain event must be published externally as an integration event.

The final event definitions belong in `contracts/domain-event-catalog.md`.

## 13. Cross-Domain Interaction

| Consumer | Required capability | Purpose |
|---|---|---|
| Organizations | Organization reference validation | Validate responsible organization |
| Leasing | Mall context query | Validate mall context for agreements |
| Stores | Mall context query | Validate store location association |
| Tenants | Approved mall read contract | Obtain mall context when needed |
| Inventory | Approved mall/store context | Support inventory location context |
| POS | Approved mall/store context | Validate operational context |
| Reporting | Approved read contract or event | Build mall reporting projections |
| Authorization | Mall resource context | Evaluate mall-level resource scope |
| Subscriptions | Mall context reference | Associate applicable subscription context |

Consumers must not directly access Malls private persistence.

## 14. Transaction and Consistency Rules

Mall lifecycle and configuration changes must be committed within the Malls domain transaction boundary.

Malls must not perform direct database writes to Leasing, Stores, Tenants, or other domain persistence.

Cross-domain workflows must use application contracts or approved event-driven integration.

Where event delivery is required:

- Event publication must follow ADR-0005.
- Consumers must be idempotent.
- Retry behavior must be bounded.
- Delayed or missing event handling must be documented.
- No exactly-once delivery assumption is permitted without a proven mechanism.

Outbox adoption for each mall lifecycle event is TBD — Pending Decision.

## 15. Authorization Requirements

All mall management capabilities require application-level authorization.

Authorization must evaluate the relevant principal, membership, active organization context, role, permission, resource scope, and business constraints.

Mall roles must follow ADR-0006.

The Mall Organization may assign only the approved Mall Management role catalog, subject to the role grant policy.

Mall ownership or operational association alone must not automatically grant a user permission.

A user must not gain access to another organization's mall resources merely by knowing the mall identifier.

The Malls domain must not implement its own independent role-permission engine.

## 16. Security and Audit Requirements

The Malls domain must enforce:

- Authenticated principal requirements.
- Application-level authorization.
- Mall resource scope validation.
- Organization association validation.
- Deny-by-default behavior.
- Audit logging for sensitive lifecycle changes.
- Actor and correlation context.
- Input validation.
- Concurrency protection for lifecycle transitions.

Sensitive changes include:

- Mall organization association.
- Mall operational status.
- Mall location.
- Mall configuration.
- Mall lifecycle transitions.

Audit event storage ownership remains subject to ARC-012.

## 17. Open Architecture Decisions

| ID | Decision | Status |
|---|---|---|
| MALL-DEC-001 | Mall ownership versus operational management semantics | Pending Decision |
| MALL-DEC-002 | Organization-to-mall cardinality | Pending Decision |
| MALL-DEC-003 | Mall identifier format and uniqueness scope | Pending Decision |
| MALL-DEC-004 | Mall lifecycle and approval policy | Pending Decision |
| MALL-DEC-005 | Mall suspension effects on Leasing and Stores | Pending Decision |
| MALL-DEC-006 | Mall deactivation and decommissioning policy | Pending Decision |
| MALL-DEC-007 | Building, floor, wing, zone, and common-area ownership | Pending Decision |
| MALL-DEC-008 | Leasable unit and space ownership | Pending Decision |
| MALL-DEC-009 | Mall-to-store relationship cardinality | Pending Decision |
| MALL-DEC-010 | Mall transfer between organizations | Pending Decision |
| MALL-DEC-011 | Mall operating schedule and time-zone policy | Pending Decision |
| MALL-DEC-012 | Mall lifecycle event delivery guarantees | Pending Decision |

All decisions must be resolved through the appropriate ADR or formally approved domain decision record.

## 18. Acceptance Criteria

This document may be considered architecture-approved only when:

- [ ] Mall purpose and domain boundaries are approved.
- [ ] Mall identity is separate from Organization identity.
- [ ] Organization association rules are defined.
- [ ] Mall lifecycle and state transitions are approved.
- [ ] Mall ownership and operational management semantics are explicit.
- [ ] Mall location and physical structure ownership are defined.
- [ ] Leasing boundary is explicit.
- [ ] Tenant and Store boundaries are explicit.
- [ ] Application capabilities are reviewed.
- [ ] Domain event definitions are reviewed.
- [ ] Authorization and resource scope requirements are approved.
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
| ARC-006 | Authorization and resource scope |
| ARC-010 | Stores, Leasing, Inventory, and location boundaries |
| ARC-012 | Audit and security event ownership |
| ARC-013 | Physical schema ownership |
| ARC-016 | Dependency rules and architecture guards |

This document contributes evidence toward these findings but does not independently close any of them.

## 20. Change History

| Version | Date | Description |
|---|---|---|
| 1.0.0 | 2026-12-31 | Initial proposed Malls domain ownership specification. |

**Final Status:** Draft — Pending Architecture Review

**Approval:** Not yet granted.