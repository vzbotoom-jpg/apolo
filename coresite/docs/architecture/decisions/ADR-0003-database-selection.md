# ADR-0003: CoreSite Database Selection

## 1. Document Metadata

| Field | Value |
|---|---|
| ADR ID | ADR-0003 |
| Title | CoreSite Database Selection |
| Status | Proposed |
| Decision Date | 2026-12-24 |
| Decision Owners | CoreSite Architecture |
| Scope | CoreSite Database Infrastructure |
| Supersedes | None |
| Related ADR | ADR-0001, ADR-0002 |

## 2. Context

CoreSite is an enterprise Mall and Retail Management SaaS platform being rebuilt using Rust.

The platform requires a relational database capable of supporting:

- Multi-organization data isolation.
- Mall and tenant management.
- Retail operations.
- Point of Sale (POS) transactions.
- Financial records and settlement workflows.
- Subscription and entitlement management.
- Auditable business operations.
- Transactional consistency.
- Reliable concurrent access.
- Long-term data retention.

The database architecture must align with the Domain-Oriented Modular Monolith and Clean Architecture principles defined in ADR-0001.

Database selection must also remain compatible with the Rust technology stack defined in ADR-0002.

## 3. Decision Drivers

1. Transactional reliability.
2. Data consistency.
3. Referential integrity.
4. Concurrent transaction handling.
5. Operational maturity.
6. Rust ecosystem compatibility.
7. Security.
8. Backup and recovery capabilities.
9. Query performance.
10. Long-term maintainability.
11. Deployment flexibility.
12. Production operational support.

## 4. Database Selection

### 4.1 Relational Database

**Decision: MySQL 8.4 LTS**

MySQL 8.4 LTS is the selected relational database platform for CoreSite.

The database version must remain within the approved MySQL 8.4 LTS release family unless an architecture review approves an upgrade.

The production environment must use an officially supported MySQL distribution.

MariaDB must not be treated as an automatically interchangeable production substitute for MySQL.

### 4.2 Storage Engine

**Decision: InnoDB**

InnoDB is the required storage engine for CoreSite transactional tables.

InnoDB provides the transactional and relational capabilities required by the platform.

Requirements:

- Transactional tables must use InnoDB.
- Foreign key constraints must be used where appropriate.
- Database constraints must reinforce application-level invariants.
- Transaction boundaries must be explicit.
- Database integrity must not depend exclusively on application validation.

Non-transactional storage engines require an explicit architecture exception.

### 4.3 Database Access Layer

**Decision: SQLx**

SQLx is the selected Rust database access library, as defined in ADR-0002.

SQLx implementations must remain within Infrastructure boundaries.

Requirements:

- Use parameterized queries.
- Define explicit transaction boundaries.
- Handle database errors explicitly.
- Avoid exposing SQLx types to Domain Layer code.
- Validate database compatibility through integration tests.

SQLx integration remains planned until implementation and testing are complete.

### 4.4 Database Topology

**Decision: One primary relational database deployment initially.**

CoreSite will initially use a centralized MySQL deployment for its modular monolith.

The initial architecture must not introduce database-per-domain infrastructure without a documented operational and architectural requirement.

Logical ownership remains separated by domain even
when domains share one physical database deployment.

The initial architecture defines one logical primary
database deployment without prescribing a single
physical server or prohibiting high-availability
configurations.

Read replicas, database sharding, and distributed
database architectures are not part of the initial
implementation baseline.

They may be evaluated when measured workload,
availability, recovery, and operational requirements
justify them.

## 5. Database Ownership and Domain Boundaries

### 5.1 Domain Data Ownership

Each CoreSite domain owns its logical data model and persistence responsibilities.

Examples include:

- Organizations.
- Malls.
- Tenants.
- Leasing.
- Stores.
- Catalog.
- Inventory.
- Pricing.
- POS.
- Sales.
- Refunds.
- Settlements.
- Customers.
- Subscriptions.
- Reporting.

Domain ownership must be documented independently of the physical database topology.

Reporting may maintain explicitly documented read models
or derived datasets for analytical purposes.

Reporting must not become the owner of operational
transaction records belonging to other domains.

Derived data must have documented source ownership,
refresh strategy, and consistency expectations.

Read models must be populated through approved
application interfaces, documented data contracts,
or controlled data synchronization mechanisms.

Reporting must not bypass domain boundaries by
directly accessing internal repositories or
undocumented persistence structures.

### 5.2 Persistence Boundaries

Requirements:

- Each domain owns its database schema definitions and persistence logic.
- Other domains must not directly access another domain's internal repositories.
- Cross-domain operations must use explicit application interfaces or integration contracts.
- Database transactions must not become a mechanism for bypassing domain boundaries.
- Shared database access must not imply shared business ownership.

### Physical Schema Ownership

Each domain must have an explicitly documented
database schema ownership boundary.

Requirements:

- Every table must have one owning domain.
- Table ownership must be recorded in the domain
  architecture documentation.
