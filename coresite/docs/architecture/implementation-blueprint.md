# CoreSite Implementation Blueprint

**Document path:** `docs/architecture/implementation-blueprint.md`
**Document type:** Architecture Implementation Blueprint
**Phase:** Phase B — Architecture Definition and Implementation Preparation
**Status:** Draft — Pending Architecture Review
**Date:** 2026-12-24
**Project:** CoreSite
**Organization:** Apolo Inc.

**Related documents:**

- ADR-0001 — CoreSite System Architecture
- ADR-0002 — CoreSite Rust Technology Stack
- ADR-0003 — CoreSite Database Selection
- ADR-0004 — CoreSite Domain Boundaries
- ADR-0005 — CoreSite Integration Strategy
- ADR-0006 — CoreSite Authorization Architecture
- `docs/architecture/domain-responsibility-matrix.md`
- `docs/architecture/rust-workspace-design.md`
- `docs/architecture/dependency-rules.md`
- `docs/engineering/engineering-standards.md`
- `docs/architecture/architecture-readiness-checklist.md`

---

## 1. Document Purpose

This document defines the proposed implementation architecture and technical execution blueprint for CoreSite.

It translates the architectural direction described in ADR-0001 through ADR-0006 and the Domain Responsibility Matrix into an implementation-oriented architecture.

The blueprint establishes:

- Target system architecture.
- Application and domain boundaries.
- Clean Architecture layer responsibilities.
- Rust workspace implementation direction.
- Domain ownership and interaction rules.
- Database ownership and persistence boundaries.
- Identity and authorization integration.
- External ecosystem integration.
- Cross-domain workflow requirements.
- Security and financial integrity requirements.
- Testing and quality requirements.
- Implementation phases and readiness gates.
- Outstanding architecture decisions.

This document does not authorize implementation decisions that remain unapproved in their originating ADRs.

Any unresolved decision must retain an explicit status of `TBD`, `Proposed`, or `Pending Approval`.

## 2. Document Status and Decision Governance

### 2.1 Current Status

| Item                                | Status                                     |
| ----------------------------------- | ------------------------------------------ |
| ADR-0001 System Architecture        | Proposed                                   |
| ADR-0002 Rust Technology Stack      | Proposed                                   |
| ADR-0003 Database Selection         | Proposed                                   |
| ADR-0004 Domain Boundaries          | Proposed                                   |
| ADR-0005 Integration Strategy       | Proposed                                   |
| ADR-0006 Authorization Architecture | Proposed                                   |
| Domain Responsibility Matrix        | Draft for architecture/domain-owner review |
| Implementation Blueprint            | Draft — Pending Architecture Review        |

### 2.2 Decision Status Definitions

**Proposed**

A technical or architectural recommendation has been documented but has not received formal approval.

**TBD**

The necessary decision, technical specification, ownership, or implementation detail has not yet been established.

**Pending Approval**

A proposed decision has been documented and requires approval from the relevant architecture owner, domain owner, security reviewer, or other authorized decision-maker.

**Approved**

A decision has received explicit approval and has been recorded in its authoritative architecture document or ADR.

An implementation proposal must never be represented as approved merely because it appears in this blueprint.

### 2.3 Decision Authority

| Decision category               | Proposed accountable authority          |
| ------------------------------- | --------------------------------------- |
| System architecture             | CoreSite Architecture                   |
| Domain ownership                | Relevant domain owners and Architecture |
| Rust workspace and dependencies | Backend Architecture                    |
| Database and persistence        | Data Architecture                       |
| Authorization and identity      | Security Architecture                   |
| Financial workflows             | Relevant finance and domain owners      |
| External integrations           | Integration Architecture                |
| Production operations           | Platform/Infrastructure Architecture    |

**Status:** Proposed. Exact named individuals and formal approval workflow are TBD.

## 3. Architectural Objectives

CoreSite must provide an enterprise-grade Mall and Retail Management SaaS platform.

The architecture must prioritize:

1. Clear business-domain ownership.
2. Strict organization and resource isolation.
3. Secure authentication and authorization.
4. Reliable financial and transactional workflows.
5. Explicit database and persistence ownership.
6. Controlled cross-domain communication.
7. Maintainable Rust implementation.
8. Observable and testable application behavior.
9. Secure integration with the Apolo ecosystem.
10. Evolvability without premature distributed-system complexity.

### 3.1 Non-Goals

The initial architecture does not require:

- One microservice per business domain.
- One database server per domain.
- Kubernetes as a mandatory initial deployment platform.
- A distributed transaction coordinator.
- A mandatory message broker before asynchronous workflows require one.
- An independent Rust crate for every domain.
- An unrestricted shared repository or service layer.
- An independent authorization implementation in every domain.

These technologies or structures may be evaluated when justified by measurable requirements.

**Status:** Proposed.

## 4. Target System Architecture

### 4.1 Architectural Style

CoreSite shall initially use a Domain-Oriented Modular Monolith with Clean Architecture principles.

The initial backend is one deployable application containing clearly separated business-domain modules and supporting technical components.

The modular monolith is intended to provide:

- Independent business ownership.
- Explicit application contracts.
- Controlled dependency direction.
- Domain-specific persistence boundaries.
- Isolated testing.
- A future extraction path where justified.

A domain must not be extracted into a separate service merely because it has its own module or database tables.

Service extraction requires measurable operational, scaling, organizational, security, or deployment justification.

**Status:** Proposed — based on ADR-0001 and ADR-0004.

