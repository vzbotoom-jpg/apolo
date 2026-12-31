---
title: Canonical Architecture Decision Register
status: Approved as Architecture Governance Document
approval_scope:
  - Apolo Integrated Ecosystem Architectural Direction
  - Architecture Governance and Decision Registry
technical_decisions: Individually Governed
authority: Apolo Architecture Owner
last_updated: 2026-12-31
---

# Canonical Architecture Decision Register

**Document:** Canonical Architecture Decision Register
**System:** CoreSite
**Organization:** Apolo Inc.
**Document Status:** Approved as Architecture Governance Document
**Approval Scope:** Strategic Architectural Direction and Governance Document
**Technical Decision Status:** Individually Governed — Separate Review and Approval Required
**Architecture Scope:** CoreSite and Apolo Ecosystem Integration
**Canonical Location:** `coresite/docs/architecture/canonical-architecture-decision-register.md`
**Last Updated:** 2026-12-31
**Decision Authority:** Apolo Architecture Owner
**Related Documents:** ADR-0001 through ADR-0008, Domain Responsibility Matrix, Architecture Consistency Remediation Plan, Architecture Consistency Remediation Register

---

## 1. Purpose

This document establishes a consolidated, traceable register of canonical architecture decisions and architectural directions governing CoreSite and its integration with the Apolo ecosystem.

Its primary objectives are:

1. Establish one consistent architectural reference across architecture decision records.
2. Prevent conflicting interpretations between architecture documents and implementation.
3. Distinguish confirmed architectural directions from proposed and unresolved technical decisions.
4. Establish traceability between architectural decisions, domain responsibilities, implementation constraints, and remediation findings.
5. Define the governance process for reviewing, approving, superseding, and changing architectural decisions.
6. Preserve clear ownership boundaries while enabling consistent ecosystem-wide integration.

This document is a consolidation and governance artifact. It does not automatically approve, replace, or supersede existing ADRs.

## 2. Document Authority and Governance

### 2.1 Authority hierarchy

The following hierarchy governs the interpretation of architecture documentation:

1. Explicit decisions approved by the authorized architecture owner.
2. Approved Architecture Decision Records.
3. This Canonical Architecture Decision Register, as a consolidated index of approved and pending decisions.
4. Supporting architecture documents, including the Domain Responsibility Matrix and engineering standards.
5. Implementation proposals and working notes.

A supporting document must not silently override an approved ADR.

Where documents conflict, implementation must not independently choose whichever interpretation is most convenient. The conflict must be recorded and referred to the responsible decision owner.

### 2.2 Relationship with ADR documents

The existing ADR documents retain their individual authority and lifecycle.

| Document | Subject                                       | Current Status   |
| -------- | --------------------------------------------- | ---------------- |
| ADR-0001 | System Architecture                           | Proposed         |
| ADR-0002 | Rust Technology Stack                         | Proposed         |
| ADR-0003 | Database Selection                            | Proposed         |
| ADR-0004 | Domain Boundaries                             | Proposed         |
| ADR-0005 | Integration Strategy                          | Proposed         |
| ADR-0006 | Authorization Architecture                    | Proposed         |
| ADR-0007 | Architecture and Domain Catalog Harmonization | Draft            |
| ADR-0008 | Domain Ownership and Cross-Domain Contracts   | Draft for Review |

The inclusion of an ADR in this register does not change its status.

### 2.3 Decision authority

The Apolo Architecture Owner is responsible for:

- Reviewing architectural proposals.
- Confirming decision scope and consequences.
- Approving or rejecting decisions within the owner's authority.
- Resolving cross-document inconsistencies.
- Requiring additional technical evidence where necessary.
- Authorizing changes to canonical architecture documentation.

Domain owners and technical owners provide domain-specific evidence and recommendations. They must not independently override ecosystem-wide architectural decisions.

---

## 3. Decision Status Model

