# ADR — Organization and Mall Cardinality

**Decision ID:** ORG-MALL-DEC-001  
**Title:** Organization-to-Mall Relationship and Mall Owner Role Separation  
**Status:** Proposed — Pending Architecture Approval  
**Date:** 2026-12-31  
**Related ADRs:** ADR-0001, ADR-0004, ADR-0006, ADR-0007, ADR-0008  
**Affected Domains:** Organizations, Malls, Leasing, Authorization

## 1. Context

CoreSite distinguishes organizational identity from mall operational identity.

A Mall Organization represents a business organization registered within CoreSite.

A Mall represents a shopping mall or retail center managed as an operational business resource.

The Mall Owner role is an authorization role assigned to an eligible identity. It is not an organization type or a separate organization entity.

The architecture must prevent duplication of organization and mall ownership records and avoid treating a Mall Organization as a parent organization of Tenant Organizations.

## 2. Decision

The proposed organization-to-mall cardinality is one-to-many:

- One Mall Organization may be associated with multiple Mall records.
- Each Mall has one primary responsible organization reference at a given time.
- The Mall record is owned by the Malls domain.
- The Organization record is owned by the Organizations domain.
- The association is represented by a reference, not duplicated ownership of the Organization entity.

The following distinctions are mandatory:

- Organization identity belongs to Organizations.
- Mall identity and operational lifecycle belong to Malls.
- Commercial lease and occupancy relationships belong to Leasing.
- Mall Owner role and role grants belong to Authorization.

## 3. Authorization Rules

Mall Owner is an authorization role, not an organization type.

A Mall Owner role grant must satisfy:

- Valid identity.
- Valid membership.
- Eligible Mall Organization type.
- Authorized role grant actor.
- Valid organization/resource scope.
- Approved permission policy.
- Separation of Duties requirements where applicable.

An organization being classified as Mall Organization does not automatically grant Mall Owner permissions to its members.

## 4. Non-Goals

This decision does not determine:

- Legal ownership of mall property.
- Ownership transfer workflow.
- Multiple legal owners or joint ventures.
- Mall operator and property manager contractual models.
- Complete mall-to-store cardinality.
- Physical mall asset hierarchy.
- Final database schema.

These require separate business and architecture decisions.

## 5. Consequences

- Organizations and Malls maintain separate authoritative records.
- Malls references Organizations through an explicit application contract.
- Leasing remains the authority for commercial occupancy.
- Authorization remains the authority for role grants and permissions.
- Cross-domain persistence access remains prohibited.

## 6. Acceptance Criteria

- [ ] Organization and Mall are separate domain entities.
- [ ] One-to-many cardinality is approved.
- [ ] Primary organization association semantics are approved.
- [ ] Mall Owner remains an authorization role.
- [ ] Role grant eligibility follows ADR-0006.
- [ ] Leasing owns tenant occupancy relationships.
- [ ] No duplicate organization ownership is introduced.
- [ ] Organizations and Malls documentation reflect this decision.
- [ ] Domain Responsibility Matrix is updated.
- [ ] Physical schema follows approved domain ownership.

**Final Status:** Proposed — Pending Architecture Approval.