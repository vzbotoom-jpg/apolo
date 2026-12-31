# CoreSite Engineering Standards

**Document:** `docs/engineering/engineering-standards.md`  
**Status:** Draft — Pending Approval  
**Phase:** Phase B — Architecture Definition  
**Date:** 2026-12-24

**Related Documents:**
- `docs/architecture/implementation-blueprint.md`
- `docs/architecture/rust-workspace-design.md`
- `docs/architecture/dependency-rules.md`
- `docs/architecture/architecture-readiness-checklist.md`
- ADR-0001 — System Architecture
- ADR-0002 — Rust Technology Stack
- ADR-0004 — Domain Boundaries
- ADR-0006 — Authorization Architecture

---

## 1. Purpose

Dokumen ini menetapkan standar engineering untuk seluruh pengembangan CoreSite menggunakan Rust.

Tujuannya:

1. Menjaga konsistensi kualitas source code.
2. Memastikan implementasi mengikuti Clean Architecture dan dependency rules.
3. Menetapkan standar error handling, logging, configuration, testing, dan security.
4. Menjaga kualitas kode agar dapat diperiksa dan diuji secara konsisten.
5. Mencegah implementasi business logic yang tidak memiliki domain ownership.
6. Menetapkan minimum quality gates sebelum perubahan dapat diterima.

Dokumen ini berlaku untuk seluruh aplikasi, domain modules, infrastructure adapters, tests, dan future crates.

## 2. Standards Status

| Status | Meaning |
|---|---|
| Proposed | Direkomendasikan, belum disetujui. |
| TBD | Belum ditentukan. |
| Pending Approval | Menunggu persetujuan formal. |
| Approved | Telah disetujui melalui governance. |

Seluruh standar baru dalam dokumen ini berstatus Proposed atau Pending Approval sampai disetujui.

## 3. Technology Baseline

| Area | Proposed standard | Status |
|---|---|---|
| Language | Rust stable | Proposed |
| Edition | Rust 2024 | Proposed |
| MSRV | Rust 1.85.0 | Proposed; validation evidence available |
| Async runtime | Tokio | Proposed |
| HTTP framework | Axum 0.8 | Proposed |
| Serialization | Serde | Proposed |
| Database | MySQL 8.4 LTS + InnoDB | Proposed |
| Database adapter | SQLx | Planned |
| Logging and tracing | Tracing | Proposed |
| Linting | Clippy | Proposed |
| Formatting | rustfmt | Proposed |
| CI | GitHub Actions or approved CI provider | TBD |

Exact dependency versions, feature flags, migration tooling, and CI provider configuration remain TBD.

## 4. General Coding Principles

### ENG-001 — Readability

Source code must prioritize clarity over unnecessary abstraction.

Requirements:

- Use descriptive names.
- Keep functions focused on one responsibility.
- Avoid deeply nested conditional logic where a clearer structure is possible.
- Avoid duplicated business rules.
- Prefer explicit behavior over hidden side effects.
- Document non-obvious business invariants.

### ENG-002 — Explicit Ownership

Every business rule must have an identifiable domain owner.

Do not move business logic into shared modules simply to reuse it.

### ENG-003 — No Premature Abstraction

Do not introduce abstractions without a concrete use case or a meaningful architectural benefit.

Avoid:

- Generic service frameworks for simple operations.
- Unnecessary trait hierarchies.
- Premature crate extraction.
- Unnecessary dependency injection frameworks.
- Generic repositories that obscure domain ownership.

### ENG-004 — Safe Rust First

Use safe Rust by default.

`unsafe` is prohibited unless there is a documented technical requirement, safety justification, review, and dedicated tests.

### ENG-005 — No Silent Failure

Errors must not be silently discarded.

Avoid:

- Ignoring `Result` values.
- Replacing errors with success defaults.
- Catching errors without recording or handling them.
- Returning fabricated business data after infrastructure failure.

## 5. Naming Conventions