Decision status in this document is separate from the remediation status used in the Architecture Consistency Remediation Register.

| Status                           | Meaning                                                                                                     |
| -------------------------------- | ----------------------------------------------------------------------------------------------------------- |
| Confirmed by Owner               | Explicitly confirmed by the authorized owner, within the stated scope.                                      |
| Approved Architectural Direction | An architectural principle or direction has been approved, but its detailed implementation may remain open. |
| Approved                         | A specific decision has completed the required review and approval.                                         |
| Proposed                         | A decision has been proposed but has not been approved.                                                     |
| Pending Review                   | The decision requires review, evidence, or explicit owner confirmation.                                     |
| Deferred                         | The decision is intentionally postponed.                                                                    |
| Rejected                         | The proposal was reviewed and rejected.                                                                     |
| Superseded                       | A later approved decision replaces the earlier decision.                                                    |

A decision must not be labeled Approved merely because it appears consistently in multiple documents.

An architectural direction does not automatically approve every implementation detail required to realize it.

---

## 4. Canonical Ecosystem Architecture Principles

### 4.1 Unified Technology Ecosystem

**Decision ID:** CAP-001
**Status:** Approved Architectural Direction
**Scope:** Apolo ecosystem

Apolo products shall be developed as an integrated technology ecosystem with shared architectural standards, interoperable services, consistent security principles, and explicit integration contracts.

The ecosystem direction includes:

- CoreSite
- CoreSite Workspace
- SwechAI
- SeyPay
- Wallet
- Future Apolo products and platform capabilities

The ecosystem may provide shared infrastructure and platform capabilities while preserving each product's independent business responsibilities.

The architectural objective is to establish consistent cross-product integration without requiring every product to share the same internal implementation or deployment lifecycle.

### 4.2 Unified Platform Foundation

**Decision ID:** CAP-002
**Status:** Approved Architectural Direction
**Scope:** Apolo ecosystem

Shared platform capabilities are an architectural direction for the Apolo ecosystem.

Potential shared capabilities include:

- Identity and account infrastructure.
- Authentication and authorization foundations.
- Security and cryptographic services.
- API and integration standards.
- Observability and operational standards.
- Shared developer infrastructure.
- Billing and subscription integration.
- Cross-product service identity and trust mechanisms.

The precise ownership, deployment topology, service boundaries, and implementation of each capability remain subject to individual decisions.

This direction does not establish that all capabilities must be implemented as separate microservices.

### 4.3 Domain Ownership

**Decision ID:** CAP-003
**Status:** Approved Architectural Direction
**Scope:** CoreSite

Every operational business record and its authoritative lifecycle must have a clearly identified owning domain.

A domain must not allow another domain to bypass its business rules or directly modify its private persistence implementation.

Cross-domain interactions must use explicit application capabilities, approved query contracts, or versioned integration contracts.

### 4.4 Explicit Integration

**Decision ID:** CAP-004
**Status:** Approved Architectural Direction
**Scope:** CoreSite and Apolo ecosystem

Product and domain integration must use explicit, documented, versioned, and security-controlled contracts.

Integration must preserve:

- Data ownership.
- Authorization context.
- Contract compatibility.
- Idempotency where required.
- Failure classification.
- Observability.
- Auditability.
- Reconciliation requirements for financial workflows.

Internal implementation details must not become accidental external contracts.

### 4.5 Security by Design

**Decision ID:** CAP-005
**Status:** Approved Architectural Direction
**Scope:** CoreSite and Apolo ecosystem

Security must be incorporated into architecture, implementation, integration, and operations.

Security controls include:

- Authentication and authorization separation.
- Least-privilege access.
- Resource-scoped authorization.
- Organization and tenant isolation.
- Service identity and trust boundaries.
- Sensitive data protection.
- Auditability.
- Secure secrets handling.
- Explicit authorization of sensitive operations.

Presentation-level checks are supplementary. Application capabilities must enforce business authorization.