### 4.2 Logical Architecture

```text
                    External Clients
                           |
                           v
                 Presentation Layer
                 HTTP / API / DTOs
                           |
                           v
                  Application Layer
              Use Cases / Authorization
               Workflow Orchestration
                           |
                           v
                    Domain Layer
             Business Rules / Invariants
                           |
                           v
                Infrastructure Layer
           Persistence / External Adapters
                           |
              +------------+------------+
              |            |            |
              v            v            v
             MySQL       SeyPay       SwechAI
```

This diagram represents logical dependency responsibilities, not a final deployment topology.

The Application Layer coordinates use cases and depends on abstractions. Infrastructure implements the technical adapters required by those abstractions.

The Domain Layer must remain independent of web frameworks, database frameworks, and external transport implementations.

### 4.3 Clean Architecture Layers

The canonical layer terminology proposed for CoreSite is:

1. Domain Layer.
2. Application Layer.
3. Infrastructure Layer.
4. Presentation Layer.

This terminology is proposed to harmonize ADR-0001 and ADR-0004.

#### Domain Layer

Responsibilities:

- Entities.
- Value objects.
- Domain services.
- Domain policies.
- Business invariants.
- Domain events.
- Domain state transitions.

Restrictions:

- Must not depend on Axum.
- Must not depend on SQLx.
- Must not depend on Tokio unless a separately justified domain requirement exists.
- Must not access external services directly.
- Must not contain HTTP request or response DTOs.
- Must not contain infrastructure-specific persistence implementations.

#### Application Layer

Responsibilities:

- Use cases.
- Application services.
- Input and output ports.
- Application command handling.
- Query orchestration.
- Transaction coordination.
- Cross-domain workflow orchestration.
- Application-level authorization enforcement.
- Entitlement checks where required.
- Idempotency coordination.
- Application outcome mapping.

Restrictions:

- Must not directly expose infrastructure implementation details.
- Must not bypass domain invariants.
- Must not access another domain's private repositories.
- Must not assume that authentication or HTTP middleware alone provides sufficient authorization.

#### Infrastructure Layer

Responsibilities:

- Database adapters.
- SQLx implementations.
- External API clients.
- SeyPay integration adapters.
- SwechAI integration adapters.
- Message delivery adapters.
- Outbox and Inbox persistence.
- Cryptographic and technical services.
- Clock and identifier implementations.
- Observability adapters.

Restrictions:

- Must implement application-defined ports.
- Must not independently invent business authorization rules.
- Must not own business state transitions that belong to domain capabilities.

#### Presentation Layer

Responsibilities:

- Axum routes.
- HTTP handlers.
- Request and response DTOs.
- Transport validation.
- Authentication middleware.
- Early authorization checks.
- HTTP error mapping.
- API versioning and transport concerns.

Restrictions:

- Handlers must remain thin.
- Handlers must not directly manipulate domain persistence.
- Route-level authorization must not replace application-level enforcement.
- Client-side authorization must never be treated as a security boundary.

**Status:** Proposed — final harmonization requires approval of ADR-0001 and ADR-0004 amendments.

## 5. CoreSite Domain Architecture

### 5.1 Initial Domain Catalog

The initial architecture contains 15 business domains.

| No. | Domain        | Primary responsibility                         |
| --: | ------------- | ---------------------------------------------- |
|   1 | Organizations | Organization identity and lifecycle            |
|   2 | Malls         | Mall business identity and operations          |
|   3 | Tenants       | Tenant business identity and lifecycle         |
|   4 | Leasing       | Commercial leasing and occupancy               |
|   5 | Stores        | Store identity and operational lifecycle       |
|   6 | Catalog       | Product/service identity and descriptions      |
|   7 | Inventory     | Stock control and movements                    |
|   8 | Pricing       | Price lists, rules, and calculations           |
|   9 | POS           | Checkout and point-of-sale workflow            |
|  10 | Sales         | Authoritative retail sale records              |
|  11 | Refunds       | Refund eligibility, approval, and lifecycle    |
|  12 | Settlements   | CoreSite settlement records and reconciliation |
|  13 | Customers     | Customer profiles and classification           |
|  14 | Subscriptions | Subscription lifecycle and entitlements        |
|  15 | Reporting     | Derived read models and reporting              |

**Status:** Proposed — domain catalog is documented, but domain-owner approval remains pending.

### 5.2 Domain Ownership Rules

Every operational business record must have exactly one authoritative owning domain.

The owning domain is responsible for:

- Its business rules.
- Its operational data.
- Its state transitions.
- Its application capabilities.
- Its invariants.
- Its domain events.
- Its persistence implementation.

Other domains may consume documented capabilities or read contracts.

They must not access private repositories, internal ORM models, or undocumented persistence structures.

A shared physical database does not imply shared logical data ownership.

### 5.3 Domain Implementation Strategy

The initial implementation should use domain-oriented modules within the application workspace.

It must not create 15 separate Rust crates without an explicit dependency and maintenance justification.

The exact module and crate structure is defined separately in:

`docs/architecture/rust-workspace-design.md`

**Status:** Proposed.

### 5.4 Domain-Specific Implementation Boundaries

#### Organizations, Malls, Tenants, Leasing, Stores

- Organizations owns organization identity and type.
- Malls owns mall-specific business identity and operational configuration.
- Tenants owns tenant-specific business identity and lifecycle.
- Leasing owns the commercial agreement between permitted Mall and Tenant parties.
- Stores owns store identity and operational lifecycle.

