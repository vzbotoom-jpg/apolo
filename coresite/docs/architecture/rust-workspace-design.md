# CoreSite Rust Workspace Design

**Document:** `docs/architecture/rust-workspace-design.md`  
**Status:** Draft — Pending Approval  
**Phase:** Phase B — Architecture Definition  
**Date:** 2026-12-24  
**Related Documents:**
- `docs/architecture/implementation-blueprint.md`
- `docs/architecture/dependency-rules.md`
- `docs/architecture/architecture-readiness-checklist.md`
- ADR-0001 — System Architecture
- ADR-0002 — Rust Technology Stack
- ADR-0004 — Domain Boundaries
- ADR-0006 — Authorization Architecture
- `docs/architecture/domain-responsibility-matrix.md`

---

## 1. Purpose

Dokumen ini menetapkan rancangan workspace, crate, module, dan aturan dependency untuk implementasi CoreSite menggunakan Rust.

Tujuannya:

1. Menerjemahkan Domain-Oriented Modular Monolith ke struktur workspace Rust.
2. Menjaga batas dependency Clean Architecture.
3. Memastikan setiap domain memiliki tanggung jawab dan kepemilikan data yang jelas.
4. Mencegah domain mengakses repository atau persistence internal domain lain.
5. Menyiapkan struktur yang dapat berkembang tanpa memaksakan microservices atau pemecahan crate terlalu dini.
6. Menjadi acuan implementasi dan code review.

Dokumen ini merupakan turunan dari implementation blueprint. Dokumen ini tidak memberikan persetujuan final terhadap keputusan ADR yang masih Proposed.

## 2. Decision Status

| Status | Meaning |
|---|---|
| Proposed | Rancangan yang direkomendasikan, belum disetujui. |
| TBD | Belum ditentukan dan memerlukan evaluasi. |
| Pending Approval | Menunggu persetujuan formal. |
| Approved | Sudah disetujui melalui proses governance. |

**Current document status:** Draft — Pending Approval.

Seluruh struktur dan aturan di bawah ini merupakan rancangan Proposed sampai keputusan arsitektur terkait disetujui.

## 3. Workspace Architecture

### 3.1 Proposed workspace model

CoreSite menggunakan Cargo workspace dengan satu aplikasi backend utama.

**Proposed:** `apps/coresite-api` menjadi entry point aplikasi dan pemilik komposisi runtime.

Domain tidak langsung dipecah menjadi 15 crate. Pada tahap awal, domain berada sebagai module terpisah di dalam application crate.

### 3.2 Proposed directory structure

```text
coresite/
│
├── Cargo.toml
├── Cargo.lock
├── rust-toolchain.toml              # TBD: pinning policy
├── .cargo/
│   └── config.toml                  # TBD: workspace configuration
│
├── apps/
│   └── coresite-api/
│       ├── Cargo.toml
│       └── src/
│           ├── main.rs
│           ├── lib.rs
│           │
│           ├── bootstrap/
│           │   ├── mod.rs
│           │   ├── application.rs
│           │   ├── infrastructure.rs
│           │   ├── routes.rs
│           │   └── shutdown.rs
│           │
│           ├── config/
│           │   ├── mod.rs
│           │   ├── settings.rs
│           │   └── validation.rs
│           │
│           ├── interface/
│           │   ├── mod.rs
│           │   ├── http/
│           │   │   ├── mod.rs
│           │   │   ├── routes/
│           │   │   ├── handlers/
│           │   │   ├── request/
│           │   │   ├── response/
│           │   │   ├── middleware/
│           │   │   └── error.rs
│           │   └── health/
│           │
│           ├── application/
│           │   ├── mod.rs
│           │   ├── ports/
│           │   ├── transaction/
│           │   └── orchestration/
│           │
│           ├── domains/
│           │   ├── mod.rs
│           │   ├── organizations/
│           │   ├── malls/
│           │   ├── tenants/
│           │   ├── leasing/
│           │   ├── stores/
│           │   ├── catalog/
│           │   ├── inventory/
│           │   ├── pricing/
│           │   ├── pos/
│           │   ├── sales/
│           │   ├── refunds/
│           │   ├── settlements/
│           │   ├── customers/
│           │   ├── subscriptions/
│           │   └── reporting/
│           │
│           ├── infrastructure/
│           │   ├── mod.rs
│           │   ├── persistence/
│           │   │   ├── mod.rs
│           │   │   └── mysql/
│           │   ├── integrations/
│           │   │   ├── mod.rs
│           │   │   ├── seypay/
│           │   │   ├── swechai/
│           │   │   └── core_workspace/
│           │   ├── messaging/
│           │   └── observability/
│           │
│           └── shared/
│               ├── mod.rs
│               ├── ids/
│               ├── time/
│               └── primitives/
│
├── crates/
│   └── README.md
│
├── migrations/
│   └── README.md
│
├── tests/
│   ├── README.md
│   ├── integration/
│   ├── architecture/
│   └── fixtures/
│
├── docs/
│   ├── architecture/
│   └── engineering/
│
└── infrastructure/
    ├── local/
    ├── deployment/
    └── observability/
```