### 4.6 Independent Scalability

**Decision ID:** CAP-006
**Status:** Approved Architectural Direction
**Scope:** Apolo ecosystem

Products and domains should be capable of evolving and scaling according to their actual workload, reliability, operational, and business requirements.

Scalability must not be achieved by unnecessarily coupling product internals.

The use of distributed services, separate deployment units, message brokers, caches, replicas, or other infrastructure must be justified by measurable requirements.

---

## 5. Canonical CoreSite Architecture Baseline

### 5.1 Architectural style

**Decision ID:** CORE-001
**Status:** Proposed
**Source:** ADR-0001, ADR-0004

The proposed CoreSite architecture is a Domain-Oriented Modular Monolith using Clean Architecture principles.

The intended initial architecture emphasizes:

- Explicit domain boundaries.
- Clear application capabilities.
- Domain-owned persistence.
- Controlled cross-domain interaction.
- A single coherent backend architecture.
- Avoidance of premature microservice decomposition.

The final approval remains subject to ADR review.

### 5.2 Canonical logical layers

**Decision ID:** CORE-002
**Status:** Confirmed by Owner
**Source:** ADR-0001, ADR-0004, ADR-0007, ADR-0008

The canonical layer terminology is:

1. Domain
2. Application
3. Infrastructure
4. Presentation

#### Domain Layer

Responsible for:

- Business entities.
- Value objects.
- Domain services.
- Business invariants.
- Domain events.

Must not depend on transport frameworks, database drivers, or external infrastructure implementations.

#### Application Layer

Responsible for:

- Use cases.
- Application services.
- Input and output ports.
- Workflow orchestration.
- Application-level authorization enforcement.
- Transaction coordination.

#### Infrastructure Layer

Responsible for:

- Persistence adapters.
- Database implementations.
- External service clients.
- Message transport.
- Cache and storage adapters.
- Technical integration implementations.

#### Presentation Layer

Responsible for:

- HTTP routes and handlers.
- Transport DTOs.
- Request and response mapping.
- Transport-level validation.
- Authentication middleware.
- Protocol-specific error mapping.

Presentation must not become the only enforcement point for business authorization.

### 5.3 Domain catalog

**Decision ID:** CORE-003
**Status:** Proposed
**Source:** ADR-0004, ADR-0007, ADR-0008, Domain Responsibility Matrix

The canonical proposed CoreSite domain catalog contains 15 domains:

1. Organizations
2. Malls
3. Tenants
4. Leasing
5. Stores
6. Catalog
7. Inventory
8. Pricing
9. POS
10. Sales
11. Refunds
12. Settlements
13. Customers
14. Subscriptions
15. Reporting

The domain catalog defines logical business boundaries.

It does not require one Rust crate per domain.

### 5.4 Runtime and deployment topology

**Decision ID:** CORE-004
**Status:** Pending Review
**Source:** ADR-0001, ADR-0002, workspace architecture

The distinction between the following concepts must be explicitly documented:

- Logical application.
- Workspace package.
- Runtime process.
- Deployable artifact.
- Deployment unit.
- Independently operated service.

The presence of API, Worker, or CLI applications does not automatically mean that CoreSite is a microservice architecture.

The final deployment topology remains open.

---

## 6. Domain Ownership and Data Architecture

### 6.1 Single authoritative ownership

**Decision ID:** DATA-001
**Status:** Proposed
**Source:** ADR-0003, ADR-0004, ADR-0007, ADR-0008

Each operational record must have one authoritative owning domain.

The owning domain controls:

- Business rules.
- Lifecycle transitions.
- Validation.
- Authoritative persistence.
- Domain-level consistency.
- Relevant business events.

Other domains must use approved capabilities or contracts.

### 6.2 Persistence boundaries

**Decision ID:** DATA-002
**Status:** Pending Review
**Source:** ADR-0003, ADR-0004

