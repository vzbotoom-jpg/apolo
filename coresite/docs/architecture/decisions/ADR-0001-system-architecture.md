# ADR-0001: CoreSite System Architecture

## 1. Document Metadata

| Field | Value |
|---|---|
| ADR ID | ADR-0001 |
| Title | CoreSite System Architecture |
| Status | Proposed |
| Decision Date | 2026-12-24 |
| Decision Owners | CoreSite Architecture |
| Scope | CoreSite Backend Platform |
| Supersedes | None |

## 2. Context

CoreSite is an enterprise Mall and Retail Management SaaS platform
designed for shopping mall owners, mall management organizations,
tenants, and store operations.

The platform must support multiple business domains, including
organization management, mall operations, tenant relationships,
leasing, retail operations, point of sale, sales, refunds,
settlements, customer management, subscriptions, and reporting.

CoreSite is being rebuilt using Rust.

The architecture must provide:

- Clear separation of business responsibilities.
- Strong domain boundaries.
- Maintainable and testable application components.
- Secure authorization and resource isolation.
- Reliable financial and transactional workflows.
- Controlled integration with other Apolo ecosystem products.
- A path toward horizontal scaling without premature infrastructure
  complexity.

The architecture must also prevent CoreSite from becoming tightly
coupled to external ecosystem products such as SeyPay, SwechAI,
and Core Workspace.

## 3. Decision Drivers

The following criteria guide the architecture decision:

1. Domain isolation and ownership.
2. Security and authorization enforcement.
3. Transactional consistency.
4. Maintainability and testability.
5. Operational simplicity.
6. Performance and scalability.
7. Integration flexibility.
8. Long-term extensibility.
9. Clear infrastructure and deployment boundaries.

## 4. Architecture Decision

CoreSite will initially use a:

**Domain-Oriented Modular Monolith with Clean Architecture principles.**

The application will initially be deployed as one primary backend
application.

Internally, the codebase will be divided into independently governed
business domains with explicit interfaces and dependency rules.

A modular monolith is selected instead of an immediate microservices
architecture because the initial system does not yet have demonstrated
operational requirements that justify distributed service complexity.

This decision does not prohibit future extraction of individual
domains into independent services.

## 5. Architectural Principles

### 5.1 Domain-Oriented Design

Each business domain must have:

- A clearly defined business responsibility.
- Its own domain model and business rules.
- Application-level use cases.
- Explicit interfaces for external interactions.
- Defined data ownership.
- Tests covering its business behavior.

A domain must not directly manipulate another domain's internal
repositories, models, or database tables.

Cross-domain interactions must use explicitly defined application
interfaces or contracts.

### 5.2 Clean Architecture

The application will follow four logical layers.

#### Domain Layer

Responsible for:

- Entities.
- Value objects.
- Domain services.
- Business invariants.
- Domain events where required.

The domain layer must not depend on infrastructure frameworks,
HTTP handlers, database drivers, or external services.

#### Application Layer

Responsible for:

- Use cases.
- Application services.
- Input and output ports.
- Transaction orchestration.
- Application-level authorization checks.
- Coordination between domain capabilities.

The application layer defines what the system does without
depending on specific infrastructure implementations.

#### Infrastructure Layer

Responsible for:

- Database implementations.
- Repository adapters.
- External API clients.
- Message transport adapters.
- Cache implementations when required.
- File storage adapters.
- Technical integrations.

Infrastructure implementations must satisfy interfaces defined
by the appropriate inner layers.

#### Presentation Layer

Responsible for:

- HTTP endpoints.
- Request and response DTOs.
- Input validation.
- Authentication middleware.
- Request-level error mapping.
- Transport protocol concerns.

HTTP handlers must not contain core business logic.

### 5.3 Dependency Rule

Dependencies must point inward.

The Domain Layer must remain independent of the Application,
Infrastructure, and Presentation Layers.

The Application Layer may depend on the Domain Layer.

Infrastructure and Interface implementations may depend on
Application and Domain abstractions.

The Domain Layer must not import Axum, SQLx, Tokio, or other
infrastructure-specific frameworks.

### 5.4 Explicit Domain Boundaries

