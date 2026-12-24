# ADR-0004: CoreSite Domain Boundaries

## 1. Document Metadata

| Field | Value |
|---|---|
| ADR ID | ADR-0004 |
| Title | CoreSite Domain Boundaries |
| Status | Proposed |
| Decision Date | 2026-12-24 |
| Decision Owner | CoreSite Architecture |
| Scope | CoreSite Domain Architecture |
| Related ADRs | ADR-0001, ADR-0002, ADR-0003 |

## 2. Context

CoreSite is an enterprise Mall and Retail Management SaaS platform.

The platform contains multiple business capabilities with different responsibilities, data ownership requirements, business rules, and operational workflows.

Without explicit domain boundaries, the codebase may develop tightly coupled modules, shared business logic, unauthorized data access, and dependencies that make future maintenance and architectural evolution difficult.

CoreSite therefore requires formally documented domain boundaries.

This decision establishes the initial domain ownership model for the Domain-Oriented Modular Monolith defined in ADR-0001.

## 3. Decision Drivers

The domain architecture must:

- Establish clear business responsibility for every domain.
- Enforce domain-owned business rules.
- Maintain independent domain persistence responsibilities.
- Prevent unauthorized cross-domain access.
- Support explicit application interfaces and integration contracts.
- Minimize unnecessary coupling.
- Support testability and maintainability.
- Allow future domain extraction when justified by measurable requirements.
- Preserve consistency with ADR-0001, ADR-0002, and ADR-0003.

## 4. Architectural Decision

### 4.1 Domain-Oriented Modular Monolith

CoreSite shall implement a Domain-Oriented Modular Monolith.

Each domain must have:

- Explicit business responsibilities.
- Its own logical data model.
- Domain-specific business rules.
- Application capabilities.
- Defined persistence ownership.
- Explicit integration contracts.

Domains must remain logically isolated even when deployed within the same application and database infrastructure.

Domain boundaries must not be determined solely by folder structure or programming-language module visibility.

### 4.2 Initial Domain Catalog

The initial CoreSite domain catalog consists of:

| Domain | Primary Responsibility |
|---|---|
| Organizations | Organization identity, organizational profiles, and organizational lifecycle |
| Malls | Mall identity, configuration, and mall operational context |
| Tenants | Tenant organization profiles and tenant lifecycle |
| Leasing | Leasing agreements, occupancy relationships, and lease lifecycle |
| Stores | Store identity, operational configuration, and store lifecycle |
| Catalog | Product and service catalog management |
| Inventory | Stock records, stock movements, and inventory availability |
| Pricing | Price lists, pricing rules, and price calculations |
| POS | Point-of-sale operations and checkout workflows |
| Sales | Sales records and sales lifecycle |
| Refunds | Refund requests, approval rules, and refund lifecycle |
| Settlements | Retail business settlement records and settlement workflows |
| Customers | Customer profiles and customer-related business records |
| Subscriptions | Subscription plans, entitlements, and subscription lifecycle |
| Reporting | Analytical read models, reporting queries, and derived datasets |

This catalog establishes the initial domain ownership baseline.

Domain responsibilities may be refined through subsequent architecture decisions without silently transferring ownership between domains.

### 4.3 Domain Responsibility

Each domain must own the business capabilities and rules associated with its responsibility.

A domain must not become a general-purpose location for unrelated business logic.

Business rules must be implemented in the domain that owns the relevant business capability.

Application workflows may coordinate multiple domains through their documented application interfaces.

### 4.4 Domain Independence

Domains must maintain logical independence.

A domain must not:

- Directly modify another domain's internal data.
- Depend on another domain's internal repository implementation.
- Reuse another domain's internal business entities as its own persistence model.
- Bypass another domain's business rules.
- Introduce undocumented dependencies on another domain's database structures.

Shared technical infrastructure may be provided through explicitly governed shared crates.

Shared infrastructure must not become a mechanism for sharing domain-specific business logic.

## 5. Domain Internal Structure

### 5.1 Internal Layers

Each domain should follow Clean Architecture principles.

The initial logical structure should distinguish:

- Domain: business entities, value objects, domain rules, and domain services.
- Application: use cases, application services, commands, queries, and ports.
- Infrastructure: persistence adapters, external integrations, and technical implementations.
- Presentation: transport-facing handlers and request/response mapping where applicable.

