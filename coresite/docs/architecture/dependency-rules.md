# CoreSite Dependency Rules

**Document:** `docs/architecture/dependency-rules.md`  
**Status:** Draft — Pending Approval  
**Phase:** Phase B — Architecture Definition  
**Date:** 2026-12-24

**Related Documents:**
- `docs/architecture/implementation-blueprint.md`
- `docs/architecture/rust-workspace-design.md`
- `docs/architecture/domain-responsibility-matrix.md`
- `docs/engineering/engineering-standards.md`
- ADR-0001 — System Architecture
- ADR-0002 — Rust Technology Stack
- ADR-0004 — Domain Boundaries
- ADR-0006 — Authorization Architecture

---

## 1. Purpose

Dokumen ini menetapkan aturan dependency yang wajib menjadi acuan ketika mengembangkan CoreSite.

Tujuannya:

1. Menjaga dependency tetap mengikuti Clean Architecture.
2. Mencegah domain saling mengakses implementasi internal.
3. Menjaga kepemilikan business logic dan persistence.
4. Mencegah Infrastructure Layer menjadi jalur bypass terhadap Application Layer.
5. Mencegah circular dependency.
6. Menetapkan mekanisme pemeriksaan dependency melalui code review, automated tests, dan CI.
7. Menyediakan proses pengecualian yang terdokumentasi dan dapat diaudit.

Dokumen ini berlaku untuk seluruh source code CoreSite, termasuk aplikasi API, domain modules, infrastructure adapters, integration adapters, dan future crates.

## 2. Rule Status

| Status | Meaning |
|---|---|
| Proposed | Aturan yang direkomendasikan dan belum disetujui. |
| TBD | Implementasi atau mekanisme teknis belum ditentukan. |
| Pending Approval | Menunggu persetujuan formal. |
| Approved | Telah disetujui melalui governance. |

Seluruh aturan dalam dokumen ini berstatus **Proposed — Pending Approval**, kecuali jika dinyatakan lain.

## 3. Architectural Dependency Model

### 3.1 Logical layers

CoreSite menggunakan empat logical layers:

1. Domain Layer
2. Application Layer
3. Infrastructure Layer
4. Presentation Layer

**Proposed dependency model:**

```text
                  Bootstrap
                     |
          +----------+----------+
          |          |          |
          v          v          v
      Presentation  Application Infrastructure
          |          |          |
          |          v          |
          |        Domain       |
          |          ^          |
          +----------+----------+
                     |
              Composition Root
```

Diagram ini menunjukkan hubungan konseptual, bukan izin bagi semua layer untuk saling mengakses implementasi.

### 3.2 Dependency direction

| Source | Target | Rule |
|---|---|---|
| Domain | Domain internal sendiri | Allowed |
| Domain | Application | Forbidden |
| Domain | Infrastructure | Forbidden |
| Domain | Presentation | Forbidden |
| Application | Domain internal sendiri | Allowed |
| Application | Application contracts | Allowed |
| Application | Infrastructure | Forbidden |
| Application | Presentation | Forbidden |
| Infrastructure | Application ports | Allowed |
| Infrastructure | Domain types | Allowed when required |
| Infrastructure | Presentation | Forbidden |
| Presentation | Application capabilities | Allowed |
| Presentation | Domain internals | Forbidden |
| Presentation | Infrastructure implementation | Forbidden |
| Bootstrap | Layer composition | Allowed |

**Core rule:** Dependencies point inward toward business policy. Concrete infrastructure implementations are assembled by the composition root.

## 4. Domain Dependency Rules

### DR-001 — Domain Isolation

**Proposed:** Each domain owns its internal business logic and domain model.

A domain must not import another domain's private implementation.

Forbidden examples:

- Accessing another domain's private repository.
- Importing another domain's SQLx model.
- Calling another domain's infrastructure adapter.
- Modifying another domain's tables directly.
- Importing another domain's private aggregate or entity implementation.