The initial CoreSite domain boundaries are:

| No. | Domain | Primary Responsibility |
|---|---|---|
| 1 | Organizations | Organization identity and organizational records |
| 2 | Malls | Mall identity and mall operational records |
| 3 | Tenants | Tenant organization relationships and records |
| 4 | Leasing | Leasing agreements, occupancy, and lease lifecycle |
| 5 | Stores | Store identity and store operational configuration |
| 6 | Catalog | Product and service catalog |
| 7 | Inventory | Stock, inventory movements, and stock availability |
| 8 | Pricing | Product pricing and applicable pricing rules |
| 9 | POS | Point-of-sale sessions and checkout orchestration |
| 10 | Sales | Sales records and sales lifecycle |
| 11 | Refunds | Refund requests, decisions, and refund lifecycle |
| 12 | Settlements | Settlement records and settlement orchestration |
| 13 | Customers | Customer profiles and customer-related records |
| 14 | Subscriptions | Subscription plans, billing status, and entitlements |
| 15 | Reporting | Reporting and analytical read models |

These are initial logical boundaries. Their detailed responsibilities,
interfaces, persistence ownership, and dependencies will be specified
in subsequent architecture documents.

### 5.5 Data Ownership

Each domain owns its business data and persistence behavior.

A shared physical database is permitted initially.

However:

- Physical database sharing does not imply shared domain ownership.
- A domain must not bypass another domain's application interface.
- Cross-domain data access must use explicit contracts.
- Database transactions must remain within clearly defined
  transactional boundaries.
- Cross-domain workflows must define failure and recovery behavior.

Detailed database decisions belong in ADR-0003.

### 5.6 Security and Authorization

Authorization must be enforced by the backend.

The architecture will support a hybrid RBAC and ABAC authorization
model.

Security requirements include:

- Organization-scoped role assignments.
- Explicit active organization context.
- Resource-level authorization.
- Server-side resource scope validation.
- Separation of authentication and authorization.
- Auditable privileged operations.
- Financial separation of duties.
- No unrestricted global permission bypass.

The detailed authorization model belongs in ADR-0006.

### 5.7 Integration Boundaries

CoreSite will integrate with the Apolo ecosystem through explicit,
versioned contracts.

Initial integration boundaries include:

- Apolo Platform.
- SeyPay.
- SwechAI.
- Core Workspace.

CoreSite must retain ownership of its mall and retail business
capabilities.

External ecosystem services must not directly access or modify
CoreSite internal domain persistence.

CoreSite's essential mall and retail operations must not require
SwechAI or Core Workspace to be available.

Payment execution and payment ledger ownership must remain clearly
separated from CoreSite sales and settlement orchestration.

Detailed integration decisions belong in ADR-0005.

## 6. Deployment Architecture

The initial deployment model consists of:

- One CoreSite API application.
- One primary relational database.
- Environment-specific configuration.
- Structured application logging.
- Health and readiness endpoints.
- Database migration execution.
- Automated test and quality gates.

The initial backend will be deployed as a single application
rather than independently deployed services for every domain.

Infrastructure components such as Redis, message brokers,
object storage, and search engines may be introduced when
measurable requirements justify them.

They are not mandatory dependencies for the initial foundation.

## 7. Technology Direction

The initial technology direction is:

| Concern | Selected Technology |
|---|---|
| Programming Language | Rust |
| HTTP Framework | Axum 0.8 |
| Async Runtime | Tokio |
| Serialization | Serde |
| Database Target | MySQL 8.4 LTS |
| Database Access | SQLx (planned) |
| Logging and Tracing | Tracing |
| Middleware and Services | Tower |

Exact dependency versions, feature selections, MSRV policy,
and database integration configuration are governed by ADR-0002
and ADR-0003.

## 8. Performance and Scalability

The architecture must support measurement and optimization
before making scalability claims.

Performance evaluation must consider:

- API latency: p50, p95, and p99.
- Request throughput.
- Database query latency.
- Database connection utilization.
- POS transaction throughput.
- Concurrent user and transaction load.
- CPU and memory utilization.
- Error rate and timeout rate.