**Important:** Struktur di atas merupakan target logical organization, bukan instruksi untuk membuat seluruh file kosong sekaligus. Module dibuat bertahap sesuai kebutuhan implementasi.

### 3.3 Workspace membership

**Proposed initial workspace members:**

```toml
[workspace]
resolver = "3"
members = [
    "apps/coresite-api",
]

[workspace.package]
edition = "2024"
rust-version = "1.85"

[workspace.dependencies]
axum = "0.8"
tokio = { version = "1", features = ["full"] }
serde = { version = "1", features = ["derive"] }
serde_json = "1"
tracing = "0.1"
tracing-subscriber = "0.3"
```

Dependency versions above are illustrative workspace declarations, not a final lockfile policy. Exact versions and feature selections must be validated and pinned through the repository's dependency-management process.

**TBD:**
- Exact dependency versions.
- Tokio feature minimization.
- SQLx version and feature flags.
- Migration tooling.
- Dependency update policy.

Do not add dependencies merely because they appear in this example. Keep the actual manifest aligned with the APIs used by the application.

## 4. Clean Architecture Layer Structure

CoreSite uses four logical layers.

**Canonical terminology:** `Presentation Layer` is the standard name for the HTTP and external-entry adapter layer. The term `Interface` remains valid for application ports and programming interfaces, but is not a synonym for an architecture layer.

### 4.1 Domain Layer

Location:

```text
domains/<domain>/
    domain/
```

Responsibilities:

- Business entities and value objects.
- Domain invariants.
- Domain services.
- Domain events.
- Domain-specific errors.
- Business rules and state transitions.

Restrictions:

- Must not depend on Axum.
- Must not depend on SQLx.
- Must not depend on Tokio.
- Must not depend on HTTP DTOs.
- Must not access another domain's private persistence.
- Must not contain infrastructure-specific implementation.

### 4.2 Application Layer

Location:

```text
domains/<domain>/
    application/
```

Responsibilities:

- Use cases.
- Application commands and queries.
- Input validation that belongs to a use case.
- Authorization checks at capability boundaries.
- Transaction orchestration.
- Provider-owned application interfaces.
- Coordination of domain operations.

Application code coordinates business capabilities but does not become a second location for domain rules.

### 4.3 Infrastructure Layer

Location:

```text
infrastructure/
```

Responsibilities:

- MySQL and SQLx adapters.
- Repository implementations.
- External service clients.
- Event publishers and consumers.
- Persistence mapping.
- Telemetry adapters.

Infrastructure implements ports defined by the appropriate inner layer. It must not redefine domain ownership.

### 4.4 Presentation Layer

Location:

```text
interface/
```

Responsibilities:

- HTTP routing.
- Request and response DTOs.
- Transport-level validation.
- Authentication middleware.
- Early authorization guards.
- HTTP status and error mapping.
- API versioning adapters.