Mall Organizations and Tenant Organizations remain independent.

Leasing establishes a commercial relationship; it does not create an organizational parent-child relationship.

Store cardinality, multi-mall operation, and exact organization/location relationships remain unresolved.

**Status:** Proposed. DRM-01 remains TBD.

#### Catalog, Pricing, Inventory

- Catalog owns product/service identity and descriptive attributes.
- Pricing owns price lists, rules, effective periods, and calculations.
- Inventory owns stock quantities, movements, reservations, and stock invariants.

Historical sales must preserve the appropriate product and price snapshots.

Tax, promotion, discount, rounding, catalog scope, and inventory policies require domain-owner decisions.

**Status:** Proposed. DRM-03, DRM-04, and DRM-05 remain open.

#### POS and Sales

- POS owns checkout sessions, carts, checkout workflow, and operational POS state.
- Sales owns authoritative sale records and their lifecycle.
- POS requests sale creation or commit through a Sales-owned application capability.
- POS must never directly write Sales persistence.

Payment ordering, sale commit point, and compensation behavior require an explicit workflow contract.

**Status:** Proposed. DRM-06 and DRM-07 remain open.

#### Refunds and Settlements

- Refunds owns refund records, eligibility, approvals, and refund lifecycle.
- Settlements owns CoreSite settlement records, settlement adjustments, and reconciliation outcomes.
- Settlements may record refund references and their financial impact.
- Settlements must not create a second authoritative refund record.
- SeyPay remains authoritative for payment execution and its payment ledger.

Partial refunds, approval rules, settlement periods, beneficiaries, and adjustment policies remain subject to approval.

**Status:** Proposed. DRM-08 and DRM-09 remain open.

#### Customers

Customers owns customer profiles and customer-domain classifications.

Customer categories do not automatically grant employee, platform, or organization authorization.

Authentication credentials, organization membership, and employee roles must remain outside the customer profile's ownership.

**Status:** Proposed. DRM-10 and DRM-11 remain open.

#### Subscriptions

Subscriptions owns subscription lifecycle and CoreSite feature entitlement state.

Authorization and subscription entitlements must be independently evaluated.

Usage allowance and SwechAI metering ownership require a separate contract.

**Status:** Proposed. DRM-12 remains open.

#### Reporting

Reporting owns derived read models and reporting projections.

Each projection must document:

- Authoritative source.
- Data provenance.
- Refresh mechanism.
- Consistency expectations.
- Acceptable staleness.
- Rebuild and replay procedures.
- Access-control requirements.

Reporting must not mutate source operational transactions.

**Status:** Proposed. DRM-13 remains open.

## 6. Cross-Domain Communication Architecture

### 6.1 Application Contracts

Cross-domain interactions must use explicit application-facing contracts.

Supported conceptual interaction types:

- Application commands.
- Application queries.
- Domain events.
- Integration events.

A contract must expose only the data and behavior required by its consumers.

It must not expose private domain entities or persistence implementation details as a general integration mechanism.

### 6.2 Dependency Direction

The provider domain owns the contract for its capabilities.

Consumers depend on the provider's published application contract, not its internal implementation.

Compile-time dependency cycles are prohibited.

The recommended POS-to-Sales direction is:

```text
POS Application
      |
      | CommitSale command
      v
Sales Application Capability
      |
      v
Sales Domain
      |
      v
Sales Persistence
```

Sales must not depend on POS internals to commit a sale.

### 6.3 Commands and Events

The architecture must distinguish:

**Command**

A request to perform an operation. A command may be rejected.

**Domain Event**

An immutable fact that a domain state transition occurred.

**Integration Event**

A separately versioned contract published for an external domain or system consumer.

Not every domain event must become an integration event.

An event must only represent a fact after the owning domain has committed the corresponding state transition.

### 6.4 Cross-Domain Transaction Boundaries

A domain-owned state transition should normally execute within its own transaction boundary.

A cross-domain workflow may be coordinated by an application service, but the workflow must not silently transfer data ownership to the orchestrator.

Cross-domain database transactions are exceptions requiring explicit review.

Saga-style coordination may be introduced when a workflow requires durable multi-step coordination and compensating behavior.

**Status:** Proposed — detailed contracts and event catalog are TBD.

## 7. Database and Persistence Architecture

### 7.1 Database Selection

The proposed primary database is:

**MySQL 8.4 LTS with InnoDB.**

The intended initial topology is one logical primary relational database deployment.

This does not require one physical database server or prohibit high availability.

MariaDB must not automatically be treated as an equivalent production-validation target. Local development and integration testing must use a compatible MySQL 8.4 environment before production database approval.

**Status:** Proposed — based on ADR-0003.

### 7.2 Database Ownership

Every operational table must have one logical owning domain.

Each domain owns its persistence implementation for its operational records.

Cross-domain reads must use:

- Documented application query contracts.
- Approved read models.
- Explicitly reviewed data access exceptions.

Cross-domain writes must use the owning domain's application capability.

### 7.3 Cross-Domain Foreign Keys

The default policy should restrict foreign keys to records within the same domain ownership boundary.

Cross-domain foreign keys may be considered as documented exceptions after reviewing:

- Domain coupling.
- Referential integrity requirements.
- Migration coordination.
- Deployment compatibility.
- Data ownership.
- Operational consequences.

A foreign key does not authorize cross-domain repository access.

**Status:** Proposed. DRM-15 remains Pending Approval.

### 7.4 Transaction Management

