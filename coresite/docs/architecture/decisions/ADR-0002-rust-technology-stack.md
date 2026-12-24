# ADR-0002: CoreSite Rust Technology Stack

## 1. Document Metadata

| Field | Value |
|---|---|
| ADR ID | ADR-0002 |
| Title | CoreSite Rust Technology Stack |
| Status | Proposed |
| Decision Date | 2026-12-24 |
| Decision Owners | CoreSite Architecture |
| Scope | CoreSite Rust Workspace |
| Supersedes | None |
| Related ADR | ADR-0001, ADR-0003 |

## 2. Context

CoreSite is being rebuilt as an enterprise Mall and Retail
Management SaaS platform using Rust.

The technology stack must support:

- Reliable asynchronous request processing.
- Strong type safety.
- Explicit error handling.
- Maintainable domain-oriented application code.
- Secure HTTP interfaces.
- Transactional database operations.
- Automated testing.
- Structured observability.
- Controlled dependency management.

The selected stack must align with the Domain-Oriented Modular
Monolith and Clean Architecture principles defined in ADR-0001.

Technology selection must not weaken domain boundaries or allow
infrastructure frameworks to become dependencies of the domain layer.

## 3. Decision Drivers

1. Reliability and memory safety.
2. Runtime performance.
3. Ecosystem maturity.
4. Maintainability.
5. Security.
6. Asynchronous execution support.
7. Database compatibility.
8. Testability.
9. Dependency stability.
10. Long-term support and upgrade strategy.

## 4. Technology Decisions

### 4.1 Programming Language

**Decision: Rust Stable**

Rust is the primary programming language for CoreSite backend
development.

Requirements:

- Use the stable Rust toolchain.
- Avoid nightly-only features in production code unless an
  explicit architecture exception is approved.
- Use compiler warnings as actionable quality signals.
- Prefer explicit types and ownership boundaries.
- Avoid unnecessary unsafe Rust.

Unsafe Rust must be isolated, documented, justified, and reviewed.

### 4.2 Rust Edition

**Decision: Rust 2024 Edition**

All workspace crates must inherit the workspace edition
unless an explicitly reviewed compatibility exception exists.

The workspace edition must be declared centrally in the
root Cargo.toml.

### 4.3 HTTP Framework

**Decision: Axum 0.8**

Axum is the HTTP application framework.

Responsibilities include:

- HTTP routing.
- Request extraction.
- Response construction.
- Middleware integration.
- Application interface handling.

HTTP handlers must remain thin.

Handlers must delegate business operations to application
use cases rather than implementing domain rules directly.

Axum-specific types must not leak into the Domain Layer.

### 4.4 Asynchronous Runtime

**Decision: Tokio**

Tokio is the asynchronous runtime.

It is responsible for asynchronous execution and runtime
facilities required by the API application.

Runtime-specific functionality must remain outside
the Domain Layer.

Blocking operations must not block asynchronous runtime
worker threads.

### 4.5 Serialization

**Decision: Serde**

Serde is the standard serialization and deserialization
framework.

Serde may be used for:

- HTTP request and response DTOs.
- Configuration structures.
- Integration payloads.
- JSON serialization.

Domain entities must not automatically become public API
representations.

Explicit DTO mapping is required at application and interface
boundaries.

### 4.6 Middleware and HTTP Services

**Decision: Tower**

Tower is the selected middleware and service abstraction
ecosystem for the HTTP application.

Axum currently brings Tower into the resolved dependency
graph transitively.

A direct Tower dependency must be declared in the workspace
when application code uses Tower APIs directly.

Potential responsibilities include:

- Request middleware.
- Timeout handling.
- Concurrency limits.
- Request tracing.
- Service composition.

Security middleware must be configured explicitly and
must not replace application-level authorization.

### 4.7 Database Access

**Decision: SQLx**

SQLx is the selected database access library.

The target relational database is MySQL 8.4 LTS with InnoDB,
as defined by ADR-0003.

SQLx will be used for:

- Database connectivity.
- Parameterized queries.
- Transaction management.
- Row mapping.
- Database integration.

Requirements:

- Do not construct SQL queries by concatenating untrusted input.
- Use parameterized queries.
- Define explicit transaction boundaries.
- Keep database access in Infrastructure implementations.
- Do not expose SQLx types to the Domain Layer.
- Use bounded connection pools.
- Handle database errors explicitly.

SQLx integration is planned and must not be considered complete
until implementation and integration tests pass.

Exact SQLx version, enabled features, and migration tooling
remain subject to dependency and compatibility validation.

### 4.8 Logging and Tracing

**Decision: Tracing**

Tracing is the standard application observability framework.

The application must support:

- Structured logging.
- Request correlation.
- Span-based instrumentation.
- Error context.
- Operational diagnostics.

Sensitive credentials, authentication tokens, payment secrets,
and confidential customer information must not be logged.

### 4.9 Error Handling

**Decision: Typed errors with explicit boundaries.**

The project will use typed errors for domain and
application-level error handling.

Candidate libraries:

- `thiserror` for defining structured error types.
- `anyhow` for contextual error propagation in application
  startup, tooling, and suitable boundary code.

These libraries are candidates and are not currently
declared workspace dependencies.

Internal errors must not be exposed directly as HTTP responses.

Errors must be mapped to stable API error representations.

### 4.10 Testing

**Decision: Use Rust's standard test infrastructure.**

Testing must include:

- Unit tests.
- Integration tests.
- API tests.
- Database integration tests.
- Authorization tests.
- Security regression tests.
- Performance benchmarks where justified.

Tests must validate business behavior rather than only
implementation details.

Database integration tests must run against the approved
MySQL target or a demonstrably compatible test environment.

## 5. Workspace and Dependency Governance

### 5.1 Centralized Workspace Configuration

Shared dependency versions and common package metadata
must be defined in the root Cargo.toml.

Individual crates should use workspace inheritance
where appropriate.

Example:

    [workspace.dependencies]
    axum = "0.8"
    tokio = { version = "1", features = [
        "macros",
        "rt-multi-thread",
        "net",
        "signal"
    ] }
    serde = { version = "1", features = ["derive"] }
    serde_json = "1"
    tracing = "0.1"
    tracing-subscriber = { version = "0.3", features = [
        "env-filter",
        "fmt"
    ] }

This is an illustrative configuration. The actual dependency
versions must be verified through Cargo resolution and
compatibility testing.

### 5.2 Dependency Rules

Every dependency must have:

- A defined purpose.
- A responsible crate or workspace boundary.
- A reviewed feature configuration.
- A compatible license.
- A maintained and acceptable security posture.

Avoid:

- Duplicate libraries providing the same capability without
  a documented reason.
- Unnecessary dependencies.
- Unreviewed Git dependencies.
- Wildcard dependency versions.
- Framework dependencies in the Domain Layer.

### 5.3 Dependency Updates

Dependency updates must be reviewed.

The review should consider:

- Changelog and breaking changes.
- Security advisories.
- Rust version compatibility.
- Feature changes.
- Build reproducibility.
- Test results.

Cargo.lock must be committed for the application workspace.

## 6. Minimum Supported Rust Version

The workspace declares Rust 1.85.0 as its validated
Minimum Supported Rust Version (MSRV).

Rust 1.85.0 was selected because it supports the Rust 2024
Edition and passed compatibility testing against the
current workspace and resolved dependency set.

### Validation Results

The following checks were executed using Rust 1.85.0:

| Validation | Result |
|---|---|
| Dependency metadata scan (68 packages) | PASS |
| cargo check --workspace --locked | PASS |
| cargo clippy --workspace --all-targets --locked -- -D warnings | PASS |
| cargo test --workspace --locked | PASS |

The current workspace contains zero automated tests.
A successful test command does not establish behavioral
test coverage.

### MSRV Maintenance Policy

- All direct and resolved transitive dependencies must remain
  compatible with Rust 1.85.0.
- Dependency updates must be validated against the declared MSRV.
- CI must include a build using Rust 1.85.0.
- Changes to the Rust Edition or MSRV require an explicit
  architecture review.
- The installed development toolchain must not be treated
  as the project's MSRV.