| Element | Convention | Example |
|---|---|---|
| Module | snake_case | `sales` |
| File | snake_case | `sale_repository.rs` |
| Function | snake_case | `commit_sale` |
| Variable | snake_case | `active_membership` |
| Struct | PascalCase | `SaleAggregate` |
| Enum | PascalCase | `SaleStatus` |
| Trait | PascalCase | `SaleRepository` |
| Constant | SCREAMING_SNAKE_CASE | `MAX_RETRY_ATTEMPTS` |
| Type alias | PascalCase | `OrganizationId` |

Names should express domain meaning.

Avoid ambiguous names such as `Manager`, `Handler`, `Helper`, and `CommonService` unless their responsibility is precise.

## 6. Error Handling Standards

### ENG-006 — Layer-Specific Errors

Each layer must expose errors appropriate to its responsibility.

| Layer | Error responsibility |
|---|---|
| Domain | Business invariant and state errors |
| Application | Use-case and orchestration errors |
| Infrastructure | Database, network, and adapter failures |
| Presentation | Transport response mapping |

### ENG-007 — Domain Errors

Domain errors must describe business failures.

Examples:

- `InvalidSaleTransition`
- `InsufficientAvailableStock`
- `RefundExceedsRemainingAmount`
- `OrganizationNotEligible`

Domain errors must not expose SQLx, HTTP, or driver-specific error types.

### ENG-008 — Application Errors

Application errors represent use-case outcomes and coordination failures.

They should preserve distinctions between:

- Validation failure.
- Authorization denial.
- Resource not found.
- Conflict.
- Dependency unavailable.
- Unexpected internal failure.

### ENG-009 — Infrastructure Errors

Infrastructure errors must preserve the technical cause where useful for diagnostics.

They must not be returned directly to clients.

Database connection strings, SQL details, credentials, and internal implementation information must not leak into HTTP responses.

### ENG-010 — Error Libraries

`thiserror` and `anyhow` are candidates, not approved mandatory dependencies.

**Proposed guidance:**

- Use typed errors for stable layer boundaries.
- Use contextual error propagation for application startup and executable boundaries where appropriate.
- Do not use one universal error type to erase meaningful domain or application distinctions.

Exact library choices and conventions are TBD.

## 7. Logging and Observability

### ENG-011 — Structured Logging

Use structured logging rather than unstructured debugging output in production paths.

**Proposed:** Use `tracing` and an approved subscriber configuration.

Log records should include relevant context:

- Timestamp.
- Severity.
- Application component.
- Operation.
- Correlation identifier.
- Relevant non-sensitive resource identifiers.
- Error classification.

### ENG-012 — Sensitive Information

Never log:

- Passwords.
- Authentication tokens.
- API secrets.
- Payment credentials.
- Full payment instrument details.
- Sensitive personal information without an approved operational need.

### ENG-013 — Correlation Context

Requests and asynchronous workflows should carry correlation identifiers.

The identifier should allow related application operations and integration interactions to be investigated.

Exact propagation format and retention are TBD.

### ENG-014 — Observability Separation

Business logic must not depend on a concrete telemetry backend.

Telemetry adapters belong to the infrastructure boundary.

### ENG-015 — Health Endpoints

The application should distinguish:

- Liveness: whether the process is alive.
- Readiness: whether the instance can accept the required workload.

Readiness must not be represented as successful merely because the HTTP server has started.

Exact dependency checks and readiness policy are TBD.

## 8. Configuration Management

### ENG-016 — Externalized Configuration

Environment-specific configuration must not be hardcoded in business source code.

Configuration should be loaded through a centralized configuration boundary.

### ENG-017 — Startup Validation

Required configuration must be validated before the application begins serving requests.

Invalid configuration should cause a clear startup failure.

### ENG-018 — Secrets

Secrets must not be committed to source control.

Use an approved secret management mechanism for deployment.

The production secrets manager is TBD.

### ENG-019 — Configuration Separation

Separate:

- Application configuration.
- Database configuration.
- External integration configuration.
- Observability configuration.
- Security configuration.

Do not allow arbitrary environment variables to become implicit business policy.

## 9. Database and Persistence Standards

### ENG-020 — Database Ownership

Database access belongs to Infrastructure.

Domain and Application code must not depend on SQLx implementation details.

### ENG-021 — Money Representation