Database transactions must:

- Be kept short.
- Avoid external network calls while open.
- Preserve domain invariants.
- Handle concurrent writes.
- Use appropriate uniqueness constraints.
- Handle deadlocks and lock timeouts safely.
- Use controlled retries where operations are safe to retry.

Isolation levels must be evaluated per business workflow.

POS, Inventory, Refunds, and Settlements require specific concurrency and isolation testing before production approval.

### 7.5 Idempotency

Operations that may be retried must define idempotency behavior.

The implementation contract must specify:

- Idempotency key scope.
- Actor or principal binding.
- Operation binding.
- Database uniqueness enforcement.
- Concurrent duplicate handling.
- Duplicate response behavior.
- Retention requirements.
- Recovery after partial workflow failure.

The architecture must not promise exactly-once execution.

### 7.6 Migration Strategy

The following require explicit decisions:

- Migration tool.
- Migration ownership.
- Migration ordering.
- Schema version tracking.
- Expand-and-contract compatibility.
- Failed migration handling.
- Deployment sequencing.
- Forward-fix policy.
- Backup and restore requirements.

Application rollback must not be assumed to safely reverse a database migration.

**Status:** TBD — migration tooling and operational policy remain unresolved.

## 8. Identity and Authorization Architecture

### 8.1 Authentication and Authorization Separation

Authentication establishes the identity and validity of a principal.

Authorization evaluates the principal's permitted capabilities and resource scope.

The architecture must not trust unverified client-provided identity, role, organization, or permission claims.

The exact identity ownership and service-principal model remain unresolved.

**Status:** TBD — DRM-11.

### 8.2 Authorization Model

The proposed model is hybrid RBAC and ABAC with deny-by-default enforcement.

Authorization must evaluate applicable:

- Principal identity.
- Identity status.
- Active organization.
- Organization membership.
- Assigned role.
- Canonical permission.
- Resource ownership.
- Resource scope.
- Contextual attributes.
- Separation-of-duties restrictions.

An indeterminate authorization decision must never become a permit.

### 8.3 Role Catalog

The proposed standard catalog contains 36 entries:

| Category            | Entries |
| ------------------- | ------: |
| Platform            |       5 |
| Mall Management     |      10 |
| Tenant              |       7 |
| Store Operations    |      10 |
| Customer categories |       4 |
| Total               |      36 |

Customer categories are not ordinary organizational role grants.

Legacy role names `admin`, `seller`, `staff`, and `developer` must not remain as target authorization roles.

### 8.4 Permission Governance

The architecture requires:

- Stable permission identifiers.
- Canonical permission keys.
- Explicit role-permission matrix.
- Domain-owned capability requirements.
- Organization-specific role eligibility.
- Resource-scope evaluation.
- Auditable role grants and revocations.

Roles must not automatically receive every registered permission.

### 8.5 Enforcement Boundary

Presentation middleware may perform early authentication and authorization checks.

Every protected application capability must enforce its own authorization requirements before executing the protected business operation.

A UI restriction is never a security boundary.

### 8.6 Subscription Entitlement Separation

Authorization determines whether a principal may perform an operation.

Subscription entitlement determines whether an organization has access to a product capability.

When both are required, both evaluations must pass independently.

### 8.7 Authorization Persistence and Consistency

The following remain TBD:

- Role and membership persistence model.
- Permission registry implementation.
- ABAC evaluation implementation.
- Policy storage and versioning.
- Cache strategy.
- Revocation consistency.
- Token/session invalidation.
- Audit retention.
- Privileged access review.

These decisions must be resolved before production authorization approval.

**Status:** Proposed — ADR-0006 remains Proposed.

## 9. Financial and Transactional Integrity

### 9.1 Financial Ownership

CoreSite and SeyPay must retain separate financial responsibilities.

SeyPay owns payment execution and its payment ledger.

CoreSite owns retail business records, including its own settlement records and reconciliation outcomes.

CoreSite must not create a duplicate authoritative SeyPay payment ledger.

### 9.2 POS-to-Sales-to-SeyPay Workflow

The workflow must preserve distinct ownership of:

- POS checkout state.
- Sales record state.
- SeyPay payment state.
- Inventory reservation and movement state.
- CoreSite settlement state.

A timeout must not automatically be interpreted as payment failure.

An unknown payment outcome must be resolved through the approved SeyPay status-query or reconciliation contract before an unsafe retry or duplicate payment attempt.

The exact workflow, commit point, and compensation rules are TBD.

**Decision:** DRM-06 — Pending Approval.

### 9.3 Refund Workflow

Refunds owns the refund lifecycle.

Sales provides authoritative sale facts.

SeyPay performs external refund execution where applicable.

Settlements records the corresponding CoreSite settlement impact.

Partial refund limits, approval requirements, external outcome mapping, and cancellation behavior require approval.

**Decision:** DRM-08 — Pending Approval.

### 9.4 Settlement Workflow

Settlements owns:

- CoreSite settlement records.
- Settlement line and adjustment records.
- Reconciliation outcomes.
- Settlement exceptions.

Beneficiary model, settlement period, adjustment approval, and reconciliation policy remain TBD.

**Decision:** DRM-09 — Pending Approval.

### 9.5 Financial Separation of Duties

Sensitive financial operations must enforce appropriate separation between initiation, approval, execution, and reconciliation.

The exact permission matrix and role restrictions must be defined with the authorization architecture and financial domain owners.

## 10. External Ecosystem Integration

### 10.1 SeyPay

