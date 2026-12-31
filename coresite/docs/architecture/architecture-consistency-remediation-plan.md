# CoreSite Architecture Consistency Remediation Plan

**Document Path:** `docs/architecture/architecture-consistency-remediation-plan.md`  
**Status:** Draft — Pending Architecture Review  
**Date:** 2026-12-29  
**Scope:** ADR-0001 through ADR-0008, architecture documentation, Domain Responsibility Matrix, and documentation-level architecture contracts.

---

## 1. Purpose

This document defines a controlled remediation plan to resolve terminology inconsistencies, domain ownership ambiguities, cross-document conflicts, incomplete architectural decisions, and missing acceptance criteria across CoreSite architecture documentation.

The objective is to establish one consistent and reviewable architecture specification before modifying application source code.

This plan does not authorize:
- Application source-code changes.
- Database schema or migration changes.
- Rust crate restructuring.
- Infrastructure deployment changes.
- ADR approval without an explicit architecture review.
- Implementation of unresolved production capabilities.

## 2. Remediation Principles

All remediation work must follow these principles:

1. **Single source of architectural authority:** Each architectural decision must have a clearly identified authoritative document.
2. **No silent decision changes:** Proposed amendments must not be represented as approved decisions.
3. **Domain ownership:** Every operational business record must have one authoritative owning domain.
4. **Explicit integration:** Cross-domain communication must use documented application capabilities, query contracts, or approved integration events.
5. **Consistent terminology:** Architecture documents must use the same layer names and domain vocabulary.
6. **Traceable decisions:** Every unresolved decision must have an owner, dependencies, and acceptance criteria.
7. **Documentation before implementation:** Architecture contracts must be approved before corresponding source-code enforcement is introduced.
8. **No premature infrastructure commitment:** Open technology choices must not become mandatory implementation dependencies without justification.

## 3. Target Architecture Terminology

The canonical architecture model is:

| Layer | Responsibility | Must Not |
|---|---|---|
| Domain Layer | Entities, value objects, domain services, policies, and domain events | Depend on application, infrastructure, or transport frameworks |
| Application Layer | Use cases, orchestration, ports, transaction coordination, and application authorization enforcement | Depend on transport-specific implementation details |
| Infrastructure Layer | Persistence, external integrations, messaging, clocks, cryptography, and technical adapters | Own application business policy |
| Presentation Layer | HTTP and other inbound adapters, DTOs, transport validation, authentication middleware, and protocol mapping | Become the only enforcement point for business authorization |

The term **Interface Layer** must not be used as a synonym for Presentation Layer.

The word *interface* remains valid when referring to application ports or programming-language interfaces.

Application use cases must enforce authorization for protected business operations. Presentation-level checks are supplementary and do not replace application authorization.

## 4. File-by-File Remediation Register

### 4.1 Architecture Decision Records