Never use floating-point types for authoritative monetary values.

Use an explicitly reviewed monetary representation and currency model.

The exact decimal representation, rounding rules, and currency handling are TBD.

### ENG-022 — Database Transactions

Transactions must be short and have explicit boundaries.

Do not hold database transactions open during external network calls.

### ENG-023 — Idempotency

Operations susceptible to duplicate submissions must have an explicit idempotency strategy.

The design must define:

- Key scope.
- Actor or principal binding.
- Uniqueness enforcement.
- Concurrent request behavior.
- Duplicate response behavior.
- Retention.
- Recovery after partial failure.

Exact implementation is TBD.

### ENG-024 — Migrations

Database migrations must be version-controlled, reviewed, and tested against the approved MySQL version.

Destructive migrations require an explicit recovery and deployment plan.

Migration tool and production rollout policy are TBD.

## 10. Security Engineering

### ENG-025 — Deny by Default

Protected capabilities must deny access unless authorization has been established.

### ENG-026 — Server-Side Authorization

Never rely exclusively on frontend visibility or client-supplied role information.

Authorization must be enforced by the backend.

### ENG-027 — Organization Isolation

Every organization-scoped operation must validate the active organization context and relevant resource scope.

A valid authenticated identity does not automatically authorize access to every organization.

### ENG-028 — Privileged Operations

Sensitive operations require explicit permissions and appropriate audit evidence.

Financial separation of duties must be preserved.

### ENG-029 — Input Validation

Untrusted input must be validated at the appropriate boundary.

Transport validation does not replace domain invariant validation.

### ENG-030 — Dependency Security

Dependencies must be reviewed for:

- Known vulnerabilities.
- Unnecessary permissions or features.
- Unmaintained packages.
- Duplicate or incompatible versions.
- Supply-chain risks.

Exact tooling and vulnerability response SLA are TBD.

## 11. Testing Standards

### ENG-031 — Unit Tests

Unit tests must cover:

- Domain invariants.
- State transitions.
- Value object validation.
- Business calculations.
- Application use cases.
- Authorization decisions.

Tests should be deterministic and independent of production infrastructure.

### ENG-032 — Integration Tests

Integration tests should cover:

- MySQL persistence behavior.
- Transaction boundaries.
- Repository adapters.
- API behavior.
- Cross-domain contracts.
- External integration adapters.

Database integration tests must use the approved database engine and version.

### ENG-033 — Security Tests

Security tests must cover:

- Deny-by-default behavior.
- Organization isolation.
- Resource scope validation.
- Privilege escalation attempts.
- Role eligibility.
- Separation of duties.
- Unauthorized internal calls.

### ENG-034 — Concurrency Tests

Financial and inventory workflows require tests for relevant concurrent operations.

Examples:

- Duplicate checkout submission.
- Concurrent stock reservation.
- Concurrent refund requests.
- Settlement consistency.
- Idempotency races.

Exact concurrency scenarios must be defined by the relevant domain owners.

### ENG-035 — Test Quality

Tests must:

- Have clear names.
- Assert observable behavior.
- Avoid dependence on execution order.
- Avoid arbitrary sleep-based synchronization.
- Clean up created data.
- Fail when the behavior under test is incorrect.

### ENG-036 — No Empty Test Claims

A successful `cargo test` with zero meaningful tests does not establish behavioral correctness.

Reports must distinguish compilation success from test coverage and behavioral evidence.

## 12. Code Quality Gates

### ENG-037 — Formatting

Proposed required command:

```bash
cargo fmt --all --check
```

### ENG-038 — Compilation

Proposed required command:

```bash
cargo check --workspace --locked
```

### ENG-039 — Clippy

Proposed required command:

```bash
cargo clippy --workspace --all-targets --locked -- -D warnings
```

### ENG-040 — Tests

Proposed required command:

```bash
cargo test --workspace --locked
```

### ENG-041 — Dependency Boundary Checks

Architecture tests must run as part of the quality gate.

The exact command and implementation are TBD until the architecture-test design is completed.

### ENG-042 — Pull Request Gate

A pull request must not be accepted if an approved mandatory quality gate fails.