The initial database architecture may use one shared relational database deployment while preserving logical domain ownership.

The following decisions remain subject to review:

- Physical schema ownership.
- Table ownership.
- Cross-domain foreign-key policy.
- Database permissions.
- Migration ownership.
- Cross-domain query exceptions.
- Reporting read-model ownership.

A shared database does not grant unrestricted cross-domain table access.

### 6.3 Transaction boundaries

**Decision ID:** DATA-003
**Status:** Proposed
**Source:** ADR-0003, ADR-0004, ADR-0005

Transactions should remain within one domain whenever practical.

Cross-domain workflows should be coordinated through explicit application capabilities and integration contracts.

Cross-domain atomic database transactions must not become the default integration mechanism.

External network calls must not be performed while holding an open database transaction.

### 6.4 Financial data separation

**Decision ID:** DATA-004
**Status:** Proposed
**Source:** ADR-0003, ADR-0005

The financial ownership boundary is:

- SeyPay owns payment execution and its authoritative payment ledger.
- CoreSite owns retail business records and its own settlement records.
- CoreSite must not silently duplicate SeyPay's authoritative payment ledger.
- Financial reconciliation must use explicit references and integration contracts.

The detailed state machines and reconciliation procedures remain open.

---

## 7. Shared Identity and Security Architecture

### 7.1 Identity architecture

**Decision ID:** SEC-001
**Status:** Pending Review
**Source:** ADR-0001, ADR-0006, ADR-0008

The ecosystem requires consistent identity and security principles.

The following ownership boundaries require explicit approval:

- Account lifecycle.
- Identity records.
- Credential management.
- Authentication.
- Authorization.
- Organization membership.
- Service identities.
- Session management.
- Token lifecycle.
- Cross-product identity integration.

A shared Apolo identity platform remains a proposed architectural direction until explicitly approved.

### 7.2 Authorization model

**Decision ID:** SEC-002
**Status:** Proposed
**Source:** ADR-0006

The proposed CoreSite authorization model combines RBAC and ABAC.

Authorization must consider:

- Principal identity.
- Organization membership.
- Active organization context.
- Role grants.
- Permission.
- Resource ownership.
- Resource scope.
- Relevant resource attributes.
- Business and security context.

Authorization must be enforced by application capabilities.

### 7.3 Role catalog

**Decision ID:** SEC-003
**Status:** Proposed
**Source:** ADR-0006

The proposed catalog contains 36 entries:

- 5 Platform roles.
- 10 Mall Management roles.
- 7 Tenant roles.
- 10 Store Operations roles.
- 4 Customer classifications.

This represents 32 authorization roles and 4 customer classifications.

Customer classifications must not be treated as ordinary organization role grants.

The final permission registry, permission matrix, grant policies, and resource scope rules remain subject to review.

### 7.4 Subscription entitlement separation

**Decision ID:** SEC-004
**Status:** Proposed
**Source:** ADR-0006

Authorization and subscription entitlement are separate concerns.

Authorization determines whether a principal may perform an operation on a resource.

Subscription entitlement determines whether an organization or account is entitled to use a product capability.

An active subscription must not automatically grant permissions.

---

## 8. Integration and Event Architecture

### 8.1 Integration contracts

**Decision ID:** INT-001
**Status:** Proposed
**Source:** ADR-0005, ADR-0007, ADR-0008

Cross-domain and cross-product communication must use explicit contracts.

Contracts should define:

- Ownership.
- Purpose.
- Inputs and outputs.
- Versioning.
- Validation.
- Authorization.
- Error behavior.
- Timeout expectations.
- Idempotency requirements.
- Compatibility policy.

### 8.2 Command and event distinction

**Decision ID:** INT-002
**Status:** Proposed
**Source:** ADR-0005, ADR-0007, ADR-0008

The architecture distinguishes:

**Command:** a request to perform an operation. It may succeed or be rejected.