| File | Required remediation | Priority |
|---|---|---|
| `docs/architecture/decisions/ADR-0001-system-architecture.md` | Harmonize four-layer terminology; reference the canonical 15-domain catalog; clarify the relationship between modular monolith, application workflows, and domain ownership; update references to ADR-0007 and ADR-0008 when accepted. Preserve unresolved deployment, MSRV, API versioning, performance, and recovery decisions. | Critical |
| `docs/architecture/decisions/ADR-0002-rust-technology-stack.md` | Reconcile the documented testing status with the latest reported repository validation; distinguish successful compilation/tests from functional completeness; document actual toolchain and MSRV policy; clarify dependency and feature-selection approval. | High |
| `docs/architecture/decisions/ADR-0003-database-selection.md` | Align logical domain ownership with physical persistence governance; clarify transaction boundaries, isolation and locking requirements, migration ownership, connection-pool policy, backup, recovery, and production database configuration. | Critical |
| `docs/architecture/decisions/ADR-0004-domain-boundaries.md` | Harmonize its domain catalog and ownership terminology with ADR-0007, ADR-0008, and the Domain Responsibility Matrix; clarify cross-domain reads, writes, workflows, and reviewed exceptions. | Critical |
| `docs/architecture/decisions/ADR-0005-integration-strategy.md` | Align command, domain event, and integration event terminology with ADR-0008; identify event ownership and delivery requirements; create a decision register for Outbox, Inbox, retries, idempotency, replay, dead-letter handling, and external contracts. | Critical |
| `docs/architecture/decisions/ADR-0006-authorization-architecture.md` | Clarify the distinction between 32 authorization roles and four customer classifications within the 36 catalog entries; align identity, customer profile, membership, application authorization, resource scopes, and subscription entitlements. Preserve unresolved authorization implementation decisions. | Critical |
| `docs/architecture/decisions/ADR-0007-architecture-and-domain-catalog-harmonization.md` | Retain as the terminology and domain-catalog harmonization proposal; reference ADR-0001 and ADR-0004 as the relevant decision records; clarify that the catalog is an initial catalog subject to governed evolution. | High |
| `docs/architecture/decisions/ADR-0008-domain-ownership-and-cross-domain-contracts.md` | Retain as the domain ownership and cross-domain contract proposal; clarify read-contract authorization, ownership exceptions, and the distinction between internal domain events and published integration events. | Critical |

**Acceptance condition:** All eight ADRs must have consistent terminology, references, scope, and status. No unresolved decision may be described as approved.

### 4.2 Architecture Supporting Documents

| File | Required remediation | Priority |
|---|---|---|
| `docs/architecture/domain-responsibility-matrix.md` | Validate all 15 domains; document authoritative records, lifecycle ownership, excluded responsibilities, application commands, query contracts, events, and cross-domain dependencies. Resolve or explicitly retain every TBD item. | Critical |
| `docs/architecture/dependency-rules.md` | Verify consistent use of Presentation Layer terminology and validate allowed and forbidden dependencies across all four layers. | Critical |
| `docs/architecture/dependency-matrix.md` | Define an explicit dependency matrix for Domain, Application, Infrastructure, and Presentation; identify permitted shared technical dependencies and prohibited cross-domain access. | Critical |
| `docs/architecture/module-boundaries.md` | Describe module boundaries, public application capabilities, private domain implementation, repository ownership, and cross-domain access restrictions. | High |
| `docs/architecture/rust-workspace-design.md` | Ensure the workspace and crate model reflects the approved modular-monolith architecture; distinguish product applications, shared foundation crates, and domain modules. Do not require one crate per domain. | High |
| `docs/architecture/implementation-blueprint.md` | Update the document's decision references, approval status, implementation prerequisites, and phase dependencies. Ensure it does not imply that proposed ADRs are already approved. | Critical |
| `docs/architecture/engineering-standards.md` | Align architecture terminology, Rust/toolchain policy, test expectations, security requirements, and documentation governance with approved ADRs. | High |

### 4.3 Architecture Documents Currently Reported Empty

The following files were reported as zero-byte or zero-line documents during the 2026-12-29 repository inspection. Their contents must be created from approved decisions, not invented independently.