Temporary exceptions require documented approval and an expiration condition.

## 13. Performance Engineering

### ENG-043 — Measure Before Optimizing

Performance improvements must be based on measurable evidence.

Measure relevant dimensions:

- p50, p95, p99 latency.
- Request throughput.
- Database query latency.
- POS checkout throughput.
- Concurrent workload behavior.
- CPU and memory.
- Error and timeout rates.

### ENG-044 — Avoid Premature Optimization

Do not introduce caching, distributed locks, message brokers, or additional infrastructure without a documented need.

### ENG-045 — Performance Regression

Performance-sensitive changes should include reproducible benchmark or load-test evidence.

Numerical SLOs and regression thresholds remain TBD.

## 14. Documentation Standards

### ENG-046 — Architectural Changes

Changes affecting domain ownership, dependency direction, security boundaries, or integration contracts require documentation updates.

### ENG-047 — Public Contracts

Application and integration contracts should document:

- Purpose.
- Owner.
- Input and output.
- Failure semantics.
- Authorization requirements.
- Transaction behavior.
- Idempotency behavior where applicable.
- Compatibility expectations.

### ENG-048 — Decision Records

Material architectural decisions must be recorded through ADRs or an approved decision record.

Do not silently change an unapproved Proposed decision into an assumed final standard.

## 15. Pull Request Standards

Every pull request should provide:

1. Change summary.
2. Reason for the change.
3. Affected domains and layers.
4. Dependency impact.
5. Security impact.
6. Database or migration impact.
7. Test evidence.
8. Operational impact.
9. Documentation updates.
10. Known limitations.

Changes involving financial operations, authorization, organization isolation, or external payment integrations require additional specialist review.

## 16. Engineering Readiness Checklist

Before a change is accepted:

- [ ] Code follows Rust naming and visibility conventions.
- [ ] Domain ownership is respected.
- [ ] Dependency direction is preserved.
- [ ] Errors are handled at the correct layer.
- [ ] Sensitive information is not logged.
- [ ] Configuration is validated.
- [ ] Authorization is enforced server-side.
- [ ] Organization and resource scope are validated.
- [ ] Database transactions have explicit boundaries.
- [ ] Idempotency requirements are addressed.
- [ ] Relevant tests are included.
- [ ] Architecture tests pass.
- [ ] Formatting passes.
- [ ] Compilation passes.
- [ ] Clippy passes.
- [ ] Documentation is updated.
- [ ] Required reviewers have approved the change.

## 17. Decision Register

| ID | Decision | Status |
|---|---|---|
| ENG-001 | Rust naming conventions | Proposed |
| ENG-002 | Layer-specific error model | Proposed |
| ENG-003 | Error handling libraries | TBD |
| ENG-004 | Tracing and structured logging | Proposed |
| ENG-005 | Correlation ID propagation | TBD |
| ENG-006 | Configuration loading approach | TBD |
| ENG-007 | Production secret management | TBD |
| ENG-008 | Monetary representation | TBD |
| ENG-009 | Migration tooling | TBD |
| ENG-010 | Dependency security tooling | TBD |
| ENG-011 | Architecture test enforcement | TBD |
| ENG-012 | CI provider and branch protection | TBD |
| ENG-013 | Performance SLOs | TBD |
| ENG-014 | Backup and recovery objectives | TBD |
| ENG-015 | Pull request review policy | Proposed — Pending Approval |

## 18. Acceptance Criteria

- [ ] Standards are consistent with the implementation blueprint.
- [ ] Standards are consistent with Rust workspace design.
- [ ] Standards are consistent with dependency rules.
- [ ] Error boundaries are approved.
- [ ] Configuration and secrets strategy is documented.
- [ ] Testing standards are approved.
- [ ] Security standards are reviewed.
- [ ] Quality gates are implemented and verified.
- [ ] CI enforcement is documented.
- [ ] Required owners have approved the document.

**Final status:** Draft — Pending Approval.  
**Implementation authorization:** This document does not independently authorize implementation.

## 19. Change History

| Date | Change |
|---|---|
| 2026-12-24 | Initial Phase B engineering standards draft. |