- Cross-domain reads must use approved application
  interfaces or explicitly documented read models.
- Cross-domain writes must be performed through
  the owning domain's application capabilities.
- Direct cross-domain table access must require
  an explicitly reviewed architecture exception.

### 5.3 Financial Data Ownership

Financial responsibilities must be explicitly separated.

CoreSite owns the business records and workflows associated with its retail operations, including sales, refunds, and settlement processes within its defined responsibility.

SeyPay owns payment execution and its payment ledger.

CoreSite must not silently duplicate or assume ownership of SeyPay's payment ledger.

Cross-system financial operations must use explicit integration contracts, reconciliation processes, and auditable state transitions.

CoreSite settlement records represent retail business
settlement workflows within CoreSite's responsibility.

SeyPay payment settlement and payment ledger records
remain under SeyPay ownership.

The integration contract must explicitly define
financial record ownership, status transitions,
reconciliation responsibilities, and references
between the two systems.

## 6. Transaction Management

### 6.1 Transaction Boundaries

Database transactions must be scoped to clearly defined business operations.

Requirements:

- Keep transactions as short as reasonably possible.
- Avoid external network calls while holding database transactions open.
- Define rollback behavior.
- Handle transaction failures explicitly.
- Preserve business invariants under concurrent requests.

### 6.2 Isolation and Consistency

The database isolation configuration must be documented and validated against actual business workflows.

The implementation must evaluate:

- Concurrent POS transactions.
- Inventory reservation and adjustment.
- Refund processing.
- Settlement processing.
- Duplicate request prevention.
- Concurrent updates to shared records.

The exact isolation level and locking strategy remain subject to workload-specific validation.

The implementation team must evaluate the selected
transaction isolation level against MySQL 8.4 behavior.

The evaluation must include:

- Lost update scenarios.
- Concurrent inventory updates.
- Duplicate transaction submission.
- Deadlock handling.
- Lock wait behavior.
- Transaction retry safety.

The selected isolation level must be documented
before production transaction workflows are approved.

### 6.3 Idempotency

Operations that may be retried must have explicit idempotency rules.

Requirements:

- Identify operations requiring idempotency.
- Define the idempotency key scope.
- Enforce uniqueness at the appropriate database boundary.
- Define duplicate request behavior.
- Preserve transaction consistency during retries.

Idempotency must not rely exclusively on client-side behavior.

## 7. Schema and Data Modeling Standards

### 7.1 Schema Design

Database schemas must reflect domain ownership and business invariants.

Requirements:

- Use explicit primary keys.
- Define appropriate foreign keys.
- Define unique constraints where required.
- Define indexes based on query patterns.
- Avoid unnecessary denormalization.
- Document intentional denormalization.
- Define nullability explicitly.
- Avoid ambiguous column naming.

Foreign key relationships must respect documented
domain ownership boundaries.

Cross-domain references must not introduce direct
access to another domain's internal persistence model.

Any cross-domain database constraint must be explicitly
reviewed and documented.

### 7.2 Data Types

Database types must be selected according to business semantics.

Requirements:

- Use exact numeric representations for monetary values.
- Define currency representation explicitly.
- Use appropriate timestamp and date types.
- Define precision and scale for decimal values.
- Avoid floating-point representations for financial amounts.
- Define consistent identifier formats.

### 7.3 Naming Conventions

Database naming conventions must be consistent across domains.

The project must document standards for:

- Tables.
- Columns.
- Indexes.
- Foreign keys.
- Unique constraints.
- Migration files.

## 8. Indexing and Query Performance

Indexes must be based on measured or justified query access patterns.

Requirements:

- Index frequently queried columns where justified.
- Evaluate composite indexes according to query patterns.
- Avoid unnecessary indexes.
- Review query execution plans.
- Monitor slow queries.
- Evaluate index impact on write performance.

Performance optimization must be evidence-based.

The project must establish database benchmarks before defining production performance targets.

## 9. Connection Management

The application must use bounded database connection pools.

Requirements:

- Define maximum connection limits.
- Define connection acquisition timeouts.
- Define connection lifetime and idle policies where appropriate.
- Handle unavailable database connections.
- Prevent uncontrolled connection creation.
- Align application pool capacity with database server capacity.

Exact pool configuration remains open until workload and deployment requirements are evaluated.

## 10. Database Migration Strategy

Database schema changes must be version-controlled and reproducible.

Requirements:

- Store migration files in the project migration directory.
- Apply migrations in a deterministic order.
- Review schema changes before deployment.
- Avoid undocumented manual production schema changes.
- Define migration rollback or recovery procedures.
- Test migrations against the approved MySQL version.
- Preserve data integrity during schema evolution.

The migration tooling has not yet been selected.

Migration tooling selection must consider SQLx compatibility and deployment workflow requirements.

Migration recovery must distinguish between:

- Reversible schema changes.
- Irreversible schema changes.
- Data transformation recovery.
- Forward-fix migrations.

