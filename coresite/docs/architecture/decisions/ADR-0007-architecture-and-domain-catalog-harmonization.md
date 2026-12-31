# ADR-0007 --- architecture-and-domain-catalog-harmonization

**Purpose:** Targeted amendment proposal for terminology and
domain-boundary references.\
**Status:** Draft — terminology decision confirmed; domain catalog harmonization pending review.

## 1. Canonical architecture-layer terminology

### Confirmed terminology decision

CoreSite shall use the following Clean Architecture layer terminology
consistently across architecture documentation and implementation:

1.  **Domain Layer** --- business entities, value objects, domain
    services, domain policies, and domain events. It must not depend on
    application, infrastructure, or transport frameworks.
2.  **Application Layer** --- use cases, application services,
    input/output ports, workflow orchestration, transaction
    coordination, and application-level authorization enforcement.
3.  **Infrastructure Layer** --- implementations of persistence,
    external integrations, messaging, clocks, cryptography, and other
    technical ports.
4.  **Presentation Layer** --- inbound transport adapters such as HTTP
    routes/handlers, request and response DTOs, transport validation,
    authentication middleware, and mapping application outcomes to
    protocol responses.

The Presentation Layer is an inbound adapter. It may perform
transport-level validation and early authentication/context checks, but
it must not be the only enforcement point for protected business
capabilities. Application use cases must enforce authorization before
executing protected operations.

The term **Interface Layer** shall not be used as a synonym for
Presentation Layer in the architecture layer model. The term *interface*
may still be used generically for an application port or
programming-language interface where context makes its meaning explicit.

## 2. Domain catalog and responsibility references

The 15 domains listed in this ADR are the canonical initial domain
catalog:

1.  Organizations
2.  Malls
3.  Tenants
4.  Leasing
5.  Stores
6.  Catalog
7.  Inventory
8.  Pricing
9.  POS
10. Sales
11. Refunds
12. Settlements
13. Customers
14. Subscriptions
15. Reporting

The catalog identifies bounded business responsibilities; it does not
require one Rust crate per domain at the beginning. Domain modules may
initially reside within the application crate, provided dependency
direction, data ownership, and application contracts remain enforceable.

Detailed entity ownership, state-machine authority, commands, queries,
events, and cross-domain dependencies shall be maintained in the
**Domain Responsibility Matrix**. The matrix supplements this ADR and
must not silently override an approved ADR. Any material change to a
domain's ownership requires review of ADR-0004 and affected ADRs.

## 3. Domain data ownership and cross-domain access

Each operational business record shall have one authoritative owning
domain. A domain may expose documented application capabilities and read
contracts, but other domains must not directly access its internal
repositories, persistence models, or tables as an informal integration
mechanism.

Cross-domain reads must use an explicitly documented application query
contract or an approved read model. Cross-domain writes must be
requested through the owning domain's application capability. A shared
physical database does not imply shared domain ownership.

Reporting may own derived read models, but it does not become the
authoritative owner of operational sales, refund, inventory, payment, or
settlement records.

## 4. Cross-domain workflows

A workflow spanning multiple domains must identify: - The application
workflow/orchestration owner. - The domain that owns each business state
transition. - The transaction boundary for each domain-owned write. -
Commands and expected outcomes. - Events emitted after committed state
changes. - Retry, idempotency, and failure/compensation behavior where
applicable.

A single application workflow may coordinate multiple domain
capabilities. This does not transfer ownership of their records to the
orchestrating domain. Cross-domain database transactions are exceptions
requiring explicit review.

## 5. Ecosystem boundaries

CoreSite owns its retail business records and its settlement records.
SeyPay owns payment execution and its payment ledger. The Domain
Responsibility Matrix and integration contracts must preserve this
distinction and define references/reconciliation without duplicating
SeyPay's ledger.

SwechAI is accessed through explicit integration contracts. AI-generated
outputs remain untrusted inputs to CoreSite business workflows and must
not bypass CoreSite validation, authorization, audit, or domain
invariants.

## 6. Change history proposal

  -----------------------------------------------------------------------
  Date                                Change
  ----------------------------------- -----------------------------------
  2026-12-24                          Proposed harmonization of
                                      architecture-layer terminology and
                                      reference to the Domain
                                      Responsibility Matrix. Not yet
                                      applied or accepted.

  -----------------------------------------------------------------------