Allowed interaction must use an explicit provider-owned application capability or approved contract.

### DR-002 — Provider-Owned Application Contracts

**Proposed:** The domain providing a business capability owns the contract through which other domains consume it.

Conceptual structure:

```text
domains/
├── pos/
│   └── application/
│       └── ...
│
└── sales/
    └── application/
        ├── contracts/
        │   └── commit_sale.rs
        └── handlers/
```

The POS application may depend on an explicitly exposed Sales capability.

Conceptual interaction:

```text
POS Application
      |
      v
Sales Application Contract
      |
      v
Sales Application Handler
      |
      v
Sales Domain
```

The contract must not expose:

- Private repository implementations.
- SQLx rows or database-specific structures.
- Private persistence models.
- Internal connection pools.
- Infrastructure implementation details.

The contract should expose application-level input, output, and error semantics.

### DR-003 — No Direct Cross-Domain Persistence

**Proposed:** A domain must never read or write another domain's private persistence through direct database access.

Forbidden:

```text
POS Repository
      |
      v
Direct SQL query
      |
      v
Sales tables
```

Allowed:

```text
POS Application
      |
      v
Sales Application Capability
      |
      v
Sales-owned persistence adapter
```

A shared physical database does not mean shared persistence ownership.

### DR-004 — No Circular Domain Dependencies

**Proposed:** Domain application contracts must not create circular compile-time dependencies.

Forbidden:

```text
POS Application ------> Sales Application
       ^                       |
       |                       v
       +-----------------------+
```

If two domains appear to require circular dependencies:

1. Reassess the ownership of the capability.
2. Identify which domain is the authoritative provider.
3. Split the workflow into explicit commands and events where appropriate.
4. Introduce a documented orchestration capability if required.
5. Revisit the domain boundary if the coupling is fundamental.

Do not solve circular dependencies by placing business logic in `shared/`.

### DR-005 — No Cross-Domain Entity Sharing

**Proposed:** A consuming domain must not take ownership of another domain's entity.

Use stable references and application contracts instead.

For example:

- Sales may store a reference to a Customer identifier.
- Refunds may reference a Sale identifier.
- Settlements may reference a Refund identifier.
- POS may reference a Pricing result.

The referenced domain remains the owner of its entity and lifecycle.

Exact identifier types and cross-domain reference constraints are **TBD**.

## 5. Clean Architecture Rules

### DR-006 — Domain Layer Independence

The Domain Layer must not depend on:

- Axum.
- Tokio.
- SQLx.
- HTTP request or response types.
- Database row types.
- External API clients.
- Environment configuration.
- Infrastructure-specific logging or telemetry implementations.

Domain code should remain testable without starting the API server or connecting to MySQL.

### DR-007 — Application Layer Orchestration

The Application Layer owns use-case execution.

It may:

- Coordinate domain operations.
- Define application ports.
- Enforce authorization at protected capability boundaries.
- Coordinate transaction boundaries.
- Invoke provider-owned contracts.
- Translate domain outcomes into application-level outcomes.

It must not:

- Implement HTTP routing.
- Contain database-specific SQL.
- Instantiate external HTTP clients directly.
- Own another domain's business invariants.
- Bypass authorization because a call originated internally.

### DR-008 — Infrastructure Adapter Isolation

Infrastructure implements ports and adapters.

It may depend on:

- SQLx.
- MySQL drivers.
- External API clients.
- Messaging implementations.
- Telemetry implementations.
- Application port definitions.
- Required domain types.

It must not become the owner of business policy.

Infrastructure must not expose its implementation as a dependency for unrelated domains.

### DR-009 — Presentation Layer Isolation

Presentation handles external input and output.

HTTP handlers must:

- Parse and validate transport input.
- Establish the appropriate request context.
- Invoke application capabilities.
- Map application outcomes to HTTP responses.