**Domain Event:** a fact that has occurred and has been committed within its owning domain.

**Integration Event:** a versioned published contract intended for external domain or product consumers.

Not every domain event must become an integration event.

### 8.3 Messaging reliability

**Decision ID:** INT-003
**Status:** Pending Review
**Source:** ADR-0005

The following require explicit decisions:

- Transactional Outbox.
- Inbox and duplicate detection.
- Delivery guarantees.
- Event ordering.
- Retry policy.
- Dead-letter handling.
- Replay authorization.
- Retention.
- Projection rebuild.
- Failure recovery.

### 8.4 External integrations

**Decision ID:** INT-004
**Status:** Proposed
**Source:** ADR-0005

External integration boundaries must preserve ownership and trust.

SeyPay integration must preserve financial ownership.

SwechAI integration must treat AI output as untrusted input.

AI-generated output must not bypass CoreSite authorization, business validation, audit, or domain invariants.

CoreSite's essential retail operations must not require SwechAI or CoreSite Workspace to remain available unless a specific approved business capability explicitly depends on them.

---

## 9. CoreSite and Apolo Ecosystem Product Boundaries

### 9.1 CoreSite

CoreSite is the Mall and Retail Management platform.

Its responsibilities include the defined mall, tenant, leasing, store, catalog, inventory, pricing, POS, sales, refund, settlement, customer, subscription, and reporting capabilities.

### 9.2 CoreSite Workspace

CoreSite Workspace is an ecosystem productivity and collaboration product.

Its final domain ownership and integration contracts require separate architecture documentation.

### 9.3 SwechAI

SwechAI is the Apolo AI platform.

Its model execution, inference, usage tracking, and integration responsibilities must be defined through explicit contracts.

AI output must remain subject to the consuming product's authorization and validation policies.

### 9.4 SeyPay

SeyPay is the payment infrastructure product.

It owns payment execution and its authoritative payment ledger.

CoreSite consumes payment outcomes through controlled integration contracts.

### 9.5 Wallet

Wallet is an Apolo ecosystem capability whose financial, account, ledger, and product ownership boundaries require a dedicated architecture decision.

This document does not assume that Wallet is the same system as SeyPay or that their responsibilities are interchangeable.

---

## 10. Technology and Engineering Baseline

### 10.1 Rust technology direction

**Decision ID:** TECH-001
**Status:** Proposed
**Source:** ADR-0002

The proposed CoreSite technology stack includes:

- Rust Stable.
- Rust 2024 Edition.
- Axum 0.8.
- Tokio.
- Serde.
- Tower.
- SQLx.
- Tracing.

Exact dependency versions, feature selections, MSRV policy, and compatibility requirements remain governed by ADR-0002.

### 10.2 Database technology direction

**Decision ID:** TECH-002
**Status:** Proposed
**Source:** ADR-0003

The proposed production database baseline is MySQL 8.4 LTS with InnoDB and SQLx.

The local development and CI environment must validate compatibility with the intended production database.

MariaDB testing must not be treated as proof of complete MySQL compatibility.

### 10.3 Engineering quality

**Decision ID:** TECH-003
**Status:** Proposed
**Source:** ADR-0002, Engineering Standards

The engineering baseline should include:

- Formatting.
- Compilation and type checking.
- Linting.
- Automated testing.
- Dependency review.
- Security scanning.
- Reproducible builds.
- Code review.
- Migration validation.
- Integration and compatibility testing.

Passing compilation and linting does not establish behavioral correctness or production readiness.

---

## 11. Architecture Decision Registry

The following table is the consolidated decision index.