Numeric performance targets and service-level objectives have
not yet been approved.

Horizontal scaling, database optimization, caching, and
background processing must be introduced based on measured
bottlenecks and workload requirements.

## 9. Testing Strategy

The architecture must support multiple testing levels.

### Unit Tests

Validate domain rules, value objects, domain services,
and application-level business behavior.

### Integration Tests

Validate interactions between application components,
database adapters, and external integration adapters.

### API Tests

Validate HTTP contracts, request validation, response behavior,
authentication, and authorization.

### Security Tests

Validate:

- Organization isolation.
- Resource-level access control.
- Permission enforcement.
- Privileged operation restrictions.
- Financial workflow authorization.
- Cross-domain access boundaries.

### Performance Tests

Evaluate critical business workflows, especially POS,
sales, refunds, and settlement operations.

## 10. Observability and Operations

The application must provide:

- Structured logs.
- Request correlation identifiers.
- Distributed trace context when applicable.
- Health endpoints.
- Readiness checks.
- Error classification.
- Operational metrics.
- Security audit events for sensitive operations.

Sensitive credentials, access tokens, and payment secrets must
not be written to application logs.

## 11. Consequences

### Positive Consequences

- Clear business ownership.
- Lower initial operational complexity than microservices.
- Easier local development and debugging.
- Stronger separation of business logic and infrastructure.
- Explicit integration boundaries.
- A controlled path toward future service extraction.

### Negative Consequences

- The initial application remains one primary deployment unit.
- Domain isolation depends on code-level architecture enforcement.
- Poorly governed dependencies can create a distributed
  monolith inside one repository.
- Independent domain deployment is not available initially.
- The team must actively prevent cross-domain coupling.

### Trade-offs

The architecture prioritizes domain clarity, maintainability,
and operational simplicity over immediate independent service
deployment.

## 12. Future Service Extraction Criteria

A domain may be considered for independent service extraction
only when supported by measurable requirements, such as:

- Independent scaling requirements.
- Distinct availability or recovery requirements.
- Independent release cadence.
- Clear domain ownership and stable contracts.
- Demonstrated operational capability.
- Measurable benefits exceeding distributed-system costs.

Service extraction must include an explicit migration plan for
data ownership, consistency, observability, security, and failure
recovery.

## 13. Risks and Mitigations

| Risk | Mitigation |
|---|---|
| Cross-domain coupling | Enforce explicit application interfaces |
| Business logic in HTTP handlers | Keep handlers thin and delegate to use cases |
| Shared database misuse | Enforce domain-level data ownership |
| Authorization bypass | Centralize policy enforcement and test access boundaries |
| External service dependency | Use versioned contracts and failure handling |
| Premature microservices | Require measurable extraction criteria |
| Unverified performance assumptions | Establish repeatable benchmarks |

## 14. Open Decisions

The following decisions remain open and must be addressed
in subsequent architecture work:

1. Final Rust Minimum Supported Rust Version (MSRV).
2. Exact SQLx version and feature configuration.
3. Database migration tooling.
4. Detailed crate and module boundaries.
5. Final domain-to-database schema ownership.
6. Authentication and identity integration contract.
7. API versioning policy.
8. Approved performance targets and service-level objectives.
9. Production deployment topology.
10. Backup, recovery, and disaster recovery objectives.

An unresolved item must not be treated as an approved production
architecture decision.

## 15. Acceptance Criteria

ADR-0001 can be accepted when:

- The architecture style is reviewed and approved.
- The four logical layers are documented.
- Domain boundaries are reviewed.
- Dependency direction is understood and enforceable.
- Data ownership principles are accepted.
- Integration boundaries are documented.
- Security architecture is consistent with ADR-0006.
- Database decisions are consistent with ADR-0003.
- Open decisions have clear owners and follow-up actions.

## 16. References

- ADR-0002: Rust Technology Stack
- ADR-0003: Database Selection
- ADR-0004: Domain Boundaries
- ADR-0005: Integration Strategy
- ADR-0006: Authorization Architecture

## 17. Change History

| Date | Change |
|---|---|
| 2026-12-24 | Initial proposed architecture decision |