HTTP handlers must not:

- Execute SQL directly.
- Access private repositories.
- Contain authoritative business calculations.
- Change domain state outside application capabilities.
- Make authorization decisions solely from client-supplied values.

Middleware may perform early authentication and authorization checks, but protected application capabilities must enforce the relevant authorization requirements.

## 6. Persistence Dependency Rules

### DR-010 — Repository Ownership

**Proposed:** A repository implementation belongs to the domain whose operational records it manages.

Conceptual example:

```text
Sales
  └── Infrastructure
      └── Persistence
          └── SalesRepository
```

A POS operation must not import `SalesRepository`.

The POS application uses the Sales application contract instead.

### DR-011 — SQLx Boundary

SQLx types must remain in Infrastructure.

Forbidden outside Infrastructure:

- `sqlx::Pool`
- `sqlx::Transaction`
- `sqlx::query!`
- `sqlx::query_as!`
- SQLx row structures.
- Database-specific error types.

Application code may define a transaction port or another abstraction if required, but the concrete SQLx implementation must remain in Infrastructure.

The exact transaction-port design is **TBD**.

### DR-012 — Database Schema Ownership

**Proposed:** Each operational table has one owning domain.

Rules:

1. One table must have one authoritative owner.
2. Other domains must use approved application capabilities or read contracts.
3. Cross-domain writes through direct SQL are forbidden.
4. Reporting projections must not become operational source records.
5. Cross-domain foreign keys require documented exceptions and approval.

Physical schema naming and migration organization remain **TBD**.

### DR-013 — Transaction Boundaries

**Proposed default:** Transactions are coordinated within the owning domain's application operation.

Cross-domain atomic transactions are exceptions and require documented justification.

External network requests must not be performed while a database transaction is held open.

Workflow-specific isolation levels, locking, retries, and compensation behavior remain **TBD**.

## 7. Presentation and API Rules

### DR-014 — Transport Independence

Domain and Application code must not depend on HTTP-specific concepts.

Examples of forbidden dependencies outside Presentation:

- `axum::extract::State`
- `axum::Json`
- `axum::http::StatusCode`
- HTTP request or response objects.

Application contracts should remain usable independently of the HTTP transport.

### DR-015 — DTO Mapping

HTTP request and response DTOs belong to Presentation.

Do not use HTTP DTOs as domain entities or persistence models.

The mapping flow is:

```text
HTTP Request
     |
     v
Presentation Request DTO
     |
     v
Application Input
     |
     v
Domain Operation
     |
     v
Application Output
     |
     v
Presentation Response DTO
     |
     v
HTTP Response
```

### DR-016 — Authentication Context

Authentication middleware may establish a validated principal context.

Application capabilities must not automatically trust an internal call simply because it originated from another module.

Authorization context must carry the relevant validated information, such as:

- Principal identity.
- Active organization context.
- Membership context.
- Resource scope.
- Relevant authorization evidence.
- Correlation identifier.

The exact context type and propagation mechanism are **TBD**, subject to ADR-0006.

## 8. Authorization and Subscription Rules

### DR-017 — Centralized Authorization Policy

**Proposed:** Authorization policy is centrally governed.

Domains may declare the permissions required by their capabilities, but they must not create independent authorization systems that bypass the canonical permission registry.

Rules:

- Deny by default.
- No global permission bypass.
- No automatic grant of every permission.
- No trust based solely on a role name supplied by a client.
- Sensitive operations require operation-specific authorization.
- Resource scope and organization context must be validated.

### DR-018 — Role and Domain Separation

The 36-role catalog is not a substitute for domain ownership.

Domains must not:

- Hardcode legacy roles as authorization policy.
- Introduce `admin`, `seller`, `staff`, or `developer` as target-model roles.
- Grant access based on subscription status alone.
- Assume that a user with a particular role can access every resource.

### DR-019 — Subscription Entitlement Separation