| ID       | Decision                              | Status                           | Primary Source                      |
| -------- | ------------------------------------- | -------------------------------- | ----------------------------------- |
| CAP-001  | Unified Technology Ecosystem          | Approved Architectural Direction | Owner-confirmed ecosystem direction |
| CAP-002  | Unified Platform Foundation           | Approved Architectural Direction | Owner-confirmed ecosystem direction |
| CAP-003  | Domain Ownership                      | Approved Architectural Direction | ADR-0004, ADR-0007, ADR-0008        |
| CAP-004  | Explicit Integration                  | Approved Architectural Direction | ADR-0005                            |
| CAP-005  | Security by Design                    | Approved Architectural Direction | ADR-0001, ADR-0006                  |
| CAP-006  | Independent Scalability               | Approved Architectural Direction | ADR-0001                            |
| CORE-001 | Domain-Oriented Modular Monolith      | Proposed                         | ADR-0001, ADR-0004                  |
| CORE-002 | Four Canonical Layers                 | Confirmed by Owner               | ADR-0001, ADR-0004, ADR-0007        |
| CORE-003 | 15-Domain Catalog                     | Proposed                         | ADR-0004, ADR-0007, ADR-0008        |
| CORE-004 | Runtime and Deployment Topology       | Pending Review                   | ADR-0001, ADR-0002                  |
| DATA-001 | Single Authoritative Domain Ownership | Proposed                         | ADR-0003, ADR-0004                  |
| DATA-002 | Physical Persistence Boundaries       | Pending Review                   | ADR-0003                            |
| DATA-003 | Transaction Boundaries                | Proposed                         | ADR-0003, ADR-0005                  |
| DATA-004 | Financial Data Separation             | Proposed                         | ADR-0003, ADR-0005                  |
| SEC-001  | Identity Architecture                 | Pending Review                   | ADR-0006                            |
| SEC-002  | RBAC and ABAC Authorization           | Proposed                         | ADR-0006                            |
| SEC-003  | Role Catalog                          | Proposed                         | ADR-0006                            |
| SEC-004  | Subscription Entitlement Separation   | Proposed                         | ADR-0006                            |
| INT-001  | Explicit Integration Contracts        | Proposed                         | ADR-0005                            |
| INT-002  | Command and Event Distinction         | Proposed                         | ADR-0005, ADR-0008                  |
| INT-003  | Messaging Reliability                 | Pending Review                   | ADR-0005                            |
| INT-004  | External Integration Boundaries       | Proposed                         | ADR-0005                            |
| TECH-001 | Rust Technology Stack                 | Proposed                         | ADR-0002                            |
| TECH-002 | MySQL Technology Baseline             | Proposed                         | ADR-0003                            |
| TECH-003 | Engineering Quality Baseline          | Proposed                         | ADR-0002                            |

The statuses in this table are specific to the entries in this register. They do not change the status of any source ADR.

---

## 12. Open Architecture Decisions

The following subjects require explicit review before they can become final implementation requirements.

| ID       | Open Decision                                               | Related Findings   |
| -------- | ----------------------------------------------------------- | ------------------ |
| OPEN-001 | Runtime process and deployment topology                     | ARC-001, ARC-016   |
| OPEN-002 | Final layer dependency rules and permitted exceptions       | ARC-016            |
| OPEN-003 | Domain ownership exceptions and approval process            | ARC-002            |
| OPEN-004 | Physical schema ownership and cross-domain constraints      | ARC-013            |
| OPEN-005 | POS, Sales, and SeyPay transaction state machine            | ARC-003            |
| OPEN-006 | Payment unknown outcome and reconciliation                  | ARC-003, ARC-004   |
| OPEN-007 | Refund and settlement lifecycle                             | ARC-004            |
| OPEN-008 | Identity and authentication ownership                       | ARC-005            |
| OPEN-009 | Permission registry and resource scope model                | ARC-006            |
| OPEN-010 | Role grant and privileged access policy                     | ARC-006            |
| OPEN-011 | Subscription entitlement consistency and cache invalidation | ARC-011            |
| OPEN-012 | Event transport and delivery guarantees                     | ARC-007, ARC-008   |
| OPEN-013 | Outbox, Inbox, retry, and replay policies                   | ARC-008            |
| OPEN-014 | Catalog, Pricing, and Inventory ownership details           | ARC-009, ARC-010   |
| OPEN-015 | Reporting freshness and recovery                            | ARC-014            |
| OPEN-016 | API contract versioning and error standards                 | ARC-017            |
| OPEN-017 | Secrets, observability, and incident response               | ARC-018            |
| OPEN-018 | Backup and disaster recovery objectives                     | ARC-018            |
| OPEN-019 | Numeric performance and availability SLOs                   | ADR-0001, ADR-0002 |