SeyPay is the external payment execution and payment ledger authority.

CoreSite interacts through explicit integration contracts.

The integration must define:

- Request authentication.
- Payment operation identifiers.
- Idempotency.
- Callback authentication.
- Payload integrity.
- Replay protection.
- Event identity.
- Out-of-order outcome handling.
- Status queries.
- Reconciliation.
- Timeout and retry behavior.

A timeout must not be interpreted as definitive payment failure.

**Status:** Proposed — exact contract TBD.

### 10.2 SwechAI

SwechAI provides AI-related capabilities through explicit integration contracts.

CoreSite remains responsible for:

- Authorization to use an AI capability.
- Subscription entitlement evaluation.
- Input validation.
- Output validation.
- Business rule enforcement.
- Audit requirements.
- Safe application of AI-generated results.

AI-generated output must be treated as untrusted input to CoreSite business workflows.

Usage metering ownership must be explicitly divided between CoreSite and SwechAI.

The source of truth for token consumption, usage records, allowances, and billing calculation remains TBD.

**Decision:** DRM-12 — Pending Approval.

### 10.3 Core Workspace and Apolo Platform

CoreSite must preserve explicit boundaries with the broader Apolo ecosystem.

CoreSite's essential mall and retail operations must not depend on the availability of optional AI or workspace services.

The exact identity, account, and organization integration contracts with Apolo Platform and Core Workspace are TBD.

## 11. Messaging and Reliable Integration

### 11.1 Synchronous Communication

Synchronous calls should be used when an immediate result is required.

They must define:

- Timeout.
- Error mapping.
- Retry policy.
- Idempotency behavior.
- Failure handling.
- Correlation identifiers.

Retries must be safe for the operation being retried.

### 11.2 Asynchronous Communication

Asynchronous messaging may be introduced for durable workflows, projections, and integrations that do not require an immediate response.

The architecture should use Outbox and Inbox patterns where their reliability requirements justify them.

### 11.3 Outbox Requirements

The Outbox lifecycle must define:

- Pending and published states.
- Claiming or lease behavior.
- Publisher crash recovery.
- Duplicate publication handling.
- Retry and backoff.
- Poison-event handling.
- Retention and cleanup.

Outbox delivery does not guarantee exactly-once processing.

### 11.4 Inbox Requirements

The Inbox implementation must define:

- Event identity.
- Consumer scope.
- Duplicate detection.
- Processing transaction boundaries.
- Failure recovery.
- Permanent failure handling.

Duplicate delivery must not create duplicate business effects.

### 11.5 Event Compatibility

Published integration events must have:

- Explicit ownership.
- Versioned schema.
- Documented producers and consumers.
- Compatibility rules.
- Data minimization.
- Retention and replay policy.

**Status:** Proposed — event catalog and delivery infrastructure remain TBD.

## 12. Rust Implementation Architecture

### 12.1 Technology Baseline

The proposed technology baseline is:

| Technology        | Responsibility                                              |
| ----------------- | ----------------------------------------------------------- |
| Rust stable       | Primary implementation language                             |
| Rust Edition 2024 | Language edition                                            |
| Axum 0.8          | HTTP framework                                              |
| Tokio             | Asynchronous runtime                                        |
| Serde             | Serialization and deserialization                           |
| SQLx              | Database access                                             |
| MySQL 8.4 LTS     | Primary relational database                                 |
| InnoDB            | Transactional storage engine                                |
| Tracing           | Structured diagnostics                                      |
| Tower             | Middleware and service abstractions where directly required |

The exact SQLx version, enabled features, and migration tooling remain TBD.

The proposed minimum supported Rust version is 1.85.0, subject to continued dependency and CI validation.

### 12.2 Workspace Structure

The initial workspace should favor a small number of crates with explicit responsibilities.

Domain modules should remain logically separated even when they reside in the same application crate.

The complete crate and module structure must be specified in:

`docs/architecture/rust-workspace-design.md`

### 12.3 Dependency Governance

The dependency direction must be inward.

The following rules are required:

- Domain must not depend on Infrastructure.
- Domain must not depend on Presentation.
- Application must not depend on concrete Infrastructure implementations.
- Presentation invokes Application capabilities.
- Infrastructure implements technical ports.
- Cross-domain communication uses published application contracts.
- Shared modules must not become repositories for unrelated business logic.

Detailed enforcement rules belong in:

`docs/architecture/dependency-rules.md`

### 12.4 Error Handling

The architecture must distinguish:

- Domain errors.
- Application errors.
- Infrastructure errors.
- Presentation/transport errors.

Infrastructure errors must be translated into appropriate application outcomes.

Internal error details, credentials, and secrets must not be exposed through public API responses.

The exact error type conventions remain TBD and must be documented in Engineering Standards.

### 12.5 Configuration

Configuration must be environment-specific and validated at application startup.

Secrets must not be committed to source control.

Required configuration must fail explicitly when absent or invalid.

The configuration structure and secret-management mechanism remain TBD.

## 13. API Architecture

### 13.1 API Design Principles

The API must:

- Expose explicit resource and capability contracts.
- Use consistent request and response structures.
- Apply server-side authentication and authorization.
- Validate input at the application boundary.
- Map errors consistently.
- Support versioning and compatibility.
- Avoid exposing internal domain persistence models.

### 13.2 API Versioning

The initial API versioning strategy remains TBD.

The architecture must define compatibility and deprecation policies before public production API approval.

### 13.3 API Security