Handlers should remain thin. They translate transport input into application commands or queries and translate application results into transport responses.

They must not contain authoritative business rules or direct SQL queries.

## 5. Domain Module Template

Every domain follows a consistent internal structure.

```text
domains/
└── <domain>/
    ├── mod.rs
    │
    ├── domain/
    │   ├── mod.rs
    │   ├── entities/
    │   ├── value_objects/
    │   ├── services/
    │   ├── events/
    │   └── errors.rs
    │
    ├── application/
    │   ├── mod.rs
    │   ├── commands/
    │   ├── queries/
    │   ├── handlers/
    │   ├── ports/
    │   └── errors.rs
    │
    └── infrastructure/
        ├── mod.rs
        ├── persistence/
        └── adapters/
```

Not every domain needs every directory immediately. Create a submodule when it contains actual responsibilities, not to satisfy a cosmetic template.

### 5.1 Domain public API

Each domain exposes only its approved application capabilities and contracts.

Conceptual example:

```rust
pub mod application;
pub mod domain;

mod infrastructure;
```

The exact visibility of infrastructure modules should be restricted further where possible. Infrastructure implementation should normally be constructed by the application bootstrap/composition root, not imported by unrelated domains.

**Proposed rule:** Avoid broad `pub` exposure. Prefer `pub(crate)` or private modules unless a cross-module contract explicitly requires public visibility.

## 6. The 15 Domain Modules

| Domain | Primary responsibility | Must not own |
|---|---|---|
| Organizations | Organization identity, type, lifecycle | Authentication credentials, mall operations |
| Malls | Mall profile and operational configuration | Tenant identity, lease lifecycle |
| Tenants | Tenant profile and business metadata | Mall identity, inventory |
| Leasing | Mall–Tenant agreements and occupancy lifecycle | Organization identity, payment ledger |
| Stores | Store identity and operational relationship to tenants | Tenant identity, stock ledger |
| Catalog | Product/service identity and descriptive attributes | Pricing calculation, stock, sales |
| Inventory | Stock movements, balances, reservations and adjustments | Product identity, pricing |
| Pricing | Price lists, rules, effective periods and calculations | Product identity, inventory |
| POS | Sessions, carts, checkout workflow and device records | Authoritative sale, payment ledger |
| Sales | Authoritative sale records, lines and lifecycle | POS session workflow, payment ledger |
| Refunds | Refund records, approval and lifecycle | Original sale ownership, SeyPay ledger |
| Settlements | CoreSite settlement records, lines and reconciliation | SeyPay ledger, authoritative refund |
| Customers | Customer profiles, preferences and classification | Authentication credentials, employee roles |
| Subscriptions | Subscription, plan and entitlement lifecycle | Permission grants, user authentication |
| Reporting | Derived read models and reporting projections | Operational source records |

The responsibility matrix remains the authority for detailed ownership. Any change to these boundaries requires review of ADR-0004 and the Domain Responsibility Matrix.

## 7. Dependency Rules

### 7.1 Allowed dependency direction

```text
Presentation Layer
       |
       v
Application Layer
       |
       v
Domain Layer

Infrastructure Layer
       |
       +------> Application ports
       |
       +------> Domain types where required

Bootstrap / Composition Root
       |
       +------> Presentation
       +------> Application
       +------> Infrastructure
```

The composition root is the only place that should know how concrete adapters are assembled.

### 7.2 Domain-to-domain dependency

**Proposed:** A domain must not import another domain's private module, repository, database model, or infrastructure adapter.

For cross-domain collaboration, use:

1. Provider-owned application capabilities.
2. Explicit request/response contracts.
3. Documented read models.
4. Domain events where appropriate.
5. Integration events when crossing an integration boundary.

Example of an acceptable conceptual interaction:

```text
POS Application
      |
      v
Sales Application Contract
      |
      v
Sales-owned Use Case
      |
      v
Sales Domain
```

Unacceptable:

```text
POS
 |
 +----> Sales private repository
 |
 +----> Sales SQLx model
 |
 +----> Direct SQL against Sales tables
```

### 7.3 Shared module restrictions

The `shared/` module is not a place to put business logic simply because multiple domains need it.

Potential shared technical primitives:

- Strongly typed identifiers, where semantics are genuinely common.
- Time abstractions.
- Small, stable technical primitives.

Do not place the following there:

- Mall or Tenant business entities.
- Sale or refund rules.
- Permission policies.
- Cross-domain repository abstractions that bypass ownership.
- Generic service objects that accumulate unrelated responsibilities.

A domain-specific concept remains owned by that domain even if another domain consumes its public contract.

## 8. Application Contracts and Cross-Domain Workflows

### 8.1 Provider-owned contracts

A contract is owned by the domain that provides the capability.

The consuming domain depends on the contract, not on the provider's implementation.

Contracts must not expose:

- SQLx row types.
- Private repository traits.
- Internal database models.
- Private domain aggregates.
- Infrastructure-specific connection objects.

Transaction and consistency semantics must be documented for each contract.

### 8.2 POS and Sales

Proposed ownership:

- POS owns checkout workflow.
- Sales owns authoritative sale records and sale lifecycle.
- Inventory owns stock state.
- Pricing owns price calculation.
- SeyPay owns payment execution and payment ledger.

The exact commit point, payment ordering, compensation behavior, and unknown-payment-state handling remain **TBD**.

Do not implement checkout by writing directly to Sales or Inventory tables from POS.

### 8.3 Refunds and Settlements

Proposed ownership:

- Refunds owns the refund lifecycle.
- Sales owns the original sale.
- SeyPay owns external payment execution and its ledger.
- Settlements owns CoreSite settlement records and financial impact references.

Refund and settlement workflows must use stable cross-domain references and documented application contracts.

Partial refunds, approval thresholds, financial separation of duties, and reconciliation timing remain **TBD / Pending Approval**.

### 8.4 Leasing and Stores

Leasing owns agreements and occupancy lifecycle between independent Mall and Tenant organizations.

Stores owns store operational records and their relationships to tenants and mall locations.

Mall and Tenant organizations must not be modeled as a parent-child hierarchy merely to simplify database relationships.

### 8.5 Reporting

Reporting consumes approved contracts, events, or controlled synchronization inputs.

Reporting projections:

- Are derived data.
- Are rebuildable where practical.
- Must document source ownership.
- Must document refresh behavior and consistency expectations.
- Must not become the operational source of truth.

## 9. Infrastructure and Persistence

### 9.1 Database adapter

**Proposed target:** MySQL 8.4 LTS with InnoDB.

**Planned adapter:** SQLx.

The infrastructure layer owns concrete SQLx implementations. Domain and application layers must not depend on SQLx types.

Conceptual structure:

```text
infrastructure/
└── persistence/
    └── mysql/
        ├── connection.rs
        ├── transaction.rs
        └── adapters/
            ├── organizations/
            ├── catalog/
            ├── inventory/
            ├── sales/
            └── ...
```

This is an organizational example. Physical adapter placement and table mapping must follow the approved schema ownership design.

### 9.2 Table ownership

**Proposed invariant:** Each operational table has exactly one owning domain.

A domain may not bypass the owning domain's application capability by accessing its private repository or writing directly to its tables.

Cross-domain foreign keys are not the default. Any exception requires documented ownership, lifecycle, deletion, and migration implications.

### 9.3 Transactions

Default transaction boundary: one domain's application operation.

Cross-domain atomic transactions are exceptions requiring explicit architecture review.

No network call to SeyPay, SwechAI, or another external service should occur while holding a database transaction open.

Isolation levels, retry rules, lock behavior, and transaction boundaries for financial workflows remain **TBD**.

## 10. External Integration Adapters

External systems are isolated behind infrastructure adapters and application contracts.