These entries are tracking references. They do not establish new decisions or automatically create new remediation findings.

---

## 13. Decision Dependencies

Architectural decisions must be reviewed with their dependencies in mind.

| Decision                        | Depends On                      |
| ------------------------------- | ------------------------------- |
| CORE-004 Runtime topology       | CORE-001, TECH-001, INT-003     |
| DATA-002 Persistence boundaries | CORE-003, DATA-001, TECH-002    |
| DATA-003 Transaction boundaries | DATA-001, DATA-002, INT-001     |
| DATA-004 Financial separation   | DATA-001, INT-001, INT-004      |
| SEC-001 Identity architecture   | CAP-002, CAP-005                |
| SEC-002 Authorization           | SEC-001, CORE-003               |
| SEC-003 Role catalog            | SEC-001, SEC-002                |
| SEC-004 Entitlement             | SEC-002, subscription ownership |
| INT-003 Messaging reliability   | DATA-003, INT-001, INT-002      |
| TECH-001 Technology stack       | CORE-001, CORE-002              |
| TECH-002 Database baseline      | DATA-002, DATA-003              |

A dependent decision must not be finalized while a critical prerequisite remains unresolved unless the decision owner explicitly accepts and documents the dependency risk.

---

## 14. Cross-Document Consistency Rules

All architecture documents and implementation proposals must comply with these rules.

1. Use the canonical layer names Domain, Application, Infrastructure, and Presentation.
2. Do not use Interface Layer as a synonym for Presentation Layer.
3. Preserve interface as a valid generic term for ports and programming interfaces.
4. Maintain one authoritative owner for each operational record and lifecycle.
5. Do not treat a shared database as permission for unrestricted cross-domain persistence access.
6. Keep Mall and Tenant Organizations independent; Leasing represents their commercial occupancy relationship.
7. Preserve the distinction between POS checkout workflow and authoritative Sales records.
8. Preserve the distinction between CoreSite settlement records and SeyPay's authoritative payment ledger.
9. Distinguish authentication, authorization, and subscription entitlement.
10. Distinguish domain events from published integration events.
11. Do not allow AI output to bypass security and business validation.
12. Do not assume every logical domain requires its own crate or microservice.
13. Do not treat compile-time success as proof of business correctness.
14. Require explicit ownership and versioning for cross-domain and cross-product contracts.
15. Require documented exceptions for violations of established architecture boundaries.

---

## 15. Change Governance

### 15.1 New decision proposals

Every new architectural decision proposal must include:

- Decision identifier.
- Title.
- Context.
- Problem statement.
- Alternatives considered.
- Proposed decision.
- Consequences.
- Security implications.
- Data ownership implications.
- Operational implications.
- Dependencies.
- Related ADRs.
- Related remediation findings.
- Acceptance criteria.
- Decision owner.
- Approval evidence.

### 15.2 Decision changes

An approved decision must not be silently rewritten.

Changes require:

1. Identifying the affected decision.
2. Explaining the reason for change.
3. Identifying affected ADRs and supporting documents.
4. Evaluating compatibility and migration impact.
5. Reviewing security and data ownership implications.
6. Obtaining explicit owner approval.
7. Recording the new decision and supersession history.

### 15.3 ADR status preservation

This register must not automatically modify the status of source ADR documents.