Protected endpoints must validate the authenticated principal and relevant authorization context.

Sensitive operations require operation-specific permissions.

Rate limits, request-size limits, token/session lifecycle, and API authentication standards remain subject to security review.

## 14. Security Architecture

Security requirements include:

- Least privilege.
- Deny-by-default authorization.
- Organization isolation.
- Resource ownership checks.
- Secure role grant and revocation.
- Separation of duties.
- Privileged access controls.
- Secure external integrations.
- Auditability.
- Secret protection.
- Input validation.
- Secure error handling.
- Dependency vulnerability management.

### 14.1 Multi-Organization Isolation

Every organization-scoped operation must validate the active organization context and resource scope.

Knowledge of a resource identifier must not grant access.

Query scoping, membership validation, authorization policy, and database constraints must work together.

### 14.2 Audit Architecture

Audit records must capture relevant actor, target, organization, operation, outcome, timestamp, correlation, and policy context.

Sensitive credentials and unnecessary personal data must not be recorded.

The exact audit storage owner, schema, retention, and access policy remain TBD.

### 14.3 Security Review Gates

Protected API implementation must not be approved until identity ownership, principal validation, authorization enforcement, and resource isolation are sufficiently defined.

Financial workflows must undergo dedicated security and integrity reviews.

## 15. Observability and Operational Architecture

The application must support:

- Structured logs.
- Correlation identifiers.
- Request and operation metrics.
- Health checks.
- Readiness checks.
- Database health monitoring.
- External integration monitoring.
- Authorization failure monitoring.
- Financial reconciliation monitoring.
- Error and timeout metrics.

Performance evaluation must include:

- p50 latency.
- p95 latency.
- p99 latency.
- Requests per second.
- Database query latency.
- POS throughput.
- Concurrent user and transaction load.
- CPU and memory usage.
- Error and timeout rates.

Numerical performance SLOs remain TBD until workloads and baseline measurements are available.

## 16. Testing Architecture

Testing must cover multiple levels.

### 16.1 Unit Tests

Test:

- Domain invariants.
- Value objects.
- Domain services.
- State transitions.
- Business policies.

### 16.2 Application Tests

Test:

- Use-case orchestration.
- Authorization enforcement.
- Entitlement enforcement.
- Transaction coordination.
- Idempotency behavior.
- Cross-domain contracts.

### 16.3 Integration Tests

Test:

- MySQL 8.4 behavior.
- SQLx persistence adapters.
- Transaction boundaries.
- Unique constraints.
- Concurrency behavior.
- Outbox and Inbox lifecycle.
- External integration adapters.

### 16.4 API Tests

Test:

- Authentication.
- Authorization.
- Organization isolation.
- Resource scope.
- Validation.
- Error mapping.
- API compatibility.

### 16.5 Security Tests

Test negative and adversarial scenarios, including:

- Cross-organization access.
- Privilege escalation.
- Invalid role grants.
- Revoked membership.
- Expired authorization.
- Missing resource scope.
- Separation-of-duties violations.
- Replay and duplicate requests.
- Unauthorized financial operations.

### 16.6 Performance Tests

Performance testing must use realistic workload models.

The system must not be declared high-performance merely because it is implemented in Rust.

### 16.7 Quality Gates

The following checks are proposed baseline gates:

- Formatting.
- Compilation.
- Clippy with warnings denied.
- Unit tests.
- Integration tests.
- API and security tests.
- Dependency audit.
- Migration validation.
- Architecture dependency checks.

CI implementation and exact required commands remain TBD.

## 17. Deployment Architecture

### 17.1 Initial Deployment Model

The proposed initial deployment contains:

- One CoreSite API application.
- One logical primary MySQL database deployment.
- Environment-specific configuration.
- Structured logging and metrics.
- Health and readiness endpoints.
- Database migrations.
- Automated quality gates.

The exact production topology, availability design, and scaling model remain TBD.

### 17.2 Optional Infrastructure

The following components may be introduced when justified:

- Redis.
- Message broker.
- Object storage.
- Search infrastructure.
- Distributed tracing infrastructure.

They are not mandatory initial dependencies.

### 17.3 Backup and Disaster Recovery

The deployment design must define:

- Backup frequency.
- Retention.
- Encryption.
- Restore procedure.
- Recovery Point Objective (RPO).
- Recovery Time Objective (RTO).
- Restore testing.
- Disaster recovery ownership.

Numerical RPO and RTO targets remain TBD.

## 18. Implementation Roadmap

The following roadmap is proposed. It defines implementation order, not a claim that any phase is complete.

### Phase 0 — Architecture Governance and Baseline

Objectives:

- Review and approve ADRs.
- Approve domain ownership.
- Resolve critical architectural contradictions.
- Define implementation decision ownership.
- Establish architecture review process.
- Define initial quality gates.

Required outputs:

- Approved architecture decisions.
- Reviewed Domain Responsibility Matrix.
- Architecture implementation blueprint.
- Decision register.

**Status:** Proposed — Pending Approval.

### Phase 1 — Rust Workspace and Engineering Foundation

Objectives:

- Finalize Rust workspace structure.
- Establish crate and module boundaries.
- Implement dependency rules.
- Establish configuration and error conventions.
- Establish logging and observability baseline.
- Establish testing and CI foundation.

Required outputs:

- Rust workspace.
- Engineering standards.
- Dependency rules.
- Initial CI pipeline.
- Architecture checks.

**Status:** Proposed — depends on Phase 0 approval.