| File | Required initial content | Priority |
|---|---|---|
| `docs/architecture/testing-architecture.md` | Test levels, test ownership, fixtures, contract tests, architecture tests, integration tests, security tests, performance tests, and CI expectations. | High |
| `docs/architecture/api-architecture.md` | API boundary, routing, DTO policy, authentication middleware, application authorization, error mapping, versioning, and API contract policy. | High |
| `docs/architecture/infrastructure-architecture.md` | Infrastructure adapter boundaries, database access, external integrations, messaging, configuration, observability, and deployment concerns. | High |
| `docs/architecture/application-architecture.md` | Use-case structure, application services, ports, orchestration, transaction coordination, and authorization enforcement. | Critical |
| `docs/architecture/architecture-readiness-checklist.md` | Approval gates and evidence required before implementation. | High |
| `docs/architecture/event-architecture.md` | Domain event and integration event definitions, ownership, versioning, delivery, Outbox/Inbox decisions, retries, and recovery. | Critical |
| `docs/architecture/naming-conventions.md` | Naming rules for domains, modules, crates, types, IDs, permissions, events, database objects, and APIs. | Medium |
| `docs/security/secure-coding.md` | Secure coding requirements, input validation, authorization enforcement, secret handling, and sensitive-data protection. | High |
| `docs/security/security-testing.md` | Security test categories, negative tests, authorization tests, tenant isolation, and privileged-operation tests. | High |
| `docs/security/threat-model.md` | Assets, trust boundaries, threat actors, abuse cases, mitigations, and residual risks. | High |
| `docs/security/secrets-management.md` | Secret storage, access, rotation, redaction, environment separation, and incident handling. | High |
| `docs/operations/incident-response.md` | Incident classification, escalation, containment, recovery, and post-incident review. | Medium |
| `docs/operations/deployment.md` | Deployment topology, environment configuration, release strategy, health checks, and rollback. | High |
| `docs/operations/monitoring.md` | Logs, metrics, traces, health checks, alerting, and operational ownership. | High |
| `docs/operations/backup-recovery.md` | Backup policy, restore testing, recovery objectives, retention, and disaster recovery. | Critical |

The reported empty-file status must be revalidated against the current worktree before editing. No document should be overwritten based solely on an earlier inventory.

## 5. Cross-Document Dependency Map

The following dependency order governs remediation:

| Upstream document | Dependent documents | Required consistency |
|---|---|---|
| ADR-0001 | ADR-0002, ADR-0003, ADR-0004, ADR-0005, ADR-0006, ADR-0007, ADR-0008 | Overall architecture and layer terminology |
| ADR-0002 | Engineering Standards, Rust Workspace Design, Testing Architecture | Rust toolchain and technology policy |
| ADR-0003 | ADR-0004, Domain Responsibility Matrix, Infrastructure Architecture, Backup and Recovery | Persistence ownership and database governance |
| ADR-0004 | ADR-0007, ADR-0008, Domain Responsibility Matrix, Dependency Rules | Domain catalog and boundaries |
| ADR-0005 | ADR-0008, Event Architecture, API Architecture, Infrastructure Architecture | Integration contracts and event lifecycle |
| ADR-0006 | ADR-0001, ADR-0008, Application Architecture, API Architecture, Security documents | Identity, authentication, authorization, and entitlements |
| ADR-0007 | ADR-0001, ADR-0004, Dependency Rules, Dependency Matrix | Canonical terminology and catalog references |
| ADR-0008 | ADR-0004, ADR-0005, Domain Responsibility Matrix, Event Architecture | Ownership and cross-domain contracts |
| Domain Responsibility Matrix | Application Architecture, Dependency Rules, Event Architecture, Testing Architecture | Operational ownership and enforceable boundaries |
| Dependency Rules | Dependency Matrix, Module Boundaries, Architecture Tests | Allowed dependency direction |

A downstream document must not silently introduce a decision that conflicts with its upstream authority.

## 6. Open Architecture Decision Register

The following decisions must be closed or explicitly deferred before the affected capability enters implementation.