Any ADR status transition requires explicit review and approval under the applicable architecture governance process.

### 15.4 Implementation gate

An architectural proposal is not implementation authorization.

Implementation affecting source code, workspace manifests, database schema, migrations, runtime configuration, or infrastructure requires its own authorization and applicable readiness checks.

---

## 16. Relationship with the Architecture Remediation Process

The Canonical Architecture Decision Register and Architecture Consistency Remediation Register serve different purposes.

| Document                                      | Responsibility                                                                            |
| --------------------------------------------- | ----------------------------------------------------------------------------------------- |
| Canonical Architecture Decision Register      | Tracks canonical architectural directions, decisions, dependencies, and approval state.   |
| Architecture Consistency Remediation Register | Tracks findings, remediation owners, acceptance criteria, evidence, and resolution state. |
| Architecture Consistency Remediation Plan     | Defines the controlled remediation process and phases.                                    |
| Individual ADRs                               | Preserve the context, rationale, alternatives, and consequences of individual decisions.  |
| Domain Responsibility Matrix                  | Describes proposed domain responsibilities and cross-domain interactions.                 |

A decision may be approved while related implementation findings remain open.

A remediation finding may be marked Verified only when its acceptance criteria and verification evidence are satisfied.

Document edits alone do not establish implementation correctness.

---

## 17. Approval and Review Checklist

Before this document can be approved, the architecture owner must review:

- [x] Ecosystem direction and scope.
- [x] Shared platform foundation boundaries.
- [x] Modular monolith and runtime topology.
- [x] Four-layer dependency rules.
- [x] Canonical domain catalog.
- [x] Domain ownership and persistence boundaries.
- [x] POS, Sales, Inventory, and SeyPay workflow.
- [ ] Refund and settlement lifecycle.
- [x] Identity and authentication ownership.
- [x] RBAC, ABAC, resource scope, and role grant rules.
- [x] Subscription entitlement separation.
- [x] Event contracts and messaging reliability.
- [x] Reporting consistency and recovery.
- [x] Technology and database baseline.
- [x] Cross-document consistency.
- [x] Open decisions and dependencies.
- [x] Approval evidence and change governance.

No checkbox should be treated as completed merely because a related document exists.

---

## 18. Approval Record

**Document Status:** Draft — Pending Owner Review

| Approval Item                                | Owner                    | Status                 |
| -------------------------------------------- | ------------------------ | ---------------------- |
| Ecosystem architectural direction            | Apolo Architecture Owner | Confirmed as direction |
| Canonical four-layer terminology             | Apolo Architecture Owner | Confirmed              |
| Canonical CoreSite architecture              | Apolo Architecture Owner | Pending Review         |
| Domain catalog harmonization                 | Apolo Architecture Owner | Pending Review         |
| Cross-domain ownership rules                 | Apolo Architecture Owner | Pending Review         |
| Identity and authorization architecture      | Apolo Architecture Owner | Pending Review         |
| Integration and financial workflow contracts | Apolo Architecture Owner | Pending Review         |
| Full document approval                       | Apolo Architecture Owner | Pending Review         |

**Approval Date:** Not yet approved
**Approved By:** Not yet recorded

---

## 19. Change History

| Version | Date       | Description                                                          |
| ------- | ---------- | -------------------------------------------------------------------- |
| 0.1     | 2026-12-31 | Initial consolidated register drafted for architecture owner review. |

---

## 20. Final Governance Statement

This document is intended to provide a single consolidated reference for the architectural direction and decision state of CoreSite within the Apolo ecosystem.

It does not replace the individual ADRs, domain ownership documentation, engineering standards, or remediation process.

The architecture must evolve through explicit, traceable, reviewed decisions.

No unresolved technical proposal becomes an approved implementation requirement merely because it appears in this register.

The objective is to maintain a unified ecosystem architecture while preserving domain ownership, security boundaries, independent product evolution, operational reliability, and long-term scalability.