Subscription entitlements and authorization permissions are separate concerns.

A capability may require both:

```text
Authenticated Principal
          |
          v
Authorization Check
          |
          v
Subscription Entitlement Check
          |
          v
Business Operation
```

Passing one check does not imply passing the other.

The exact evaluation order and failure semantics are **TBD**.

## 9. External Integration Rules

### DR-020 — Integration Adapter Boundary

External integrations must be accessed through explicit contracts and infrastructure adapters.

Examples:

```text
infrastructure/
└── integrations/
    ├── seypay/
    ├── swechai/
    ├── core_workspace/
    └── apolo_platform/
```

Domain code must not directly instantiate or call an external API client.

### DR-021 — SeyPay Financial Boundary

CoreSite must not implement its own representation of SeyPay's payment ledger as an alternative source of truth.

Rules:

- SeyPay owns payment execution.
- SeyPay owns its payment ledger.
- CoreSite owns its retail business records.
- CoreSite owns its own settlement records.
- Reconciliation uses explicit identifiers and contracts.

Payment timeout, unknown status, duplicate callback, and retry behavior must be handled through documented integration workflows.

### DR-022 — SwechAI Boundary

SwechAI output must not bypass CoreSite application validation, authorization, or business invariants.

CoreSite must remain operational for essential mall and retail workflows when SwechAI is unavailable.

AI usage accounting ownership is **TBD**.

### DR-023 — Command and Event Separation

Commands, Domain Events, and Integration Events are distinct concepts.

- Command: requests an operation.
- Domain Event: records a meaningful fact within a domain.
- Integration Event: communicates an approved fact across an integration boundary.

Not every Domain Event must become an Integration Event.

Event delivery, duplicate handling, ordering, Outbox, and Inbox lifecycle are **TBD** at implementation-detail level.

The system must not claim exactly-once event delivery without a verified technical guarantee.

## 10. Shared Code Rules

### DR-024 — Shared Module Restrictions

Shared code must remain small and technically focused.

Potentially acceptable:

- Stable identifier primitives.
- Time abstractions.
- Small technical utilities.
- Carefully governed error primitives.

Not acceptable:

- Generic business entities.
- Cross-domain business services.
- Domain-specific authorization policy hidden in utilities.
- Generic repositories accessing multiple domains.
- A universal service layer that coordinates every domain without explicit ownership.

### DR-025 — No God Modules or God Crates

Do not introduce modules or crates that accumulate unrelated responsibilities.

Names such as `common`, `core`, `utils`, and `manager` require clear scope and ownership.

A module's existence must be justified by a coherent responsibility.

## 11. Cargo Workspace and Crate Rules

### DR-026 — Initial Workspace Membership

**Proposed:** Initially, the workspace contains:

```text
apps/coresite-api
```

The 15 business domains remain modules inside this application crate.

### DR-027 — Evidence-Based Crate Extraction

A new crate requires documented justification, such as:

- Independent dependency isolation.
- Stable reusable API.
- Multiple genuine consumers.
- Independent testing or release lifecycle.
- Reduced coupling.
- Meaningful compilation boundary.

Moving a directory into `crates/` is not, by itself, an architectural improvement.

### DR-028 — Workspace Dependency Governance

Workspace dependencies should be centrally declared where practical.

Rules:

- Avoid duplicate versions without justification.
- Do not enable unnecessary features.
- Avoid direct dependencies that are not used.
- Do not depend on transitive dependencies without declaring them directly.
- Review security advisories and dependency updates.
- Keep `Cargo.lock` under version control for the application workspace.

Exact dependency auditing tools and CI policy are **TBD**.

## 12. Error and Observability Dependency Rules

### DR-029 — Error Boundary

Each layer should expose errors appropriate to its responsibility.

- Domain errors describe business rule failures.
- Application errors describe use-case outcomes and orchestration failures.
- Infrastructure errors describe adapter and technical failures.
- Presentation errors map application outcomes to transport responses.