### Phase 2 — Infrastructure and Persistence Foundation

Objectives:

- Establish MySQL 8.4 integration environment.
- Finalize SQLx configuration.
- Select migration tooling.
- Establish database connection management.
- Define migration and backup procedures.
- Establish persistence adapter conventions.

Required outputs:

- Database integration tests.
- Migration baseline.
- Persistence conventions.
- Database operational documentation.

**Status:** Proposed — migration decisions TBD.

### Phase 3 — Identity and Authorization Foundation

Objectives:

- Define identity ownership.
- Implement authentication principal handling.
- Implement membership and active organization context.
- Establish canonical permission registry.
- Establish role and permission assignment.
- Implement RBAC and ABAC evaluation.
- Implement resource-scope enforcement.
- Implement audit and revocation controls.

Required outputs:

- Identity contract.
- Authorization contracts.
- Permission registry.
- Role-permission matrix.
- Authorization tests.
- Security review.

**Status:** Proposed — identity and authorization decisions must be resolved before implementation approval.

### Phase 4 — Organization and Leasing Foundation

Objectives:

- Organizations.
- Malls.
- Tenants.
- Leasing.
- Stores.

Required outputs:

- Domain models.
- Application capabilities.
- Persistence adapters.
- Domain contracts.
- Ownership and isolation tests.

**Status:** Proposed — DRM-01 and DRM-02 require approval.

### Phase 5 — Retail Foundation

Objectives:

- Catalog.
- Pricing.
- Inventory.
- Customers.

Required outputs:

- Product and service contracts.
- Pricing rules.
- Inventory movement and reservation behavior.
- Customer profile lifecycle.
- Cross-domain integration tests.

**Status:** Proposed — DRM-03, DRM-04, DRM-05, and DRM-10 require resolution.

### Phase 6 — POS and Financial Workflows

Objectives:

- POS checkout.
- Sales lifecycle.
- Refund lifecycle.
- Settlements.
- SeyPay integration.

Required outputs:

- Checkout workflow contract.
- Sale commit contract.
- Payment integration contract.
- Refund lifecycle contract.
- Settlement reconciliation contract.
- Idempotency and concurrency tests.
- Financial security review.

**Status:** Proposed — DRM-06 through DRM-09 require approval before production financial workflows.

### Phase 7 — Subscription and Ecosystem Integration

Objectives:

- Subscription lifecycle.
- Entitlement evaluation.
- SwechAI integration.
- Core Workspace integration.
- Apolo Platform integration.

Required outputs:

- Entitlement contracts.
- AI integration contracts.
- Usage accounting ownership.
- External identity and account integration contracts.

**Status:** Proposed — DRM-11 and DRM-12 and ecosystem identity decisions remain open.

### Phase 8 — Reporting and Operational Intelligence

Objectives:

- Reporting projections.
- Projection refresh and replay.
- Report authorization.
- Operational analytics.

Required outputs:

- Projection contracts.
- Freshness and provenance policies.
- Reporting tests.
- Access-control validation.

**Status:** Proposed — DRM-13 requires approval.

### Phase 9 — Production Readiness

Objectives:

- Security review.
- Performance testing.
- Backup and restore testing.
- Disaster recovery validation.
- Deployment automation.
- Monitoring and alerting.
- Operational runbooks.
- Final architecture readiness assessment.

Required outputs:

- Production readiness report.
- Security review report.
- Performance baseline.
- Restore validation.
- Deployment and incident procedures.

**Status:** Proposed — dependent on all required preceding gates.

## 19. Architecture Decision Register

The following register consolidates major unresolved decisions.

| ID    | Decision                                       | Status           | Required authority          |
| ----- | ---------------------------------------------- | ---------------- | --------------------------- |
| BP-01 | Final approval of ADR-0001 through ADR-0006    | Pending Approval | CoreSite Architecture       |
| BP-02 | Clean Architecture layer terminology           | Proposed         | CoreSite Architecture       |
| BP-03 | Rust crate and module boundaries               | TBD              | Backend Architecture        |
| BP-04 | SQLx version and features                      | TBD              | Backend Architecture        |
| BP-05 | Migration tooling and lifecycle                | TBD              | Data Architecture           |
| BP-06 | Physical schema ownership                      | Pending Approval | Data Architecture           |
| BP-07 | Identity and service-principal ownership       | TBD              | Security Architecture       |
| BP-08 | Canonical permission registry implementation   | TBD              | Security Architecture       |
| BP-09 | ABAC evaluation implementation                 | TBD              | Security Architecture       |
| BP-10 | Role and membership persistence                | TBD              | Security Architecture       |
| BP-11 | Authorization cache and revocation consistency | TBD              | Security Architecture       |
| BP-12 | POS–Sales–SeyPay commit ordering               | Pending Approval | POS, Sales, Integration     |
| BP-13 | Refund and settlement workflow policies        | Pending Approval | Finance and Domain Owners   |
| BP-14 | SwechAI usage accounting ownership             | Pending Approval | Subscriptions and SwechAI   |
| BP-15 | Event catalog and schema versioning            | TBD              | Integration Architecture    |
| BP-16 | Outbox and Inbox operational lifecycle         | TBD              | Integration Architecture    |
| BP-17 | API versioning and compatibility               | TBD              | API Architecture            |
| BP-18 | Production deployment topology                 | TBD              | Platform Architecture       |
| BP-19 | Backup, RPO, RTO, and retention                | TBD              | Platform/Data Architecture  |
| BP-20 | Numerical performance SLOs                     | TBD              | Architecture and Operations |
| BP-21 | Audit storage ownership and retention          | TBD              | Security Architecture       |
| BP-22 | CI and architecture quality-gate enforcement   | TBD              | Engineering                 |