| ID | Open decision | Related documents | Required outcome |
|---|---|---|---|
| DEC-01 | Canonical layer terminology and final dependency model | ADR-0001, ADR-0007, dependency-rules.md | Approved four-layer model |
| DEC-02 | Final domain ownership and lifecycle map | ADR-0004, ADR-0008, Domain Responsibility Matrix | Approved ownership for all 15 domains |
| DEC-03 | Physical persistence and transaction boundaries | ADR-0003, ADR-0004 | Database ownership and transaction policy |
| DEC-04 | POS-to-Sales commit lifecycle | ADR-0004, ADR-0005, ADR-0008, Domain Responsibility Matrix | Explicit checkout and sale state transitions |
| DEC-05 | SeyPay payment and reconciliation contract | ADR-0003, ADR-0005, ADR-0008 | Payment references, status mapping, idempotency, and reconciliation |
| DEC-06 | Refund and settlement interaction | ADR-0003, ADR-0004, ADR-0005, ADR-0008 | Refund ownership and settlement impact contract |
| DEC-07 | Event transport and delivery guarantees | ADR-0005, ADR-0008, event-architecture.md | Approved delivery and recovery policy |
| DEC-08 | Outbox and Inbox implementation | ADR-0003, ADR-0005, event-architecture.md | Ownership, atomicity, deduplication, and failure recovery |
| DEC-09 | Integration retry, timeout, and circuit-breaker policy | ADR-0005, infrastructure-architecture.md | Approved defaults and exception policy |
| DEC-10 | Identity and authentication integration | ADR-0001, ADR-0006, api-architecture.md | Trusted identity and authentication boundary |
| DEC-11 | Canonical permission registry and role-permission matrix | ADR-0006, security documents | Approved permission definitions and grant rules |
| DEC-12 | Customer classification semantics | ADR-0006, ADR-0008, Domain Responsibility Matrix | Explicit distinction between customer classifications and authorization roles |
| DEC-13 | Authorization context and resource-scope evaluation | ADR-0006, application-architecture.md | Approved application enforcement contract |
| DEC-14 | Subscription entitlement evaluation | ADR-0006, Domain Responsibility Matrix | Clear separation from identity authorization |
| DEC-15 | Reporting projection consistency and access policy | ADR-0004, ADR-0008, Domain Responsibility Matrix | Source ownership, freshness, and authorization |
| DEC-16 | Rust MSRV and dependency policy | ADR-0001, ADR-0002, engineering-standards.md | Verified toolchain and dependency compatibility |
| DEC-17 | Production database operations | ADR-0003, infrastructure-architecture.md, backup-recovery.md | Pool, isolation, backup, restore, and monitoring policy |
| DEC-18 | Deployment topology and recovery objectives | ADR-0001, ADR-0003, deployment.md | Approved deployment and recovery design |
| DEC-19 | API versioning and error contract | ADR-0001, ADR-0005, api-architecture.md | Stable API compatibility policy |
| DEC-20 | Performance targets and SLOs | ADR-0001, testing-architecture.md, monitoring.md | Measurable, workload-based targets |

Every decision must record:
- Decision ID.
- Description.
- Decision owner.
- Related ADRs and documents.
- Options considered where applicable.
- Selected outcome or explicit deferral.
- Rationale and consequences.
- Acceptance evidence.
- Review date.

An unresolved decision may remain deferred only if the affected implementation capability is also blocked.

## 7. Priority and Execution Phases

### Phase A — Terminology and Document Authority

Tasks:
- Harmonize the four architecture-layer names.
- Establish ADR and supporting-document authority.
- Correct references between ADR-0001 and ADR-0008.
- Identify duplicated or conflicting definitions.

Exit criteria:
- No contradictory layer terminology remains.
- Every architectural topic has an authoritative document.
- ADR status and approval history are accurate.

### Phase B — Domain Ownership

Tasks:
- Review the 15-domain catalog.
- Validate every domain's ownership and exclusions.
- Resolve cross-domain read/write boundaries.
- Clarify POS, Sales, Refunds, Settlements, Customers, and Subscriptions responsibilities.

Exit criteria:
- Every operational record has one authoritative owner.
- Cross-domain operations use documented application capabilities.
- Domain Responsibility Matrix has no unowned critical lifecycle.

### Phase C — Integration and Security Contracts

Tasks:
- Define command, domain event, and integration event semantics.
- Close critical POS–Sales–SeyPay workflow decisions.
- Define refund and settlement reconciliation.
- Clarify Identity, Authentication, Authorization, and Subscription boundaries.
- Define reporting projection access policy.

Exit criteria:
- Critical workflows have documented states and failure paths.
- Event ownership and delivery requirements are explicit.
- Protected operations have application-level authorization requirements.

### Phase D — Supporting Architecture Documents

Tasks:
- Complete Application Architecture.
- Complete API Architecture.
- Complete Infrastructure Architecture.
- Complete Event Architecture.
- Complete Testing Architecture.
- Complete security and operations documents.