```text
CoreSite Application
        |
        v
Integration Contract
        |
        v
Infrastructure Adapter
        |
        +---- SeyPay
        +---- SwechAI
        +---- Core Workspace
        +---- Apolo Platform
```

### SeyPay

- Owns payment execution.
- Owns its payment ledger.
- CoreSite owns retail business records and CoreSite settlement records.
- Payment status reconciliation must be explicit.
- A timeout must not be interpreted automatically as proof of payment failure.

### SwechAI

- AI inference and related AI capabilities are accessed through explicit contracts.
- AI output must pass CoreSite validation and authorization.
- AI must not bypass business invariants.
- Usage metering and billing ownership remain **TBD**.

### Core Workspace and Apolo Platform

Integration boundaries and identity responsibilities must be documented through contracts.

The exact identity provider, service principal model, and trust establishment mechanism remain **TBD**.

Essential mall and retail operations must not depend on SwechAI or Core Workspace being available.

## 11. Crate Extraction Policy

### 11.1 Initial crate strategy

**Proposed:** Start with one application crate:

```text
apps/coresite-api
```

Do not create 15 domain crates at initialization.

### 11.2 When a new crate is justified

A module may be extracted into a crate only when there is evidence of one or more of the following:

1. It has a stable, independently governed API.
2. It needs compile-time dependency isolation.
3. It is reused by multiple applications without sharing business ownership.
4. It has an independent testing or release requirement.
5. It has a meaningful build or compilation boundary.
6. Its extraction reduces coupling rather than merely moving files.

Every extraction requires:

- A documented reason.
- A dependency graph review.
- An API ownership decision.
- A test migration plan.
- A decision on versioning and compatibility.

### 11.3 Crate categories

Potential future crate categories are **Proposed**, not immediate workspace members:

| Category | Potential responsibility | Status |
|---|---|---|
| Technical primitives | Stable IDs, time abstractions, small utilities | Proposed |
| Persistence adapters | Reusable technical database adapters, if justified | TBD |
| Integration contracts | Stable contracts shared across applications | TBD |
| Observability | Reusable telemetry configuration and adapters | TBD |
| Domain crates | Independently governed domain boundaries | TBD; not initial strategy |

Do not create a generic `common`, `core`, or `utils` crate that becomes a dumping ground for unrelated domain logic.

## 12. Testing Structure

### Unit tests

Place near the implementation they test.

Primary focus:

- Domain invariants.
- Value object validation.
- State transitions.
- Application use cases.
- Authorization decisions.

### Integration tests

Location:

```text
tests/
└── integration/
```

Focus:

- MySQL behavior.
- Transaction boundaries.
- Repository adapters.
- API behavior.
- Cross-domain contracts.
- External integration adapters.

### Architecture tests

Location:

```text
tests/
└── architecture/
```

Proposed checks:

- Domain modules do not import infrastructure modules from other domains.
- Domain modules do not depend on Axum or SQLx.
- Presentation handlers do not access repositories directly.
- Infrastructure implements inner-layer ports.
- Cross-domain interactions use approved contracts.
- Shared modules do not contain domain-owned business rules.

The specific architecture-testing library and enforcement method are **TBD**.

## 13. Naming and Visibility Conventions

**Proposed conventions:**

- Rust module names use `snake_case`.
- Types use `PascalCase`.
- Functions and variables use `snake_case`.
- Constants use `SCREAMING_SNAKE_CASE`.
- Prefer explicit names that identify domain responsibility.
- Avoid ambiguous names such as `Manager`, `Helper`, or `CommonService` without a precise responsibility.

Visibility rules:

- Default to private modules.
- Use `pub(crate)` for application-internal visibility.
- Use `pub` only for intentional contracts.
- Do not expose infrastructure implementation as a public domain API.

Detailed engineering conventions will be defined in `docs/engineering/engineering-standards.md`.

## 14. Implementation Sequence