## 20. Implementation Readiness Requirements

Implementation must be governed by explicit readiness gates.

### 20.1 Architecture Readiness

Before implementation of a domain:

- Its responsibility is documented.
- Its accountable owner is identified.
- Its operational records have authoritative ownership.
- Its state transitions have an identified owner.
- Its application capabilities are documented.
- Its dependencies are reviewed.
- Its persistence boundary is documented.

### 20.2 Security Readiness

Before protected capabilities are approved:

- Principal identity is trusted and validated.
- Active organization context is explicit.
- Membership and role eligibility are validated.
- Required permissions are registered.
- Resource ownership and scope are checked.
- Deny-by-default behavior is tested.
- Audit requirements are satisfied.

### 20.3 Financial Readiness

Before production financial operations:

- Financial record ownership is explicit.
- Payment and sale states are distinct.
- Idempotency behavior is documented.
- Timeout and unknown outcome handling is defined.
- Reconciliation is documented.
- Separation of duties is enforced.
- Concurrency behavior is tested.

### 20.4 Database Readiness

Before production database operations:

- MySQL compatibility is validated.
- Schema ownership is documented.
- Migration procedures are tested.
- Transaction boundaries are reviewed.
- Backup and restore procedures are tested.
- Data isolation is validated.

### 20.5 Production Readiness

Before production release:

- CI quality gates pass.
- Security review is complete.
- Performance targets are measured and accepted.
- Monitoring and alerting are operational.
- Backup restoration is verified.
- Operational runbooks exist.
- Disaster recovery requirements are approved.

The detailed checklist is maintained in:

`docs/architecture/architecture-readiness-checklist.md`

## 21. Known Risks

| Risk                                  | Impact                               | Required mitigation                   |
| ------------------------------------- | ------------------------------------ | ------------------------------------- |
| Unclear domain ownership              | Duplicate sources of truth           | Domain-owner review                   |
| Circular dependencies                 | Architecture degradation             | Dependency rules and automated checks |
| Incomplete identity model             | Cross-organization access risk       | Identity architecture approval        |
| Weak authorization consistency        | Stale or excessive access            | Revocation and cache policy           |
| Incorrect payment retry behavior      | Duplicate financial effects          | Idempotency and reconciliation        |
| Unclear sale commit point             | Inconsistent checkout and sale state | POS/Sales/SeyPay contract             |
| Unclear settlement ownership          | Financial inconsistency              | Financial ownership review            |
| Incomplete usage accounting           | Incorrect feature limits or billing  | SwechAI ownership contract            |
| Uncontrolled cross-domain persistence | Data integrity and coupling risk     | Schema ownership governance           |
| Premature microservices               | Operational complexity               | Modular monolith baseline             |
| Untested migrations                   | Deployment and data-loss risk        | Migration and restore validation      |
| Missing security test coverage        | Undetected access-control failures   | Adversarial authorization tests       |

## 22. Change Management

Any material architecture change must:

1. Identify the affected domain and ADR.
2. Explain the reason for the proposed change.
3. Assess dependency and data ownership impact.
4. Assess security and financial impact.
5. Assess migration and operational impact.
6. Identify affected contracts and consumers.
7. Obtain the required approval.
8. Update the authoritative ADR and supporting documents.
9. Record the decision and change history.

The Domain Responsibility Matrix must not silently override an approved ADR.

Material ownership changes require review of ADR-0004 and affected decisions.

## 23. Acceptance Criteria

This blueprint may be accepted when:

- [ ] ADR-0001 through ADR-0006 have undergone architecture review.
- [ ] Architecture-layer terminology is consistent.
- [ ] The 15-domain catalog is approved.
- [ ] Domain ownership is reviewed by accountable domain owners.
- [ ] Cross-domain dependency rules are approved.
- [ ] Rust workspace design is documented.
- [ ] Dependency rules are documented.
- [ ] Engineering standards are documented.
- [ ] Identity and authorization boundaries are established.
- [ ] Database and migration decisions are sufficiently resolved.
- [ ] Financial workflow ownership is approved.
- [ ] External integration boundaries are documented.
- [ ] Testing and quality gates are defined.
- [ ] Implementation phases and readiness gates are approved.
- [ ] Outstanding decisions have accountable owners and target milestones.

## 24. References

- ADR-0001 — CoreSite System Architecture.
- ADR-0002 — CoreSite Rust Technology Stack.
- ADR-0003 — CoreSite Database Selection.
- ADR-0004 — CoreSite Domain Boundaries.
- ADR-0005 — CoreSite Integration Strategy.
- ADR-0006 — CoreSite Authorization Architecture.
- `docs/architecture/domain-responsibility-matrix.md`.

## 25. Change History

| Date       | Change                                                                                                                      |
| ---------- | --------------------------------------------------------------------------------------------------------------------------- |
| 2026-12-24 | Initial Phase B Implementation Blueprint draft created from ADR-0001 through ADR-0006 and the Domain Responsibility Matrix. |
| TBD        | Architecture review and approval.                                                                                           |
| TBD        | Subsequent revisions and implementation decisions.                                                                          |

---

**End of Document**

**Current document status:** Draft — Pending Architecture Review.
**Implementation authorization:** Not granted by this document alone.