Exit criteria:
- Each document is consistent with approved ADRs.
- No supporting document introduces unapproved architectural decisions.
- Required testing and operational controls are documented.

### Phase E — Architecture Contract and Readiness Review

Tasks:
- Define testable dependency rules.
- Define domain boundary rules.
- Define application authorization enforcement requirements.
- Define integration contract requirements.
- Establish architecture readiness checklist.

Exit criteria:
- Every mandatory architecture rule has an observable verification method.
- Architecture review has been completed.
- Implementation blockers and deferred decisions are documented.

## 8. Architecture Contract Requirements

Before source-code implementation, the architecture must define machine-verifiable requirements for:

1. Layer dependency direction.
2. Prohibited framework dependencies in Domain Layer.
3. Prohibited infrastructure access from Application Layer.
4. Prohibited direct persistence access across domains.
5. Domain ownership and repository boundaries.
6. Application capability contracts.
7. Cross-domain event ownership.
8. Presentation-to-Application interaction.
9. Application-level authorization enforcement.
10. Shared crate restrictions.
11. Domain catalog consistency.
12. API and integration contract versioning.

Architecture tests must verify actual repository structure and source dependencies. A passing test suite alone does not prove that every architecture requirement has been correctly represented; test coverage and false-negative limitations must also be reviewed.

## 9. Documentation Governance

Every architecture document must contain:

- Document title.
- Canonical document path.
- Status.
- Owner.
- Scope.
- Related ADRs.
- Decision dependencies.
- Open decisions, if any.
- Acceptance criteria.
- Change history.

Permitted statuses:

| Status | Meaning |
|---|---|
| Draft | Under preparation |
| Proposed | Submitted for review |
| Accepted | Formally approved |
| Superseded | Replaced by a later decision |
| Rejected | Reviewed and not accepted |
| Deferred | Decision intentionally postponed |

A proposal must not be labeled Accepted merely because its contents are consistent with other proposals.

## 10. Global Acceptance Criteria

The remediation plan is complete only when all of the following conditions are satisfied:

- [ ] ADR-0001 through ADR-0008 have been reviewed together.
- [ ] Four-layer terminology is consistent.
- [ ] The initial 15-domain catalog is consistent across all documents.
- [ ] Domain Responsibility Matrix has completed domain-owner review.
- [ ] Each operational business record has an authoritative owner.
- [ ] Cross-domain commands and queries are documented.
- [ ] Domain events and integration events are distinguished.
- [ ] POS–Sales–SeyPay workflow contract is documented.
- [ ] Refund–Settlement–SeyPay reconciliation contract is documented.
- [ ] Customer classifications are distinguished from authorization roles.
- [ ] Authentication, authorization, and subscription entitlements are separated.
- [ ] Database ownership and transaction boundaries are documented.
- [ ] Open decisions have owners and acceptance criteria.
- [ ] Empty supporting documents have been completed or explicitly deferred.
- [ ] Architecture contracts have measurable verification methods.
- [ ] Documentation references have been checked for accuracy.
- [ ] All affected ADRs have explicit approval or deferral status.
- [ ] Implementation Readiness Review has been completed.

## 11. Implementation Gate

No broad source-code refactoring or production feature implementation should begin solely because this remediation plan exists.

The implementation gate requires:

1. Architecture decisions formally accepted or explicitly deferred with implementation impact documented.
2. Domain ownership reviewed and approved.
3. Critical cross-domain workflow contracts approved.
4. Database and integration boundaries documented.
5. Security and authorization boundaries approved.
6. Architecture contracts testable.
7. Repository baseline and worktree state reviewed.
8. A separate implementation plan approved.

This gate does not prohibit isolated, explicitly authorized documentation or tooling work that does not pre-empt unresolved architecture decisions.

## 12. Change History

| Date | Change |
|---|---|
| 2026-12-29 | Initial remediation plan drafted following review of ADR-0001 through ADR-0008 and supporting architecture documentation. |

---

**End of Document**