The exact physical module structure may vary according to domain complexity.

### 5.2 Dependency Direction

Dependencies must follow the established Clean Architecture direction.

- Domain logic must not depend on infrastructure implementations.
- Application capabilities may depend on domain logic and declared ports.
- Infrastructure implements application-defined ports.
- Presentation invokes application capabilities.
- Cross-domain dependencies must use explicitly declared contracts.

Dependency inversion must be enforced through code review and automated architectural tests where practical.

## 6. Cross-Domain Communication

### 6.1 Application Interfaces

Synchronous cross-domain communication must use explicit application interfaces.

A consuming domain may depend on a published application capability of another domain.

It must not call the other domain's internal repository or bypass its business rules.

### 6.2 Domain Events

Domains may publish events to communicate meaningful business state changes.

Events must:

- Have an explicitly defined owner.
- Represent documented business facts.
- Use versioned contracts.
- Define event identity and relevant correlation information.
- Avoid exposing internal implementation details.
- Define delivery and failure-handling expectations.

Events must not be used as an excuse to avoid defining clear domain ownership.

### 6.3 Integration Contracts

Cross-domain contracts must document:

- Contract ownership.
- Input and output structures.
- Validation responsibilities.
- Error semantics.
- Compatibility expectations.
- Versioning strategy.
- Security and authorization requirements where applicable.

Breaking contract changes require explicit compatibility and migration planning.

## 7. Data and Persistence Boundaries

### 7.1 Domain Data Ownership

Each domain owns its logical data model and persistence responsibilities.

This decision follows the database ownership principles established in ADR-0003.

### 7.2 Repository Ownership

Repositories must belong to their owning domain.

A domain must not access another domain's repository directly.

Cross-domain data access must use approved application interfaces, documented contracts, or controlled read models.

### 7.3 Database Schema Ownership

Every operational table must have one documented owning domain.

Physical database sharing does not grant unrestricted access to another domain's tables.

Schema changes must be reviewed against domain ownership and dependency boundaries.

### 7.4 Reporting Read Models

Reporting may maintain read models and derived datasets.

Reporting must not become the owner of operational transaction records belonging to other domains.

Read models must have documented source ownership, refresh strategy, and consistency expectations.

## 8. Transaction Boundaries

### 8.1 Domain Transactions

Transactions should remain within the owning domain whenever practical.

A domain must preserve its own business invariants and consistency requirements.

### 8.2 Cross-Domain Workflows

Cross-domain workflows must be coordinated through explicit application capabilities and documented integration contracts.

Distributed workflow patterns, including orchestration or saga-style coordination, may be introduced when the workflow requires independent transaction boundaries.

### 8.3 Cross-Domain Atomicity

Cross-domain atomic database transactions must not become the default integration mechanism.

Any exception must document:

- Business justification.
- Participating domain ownership.
- Consistency requirements.
- Locking and failure implications.
- Rollback behavior.
- Impact on future domain independence.

Such exceptions require architecture review and must remain consistent with ADR-0003.

## 9. External System Boundaries

### 9.1 SeyPay Integration

SeyPay is an external financial platform within the broader Apolo ecosystem.

CoreSite owns its retail business records and workflows, including the settlement records within CoreSite's responsibility.

SeyPay owns payment execution and its payment ledger.

CoreSite must integrate with SeyPay through explicit API and event contracts.

CoreSite must not silently duplicate or assume ownership of SeyPay's payment ledger.

Financial reconciliation and state transitions must be explicitly documented.

### 9.2 SwechAI Integration

SwechAI is an AI platform within the broader Apolo ecosystem.

CoreSite must access SwechAI through explicit integration contracts.

AI-generated results must not automatically bypass CoreSite domain business rules, authorization, validation, or audit requirements.

CoreSite remains responsible for validating and authorizing business operations initiated through AI-assisted workflows.

### 9.3 External Integration Isolation

External integrations must be isolated behind infrastructure adapters and explicit application ports.

Domain business logic must not depend directly on external transport implementations.

External failures must be handled without corrupting domain-owned business state.

## 10. Shared Components and Crates

Shared Rust crates may contain:

- Technical primitives.
- Common error abstractions.
- Observability infrastructure.
- Configuration utilities.
- Serialization support.
- Non-domain-specific integration utilities.