Infrastructure errors must not leak directly into HTTP responses.

A universal error type must not erase distinctions necessary for security, retries, or observability.

The exact error libraries and type conventions are **TBD**.

### DR-030 — Observability Boundary

Logging and tracing implementations belong to the technical infrastructure boundary.

Business operations may emit structured diagnostic information through approved abstractions, but domain rules must not depend on a concrete telemetry backend.

Sensitive information, credentials, tokens, and payment secrets must not be logged.

Exact tracing conventions are defined in `engineering-standards.md`.

## 13. Forbidden Dependency Patterns

The following patterns are prohibited under the proposed architecture.

| ID | Forbidden pattern | Reason |
|---|---|---|
| FD-01 | Domain imports SQLx | Infrastructure leakage |
| FD-02 | Domain imports Axum | Transport coupling |
| FD-03 | Domain imports Tokio for ordinary business logic | Runtime coupling |
| FD-04 | Domain accesses another domain's repository | Persistence ownership violation |
| FD-05 | Domain writes another domain's tables | Source-of-truth violation |
| FD-06 | HTTP handler executes SQL | Application bypass |
| FD-07 | Application instantiates external API clients | Adapter boundary violation |
| FD-08 | Circular domain dependencies | Architectural instability |
| FD-09 | Shared module contains domain-specific rules | Ownership ambiguity |
| FD-10 | Subscription grants authorization | Security model violation |
| FD-11 | Internal call bypasses authorization | Trust-boundary violation |
| FD-12 | Reporting modifies operational records | Source-of-truth violation |
| FD-13 | POS implements Sales persistence | Domain ownership violation |
| FD-14 | CoreSite treats its records as SeyPay ledger | Financial ownership violation |
| FD-15 | AI output directly changes protected business state | Business-rule bypass |

## 14. Automated Dependency Enforcement

### 14.1 Enforcement objective

Dependency rules must be verified automatically wherever practical.

Code review alone is insufficient for preventing repeated dependency violations.

### 14.2 Proposed enforcement layers

| Enforcement | Purpose | Status |
|---|---|---|
| Rust module visibility | Restrict access to internal modules | Proposed |
| Cargo dependency graph | Review crate-level dependencies | Proposed |
| Static source checks | Detect forbidden imports and patterns | Proposed |
| Architecture tests | Verify module dependency boundaries | Proposed |
| Clippy | Detect common Rust quality issues | Existing baseline; policy expansion TBD |
| CI pipeline | Block changes violating approved rules | TBD |
| Code review checklist | Review intentional cross-domain interactions | Proposed |

### 14.3 Initial architecture checks

The initial automated checks should verify:

- Domain modules do not import SQLx.
- Domain modules do not import Axum.
- Domain modules do not import Infrastructure.
- Application modules do not import Infrastructure implementations.
- Presentation handlers do not execute direct SQL.
- Cross-domain access does not target private persistence.
- No circular domain application dependency exists.
- Shared modules do not accumulate business entities and policies.

The exact implementation mechanism is **TBD**. Possible approaches include Rust integration tests, source analysis, dependency graph inspection, and carefully scoped lint checks.

Do not assume a source-text grep is sufficient to prove architectural compliance.

### 14.4 CI failure policy

**Proposed:** A confirmed violation of an approved dependency rule fails the relevant CI quality gate.

Exceptions must not be silently ignored.

CI implementation and enforcement rollout are **Pending Approval**.

## 15. Dependency Exception Process

Exceptions are permitted only through an explicit architecture review.

Every exception must document:

1. Exception identifier.
2. Source module or domain.
3. Target module or domain.
4. Reason the normal rule cannot be followed.
5. Business and technical impact.
6. Security and data ownership implications.
7. Alternative approaches considered.
8. Compensating controls.
9. Responsible owner.
10. Approval authority.
11. Review date.
12. Expiration or removal criteria.