- MSRV compatibility must be revalidated when dependencies,
  compiler requirements, or build configuration change.
## 7. Code Quality Standards

The following commands are required quality gates:

### Formatting

    cargo fmt --all --check

### Workspace Compilation

    cargo check --workspace --locked

### Static Analysis

    cargo clippy --workspace --all-targets --locked -- -D warnings

### Tests

    cargo test --workspace --locked

### MSRV Validation

    cargo +1.85.0 check --workspace --locked
    cargo +1.85.0 clippy --workspace --all-targets --locked -- -D warnings
    cargo +1.85.0 test --workspace --locked

All required checks must pass before a change is accepted.

Warnings must not be suppressed without documented justification.

The CI pipeline must enforce these quality gates.

## 8. Security Requirements

The technology stack must support:

- Safe handling of secrets.
- Parameterized database queries.
- Input validation at external boundaries.
- Explicit error mapping.
- Secure HTTP middleware configuration.
- Dependency vulnerability monitoring.
- Least-privilege database access.
- Secure configuration management.

Security-sensitive functionality must receive dedicated
code review and automated testing.

## 9. Build and Release Reproducibility

Builds must be reproducible to the extent supported
by the Rust and Cargo toolchain.

Requirements:

- Commit Cargo.lock.
- Record the Rust toolchain policy.
- Use consistent quality gates in CI.
- Review dependency changes.
- Avoid undocumented local-only build requirements.
- Separate development configuration from production secrets.

## 10. Consequences

### Positive Consequences

- A consistent Rust technology baseline.
- Centralized dependency governance.
- Clear framework boundaries.
- Strong compiler-assisted correctness.
- Structured observability.
- A consistent testing strategy.

### Negative Consequences

- Rust has a learning and review cost.
- Dependency upgrades require compatibility checks.
- Async execution introduces concurrency considerations.
- SQLx integration requires explicit database testing.
- Strict quality gates may initially slow development.

### Trade-offs

The project prioritizes type safety, explicit boundaries,
and long-term maintainability over minimizing initial
implementation effort.

## 11. Risks and Mitigations

| Risk | Mitigation |
|---|---|
| Dependency incompatibility | Validate Cargo resolution and MSRV |
| Excessive framework coupling | Keep frameworks outside Domain Layer |
| Unsafe code misuse | Require justification and review |
| SQL injection | Use parameterized queries |
| Async blocking | Isolate blocking workloads |
| Uncontrolled dependency growth | Centralize and review dependencies |
| Unstructured errors | Define explicit error boundaries |
| Inconsistent builds | Commit Cargo.lock and enforce CI gates |

## 12. Open Decisions

The following decisions remain open:

1. Exact SQLx version.
2. SQLx feature configuration.
3. Database migration tooling.
4. Connection pool configuration.
5. API error response standard.
6. Dependency vulnerability scanning tool.
7. Benchmarking framework.
8. CI pipeline implementation.
9. Production build and release strategy.

The Rust 1.85.0 MSRV has passed compatibility validation
for the current workspace. Formal architecture approval
remains subject to the ADR review process.

These items must be resolved before the corresponding
production implementation is approved.

### Decision Governance

Each open decision must have:

- A designated decision owner.
- A documented technical evaluation.
- A target resolution milestone.
- A recorded decision outcome.

An open decision must not be treated as approved
until its outcome has been reviewed and documented.

## 13. Acceptance Criteria

ADR-0002 can be accepted when:

- The Rust stable and edition policy is approved.
- The Axum and Tokio responsibilities are clear.
- Serialization and DTO boundaries are documented.
- SQLx and MySQL compatibility is validated.
- MSRV Rust 1.85.0 has passed compatibility validation
  and received explicit architecture approval.
- Dependency governance is enforceable.
- Quality gates pass in the project environment.
- Security requirements are reviewed.
- Open decisions have owners and follow-up actions.

## 14. References

- ADR-0001: CoreSite System Architecture
- ADR-0003: CoreSite Database Selection

## 15. Change History

| Date | Change |
|---|---|
| 2026-12-24 | Initial proposed Rust technology stack |