Production migration procedures must not assume
that every migration can be safely reversed.

## 11. Security Requirements

The database infrastructure must follow least-privilege principles.

Requirements:

- Use dedicated database accounts for application workloads.
- Avoid using database root credentials in application configuration.
- Separate development and production credentials.
- Protect database credentials through secure configuration management.
- Require encrypted connections where deployment topology requires them.
- Restrict database network exposure.
- Audit privileged database operations.
- Apply appropriate access controls to sensitive data.
- Avoid logging credentials or confidential database contents.

Database authorization must complement, not replace, CoreSite application-level RBAC/ABAC.

## 12. Backup and Disaster Recovery

Database backup and recovery must be designed before production deployment.

Requirements:

- Define backup frequency.
- Define retention periods.
- Define recovery point objectives (RPO).
- Define recovery time objectives (RTO).
- Protect backup confidentiality.
- Restrict backup access.
- Validate backup integrity.
- Perform periodic restore tests.
- Document disaster recovery procedures.

Exact RPO, RTO, backup frequency, and retention values remain open decisions.

A backup process must not be considered reliable until restoration has been tested.

## 13. Testing and Compatibility

Database compatibility must be validated against the approved MySQL target.

Testing must include:

- Schema migration tests.
- Database integration tests.
- Transaction behavior tests.
- Foreign key and constraint tests.
- Concurrent operation tests.
- Idempotency tests.
- Query performance tests where justified.
- Backup restoration tests before production readiness.

MariaDB may be used for exploratory local development only if its differences are documented.

A MariaDB test result must not substitute for MySQL compatibility validation.

## 14. Observability and Operations

Database operations must provide sufficient observability for production support.

Monitoring should cover:

- Connection pool utilization.
- Query latency.
- Slow queries.
- Transaction failures.
- Deadlocks.
- Lock waits.
- Database availability.
- Storage capacity.
- Replication health if replication is introduced.

Sensitive database information must not be exposed through logs or monitoring outputs.

## 15. Consequences

### Positive Consequences

- A consistent relational database baseline.
- Transactional storage through InnoDB.
- Clear logical data ownership.
- Alignment with the Rust technology stack.
- Explicit financial data ownership boundaries.
- A foundation for auditable retail operations.

### Negative Consequences

- MySQL requires operational administration.
- Database schema evolution requires governance.
- Shared database infrastructure requires strict domain boundaries.
- High-concurrency workflows require careful transaction design.
- Backup and recovery introduce operational responsibilities.

### Trade-offs

The project prioritizes transactional reliability, domain ownership, and operational maturity over introducing distributed database infrastructure prematurely.

## 16. Risks and Mitigations

| Risk | Mitigation |
|---|---|
| Database incompatibility | Validate against MySQL 8.4 LTS |
| Cross-domain data coupling | Enforce domain-owned persistence boundaries |
| Financial data duplication | Define CoreSite and SeyPay ownership contracts |
| Transaction contention | Measure and optimize transaction boundaries |
| Duplicate operations | Implement database-backed idempotency |
| Uncontrolled connections | Use bounded connection pools |
| Slow queries | Review execution plans and monitor query latency |
| Migration failures | Test migrations and recovery procedures |
| Data loss | Establish and test backup and restore procedures |
| Excessive database privileges | Enforce least-privilege database accounts |

## 17. Open Decisions

The following decisions remain open:

1. Exact SQLx version and feature configuration, coordinated with ADR-0002.
2. Database migration tooling.
3. Connection pool limits and timeout configuration.
4. Default transaction isolation level.
5. Production database deployment topology.
6. Backup frequency and retention policy.
7. Recovery Point Objective (RPO).
8. Recovery Time Objective (RTO).
9. Database monitoring and alerting implementation.
10. Production database capacity and performance targets.

These decisions must be evaluated and documented before their corresponding production implementations are approved.

### Decision Governance

Each open decision must have:

- A designated decision owner.
- A documented technical evaluation.
- A target resolution milestone.
- A recorded decision outcome.

An open decision may remain unresolved when this ADR is accepted, provided that it has an assigned owner and documented follow-up.

The relevant production implementation must not be approved until its required open decisions have been resolved.

## 18. Acceptance Criteria

ADR-0003 can be accepted when:

- MySQL 8.4 LTS is formally approved as the CoreSite database target.
- InnoDB is established as the required transactional storage engine.
- Database ownership boundaries are documented.
- CoreSite and SeyPay financial data responsibilities are explicit.
- SQLx and MySQL compatibility are validated.
- Transaction management requirements are reviewed.
- Database security requirements are reviewed.
- Migration strategy is sufficiently defined.
- Backup and recovery requirements are documented.
- Open decisions have owners and follow-up actions.

## 19. References

- ADR-0001: CoreSite System Architecture
- ADR-0002: CoreSite Rust Technology Stack

## 20. Change History

| Date | Change |
|---|---|
| 2026-12-24 | Initial proposed database selection architecture |