An exception must be narrowly scoped.

An exception for one workflow does not authorize unrestricted access for the entire domain.

**Proposed:** No exception may bypass security, organization isolation, financial ownership, or authorization requirements without explicit security and architecture approval.

## 16. Code Review Checklist

Every pull request that introduces or changes dependencies should be reviewed against this checklist.

### Layer boundaries

- [ ] Domain code does not depend on Infrastructure.
- [ ] Domain code does not depend on Presentation.
- [ ] Application code does not depend on concrete infrastructure adapters.
- [ ] Presentation handlers invoke application capabilities.
- [ ] Infrastructure implements inner-layer ports.

### Domain boundaries

- [ ] Cross-domain access uses provider-owned contracts.
- [ ] No private repository is imported across domains.
- [ ] No cross-domain direct database writes exist.
- [ ] No circular dependencies are introduced.
- [ ] Business rules remain with the owning domain.

### Security and finance

- [ ] Protected application capabilities enforce authorization.
- [ ] Organization and resource scope are validated.
- [ ] Subscription entitlement is separate from authorization.
- [ ] SeyPay ledger ownership remains separate.
- [ ] Financial workflows have explicit failure and retry semantics.

### Maintainability

- [ ] New shared code has a clearly justified responsibility.
- [ ] New crate extraction has documented evidence.
- [ ] Dependency features are necessary.
- [ ] Tests cover the introduced dependency boundary.
- [ ] Any exception has formal documentation.

## 17. Decision Register

| ID | Decision | Status |
|---|---|---|
| DEP-001 | Four-layer dependency model | Proposed — Pending Approval |
| DEP-002 | Domain isolation rules | Proposed — Pending Approval |
| DEP-003 | Provider-owned application contracts | Proposed — Pending Approval |
| DEP-004 | No direct cross-domain persistence | Proposed — Pending Approval |
| DEP-005 | No circular domain dependencies | Proposed — Pending Approval |
| DEP-006 | SQLx restricted to Infrastructure | Proposed — Pending Approval |
| DEP-007 | Presentation Layer terminology | Confirmed by owner |
| DEP-008 | Shared module restrictions | Proposed |
| DEP-009 | Initial single application crate | Proposed — Pending Approval |
| DEP-010 | Crate extraction criteria | Proposed |
| DEP-011 | Architecture test implementation | TBD |
| DEP-012 | CI enforcement mechanism | TBD |
| DEP-013 | Transaction port design | TBD |
| DEP-014 | Cross-domain contract versioning | TBD |
| DEP-015 | Exception approval authority | TBD |
| DEP-016 | Error type conventions | TBD |
| DEP-017 | Dependency auditing policy | TBD |

## 18. Acceptance Criteria

This document is ready for formal approval when:

- [ ] All four architecture layers have approved dependency directions.
- [ ] Domain boundaries are consistent with ADR-0004.
- [ ] All 15 domains have reviewed their cross-domain interaction requirements.
- [ ] Provider-owned contract conventions are approved.
- [ ] Persistence ownership rules are approved.
- [ ] SQLx and Axum boundaries are reflected in the implementation.
- [ ] Authorization requirements align with ADR-0006.
- [ ] SeyPay and SwechAI integration boundaries are documented.
- [ ] Architecture tests or equivalent enforcement are implemented and verified.
- [ ] CI enforcement policy is documented.
- [ ] Exception governance has an assigned approval authority.
- [ ] The rules are consistent with `rust-workspace-design.md` and `implementation-blueprint.md`.

Until the acceptance criteria are satisfied, this document remains **Draft — Pending Approval**.

## 19. Change History

| Date | Change |
|---|---|
| 2026-12-24 | Initial Phase B dependency rules draft. |

---

**Final status:** Draft — Pending Approval.  
**Implementation authorization:** This document does not independently authorize implementation or override an unapproved ADR.