Shared crates must not become unrestricted containers for business logic.

Domain-specific types and rules must remain owned by their respective domains.

Shared dependencies must follow the workspace dependency governance defined in ADR-0002.

## 11. Security and Authorization Boundaries

Domain boundaries do not replace authorization controls.

Every domain application capability must enforce the applicable authentication, authorization, and resource-scope requirements.

Cross-domain operations must validate the caller's authority in the relevant organizational and resource context.

Subscription entitlements must not be treated as substitutes for authorization.

Detailed RBAC and ABAC architecture is governed by ADR-0006.

## 12. Testing Requirements

The architecture must support:

- Domain unit tests.
- Application use-case tests.
- Domain invariant tests.
- Persistence integration tests.
- Cross-domain contract tests.
- Event contract tests.
- Authorization boundary tests.
- External integration tests.
- Architectural dependency tests.

Tests must verify that domains cannot bypass documented ownership boundaries.

## 13. Observability and Operations

Cross-domain workflows must support sufficient observability to identify:

- Originating domain.
- Target domain.
- Correlation identifier.
- Operation outcome.
- Integration failures.
- Relevant business workflow state.

Logs and traces must avoid exposing secrets or unnecessary sensitive data.

## 14. Domain Evolution

Domain boundaries may evolve when business capabilities or operational requirements change.

Any change to domain ownership must be documented and reviewed.

Potential future domain extraction must be evaluated against:

- Measured workload.
- Deployment requirements.
- Independent scaling needs.
- Operational complexity.
- Data ownership.
- Integration costs.
- Reliability requirements.

Domain extraction must not be performed solely because a domain has a separate folder or module.

## 15. Consequences

### Positive Consequences

- Clear business ownership.
- Reduced accidental coupling.
- Better maintainability.
- More explicit integration contracts.
- Improved domain testability.
- Better support for future architectural evolution.

### Negative Consequences

- Additional interface and contract design.
- More architectural governance.
- Potential coordination overhead for cross-domain workflows.
- Additional complexity when handling asynchronous integration.

### Trade-offs

CoreSite prioritizes clear domain ownership and controlled integration over unrestricted internal access and short-term implementation convenience.

## 16. Risks and Mitigations

| Risk | Mitigation |
|---|---|
| Domain boundaries become unclear | Maintain a reviewed domain catalog |
| Direct repository access spreads | Enforce dependency rules and architectural tests |
| Shared crates become business-logic dumping grounds | Apply strict shared-crate governance |
| Cross-domain workflows become tightly coupled | Use explicit application interfaces and contracts |
| Events become inconsistent | Apply event ownership and versioning |
| Reporting bypasses domain ownership | Use approved read models and controlled synchronization |
| External financial ownership becomes ambiguous | Maintain explicit CoreSite and SeyPay financial contracts |

## 17. Open Decisions

The following implementation details require further evaluation:

- Exact Rust module and crate boundaries.
- Application interface conventions.
- Domain event transport and delivery mechanism.
- Outbox and inbox implementation.
- Cross-domain workflow orchestration.
- Architectural dependency testing tools.
- Contract versioning conventions.
- Domain-specific migration ownership.
- Reporting synchronization implementation.

Each open decision must have an assigned owner, technical evaluation, and target milestone.

Open implementation decisions do not invalidate this architectural proposal, but required decisions must be resolved before their respective production capabilities are approved.

## 18. Acceptance Criteria

This ADR may be accepted when:

- The initial domain catalog has been reviewed.
- Every domain has documented business responsibilities.
- Domain data ownership is consistent with ADR-0003.
- Cross-domain communication rules are explicit.
- Repository and persistence boundaries are defined.
- Transaction boundary principles are documented.
- SeyPay and SwechAI integration responsibilities are explicit.
- Authorization boundaries remain consistent with the planned authorization architecture.
- Open decisions have assigned owners and follow-up milestones.
- Architecture review has been completed.

## 19. References

- ADR-0001: CoreSite System Architecture.
- ADR-0002: CoreSite Rust Technology Stack.
- ADR-0003: CoreSite Database Selection.

## 20. Change History

| Date | Change |
|---|---|
| 2026-12-24 | Initial proposal for CoreSite domain boundaries. |