| Step | Work | Dependency |
|---|---|---|
| 1 | Approve architecture and dependency rules | Phase B governance |
| 2 | Stabilize Cargo workspace and application bootstrap | Step 1 |
| 3 | Establish configuration, error handling and observability | Step 2 |
| 4 | Establish persistence adapter and migration strategy | Database decisions |
| 5 | Establish identity and authentication contracts | Identity decision |
| 6 | Implement authorization foundation | ADR-0006 decisions |
| 7 | Implement Organizations, Malls, Tenants and Leasing | Identity and authorization |
| 8 | Implement Stores, Catalog, Pricing and Inventory | Domain contracts |
| 9 | Implement POS and Sales | Retail invariants |
| 10 | Implement Refunds and Settlements | Financial workflows |
| 11 | Integrate SeyPay | Integration contracts |
| 12 | Implement Subscriptions and ecosystem integrations | Entitlement and integration decisions |
| 13 | Implement Reporting and production readiness | Source contracts and operational gates |

The sequence is **Proposed**. Do not begin a dependent implementation step while its required architecture decisions remain unresolved.

## 15. Architecture Risks

| Risk | Impact | Required control |
|---|---|---|
| Cross-domain repository access | Ownership and coupling violations | Contract-only access |
| Excessive crate splitting | Build complexity and artificial boundaries | Evidence-based extraction |
| Shared module expansion | Domain logic loses ownership | Restrict shared primitives |
| SQLx leakage into domain code | Infrastructure coupling | Adapter boundary |
| POS/Sales ambiguity | Incorrect sale lifecycle | Explicit commit contract |
| Payment timeout ambiguity | Duplicate or inconsistent payment effects | Reconciliation and idempotency |
| Authorization bypass | Cross-organization data exposure | Application-level enforcement |
| Reporting writes to operational records | Source-of-truth corruption | Read-model-only ownership |

## 16. Decision Register

| ID | Decision | Status |
|---|---|---|
| RWD-01 | One initial application crate | Proposed — Pending Approval |
| RWD-02 | Fifteen domain modules inside application crate | Proposed — Pending Approval |
| RWD-03 | Four logical Clean Architecture layers | Proposed — Pending Approval |
| RWD-04 | Standard layer name: Presentation Layer | Confirmed by owner |
| RWD-05 | Exact module visibility policy | Proposed |
| RWD-06 | Future crate extraction criteria | Proposed |
| RWD-07 | SQLx version and features | TBD |
| RWD-08 | Migration tooling | TBD |
| RWD-09 | Architecture test enforcement | TBD |
| RWD-10 | Exact physical persistence adapter layout | TBD |
| RWD-11 | Identity and service-principal contract | TBD |
| RWD-12 | Cross-domain contract versioning | TBD |
| RWD-13 | CI dependency-boundary enforcement | TBD |

No item in this register is Approved unless separately recorded in the relevant ADR or architecture decision record.

## 17. Acceptance Criteria

This document is ready for implementation approval only when:

- [ ] ADR-0001, ADR-0004, and related architecture documents use Presentation Layer consistently.
- [ ] The four logical layers and their dependency directions are approved.
- [ ] All 15 domain module boundaries are reviewed against the Domain Responsibility Matrix.
- [ ] Each cross-domain capability has an identified provider.
- [ ] No domain imports another domain's private persistence implementation.
- [ ] The initial Cargo workspace membership is approved.
- [ ] Crate extraction criteria are approved.
- [ ] SQLx and migration-tool decisions are recorded.
- [ ] Architecture tests or equivalent CI enforcement are defined.
- [ ] Identity and authorization integration boundaries are documented.
- [ ] POS, Sales, Refunds, and Settlements ownership boundaries are approved.
- [ ] SeyPay and SwechAI integration contracts have named owners.
- [ ] The implementation blueprint and dependency rules are consistent with this document.

Until these conditions are met, implementation readiness remains **Pending Approval**.

## 18. Change History

| Date | Change |
|---|---|
| 2026-12-24 | Initial Phase B draft created. |

---

**Final status:** Draft — Pending Approval.  
**Implementation authorization:** Not granted by this document alone.