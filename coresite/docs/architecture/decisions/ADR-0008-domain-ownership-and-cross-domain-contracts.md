# ADR-0008 --- domain-ownership-and-cross-domain-contracts
**Purpose:** Targeted amendment proposal for domain ownership and
cross-domain contracts.\
**Status:** Draft for review; not applied to the repository.

## 1. Canonical layer terminology

Use **Domain Layer**, **Application Layer**, **Infrastructure Layer**,
and **Presentation Layer** consistently. Presentation is an inbound
adapter for HTTP and other external delivery mechanisms. It may perform
early authentication and transport checks but does not replace
authorization enforcement in application capabilities.

## 2. Domain ownership rule

Each domain is the sole authoritative owner of its operational business
records and lifecycle transitions, unless an explicitly reviewed
exception is documented.

A domain may expose: - Application commands/capabilities for
state-changing operations. - Application query contracts for authorized
reads. - Domain events for facts that have occurred within its
boundary. - Integration events only where an external boundary has a
documented need for a stable published contract.

A consumer must not depend on another domain's internal repository, ORM
model, table layout, or private domain implementation.

## 3. Clarifications for adjacent domains

The following rules are proposed clarifications. They should be accepted
only after domain-owner review.

### 3.1 Organizations, Malls, Tenants, Leasing, and Stores

-   Organizations owns organization identity, organization type, and
    organization lifecycle.
-   Malls owns mall-specific business identity and mall operational
    configuration.
-   Tenants owns tenant-specific business identity and tenant lifecycle.
-   Leasing owns leasing/occupancy agreements and their lifecycle,
    linking a Mall and a Tenant where the agreement permits.
-   Stores owns store identity and store operational lifecycle,
    including its documented relationship to a Tenant and, where
    applicable, a Mall/location.
-   A Mall Organization and a Tenant Organization remain independent
    organizations. Leasing does not create a parent-child organization
    hierarchy.
-   A Store must reference its owning Tenant and relevant mall/location
    context; it must not duplicate the Tenant Organization's identity or
    become an alternative organization record.

### 3.2 Catalog, Pricing, and Inventory

-   Catalog owns product/service identity and descriptive attributes.
-   Pricing owns price lists, pricing rules, and price calculation
    policy.
-   Inventory owns stock quantities, stock movements, reservations, and
    stock-related invariants.
-   A price change must not mutate Catalog identity.
-   A stock movement must be performed through Inventory-owned
    capabilities.

### 3.3 POS and Sales

-   POS owns checkout/session workflow, cart/line validation
    orchestration, tender/payment initiation coordination, and checkout
    completion workflow.
-   Sales owns the authoritative sale record and its post-checkout
    business lifecycle.
-   POS requests sale creation/commit through a Sales application
    capability. POS must not directly write Sales persistence.
-   The exact point at which a sale becomes committed, and how payment
    outcome affects that transition, must be specified in the POS/Sales
    workflow contract.

### 3.4 Refunds and Settlements

-   Refunds owns refund requests, eligibility, approval, execution
    status as represented by CoreSite, and refund lifecycle.
-   Settlements owns CoreSite settlement records, settlement
    calculation/reconciliation lifecycle, and settlement adjustments.
-   Settlements may record the financial impact/reference of a refund,
    but it must not become a second authoritative refund record.
-   SeyPay remains authoritative for its payment execution and payment
    ledger. CoreSite records references and reconciled business outcomes
    according to the SeyPay contract.

### 3.5 Customers and identity

-   Customers owns customer profile and customer-domain
    classifications/relationships.
-   Authentication identity and organization membership are owned by the
    identity/authorization capability, not by the customer profile.
-   A customer profile does not automatically imply an authenticated
    principal, employee identity, or organization membership.
-   The exact customer-category semantics remain subject to ADR-0006
    clarification.

### 3.6 Subscriptions and Reporting

-   Subscriptions owns subscription lifecycle and CoreSite entitlement
    state.
-   Entitlement evaluation is distinct from identity authorization.
-   Reporting owns derived read models and reporting projections. It
    does not own or mutate source operational transactions.
-   Each reporting projection must document source domains,
    refresh/update mechanism, consistency expectation, and
    access-control policy.

## 4. Commands, domain events, and integration events

Use these terms distinctly:

-   **Command:** request to perform an operation; it may be rejected.
-   **Domain Event:** immutable fact that a domain state change
    occurred.
-   **Integration Event:** versioned published contract intended for a
    consumer outside the producer's internal domain boundary.

Not every domain event should be published as an integration event.
Event publication must follow explicit ownership, data-minimization,
versioning, and consumer requirements. Outbox/Inbox lifecycle and
delivery guarantees are governed by ADR-0005.

## 5. Shared technical components

Shared crates/modules may contain technical primitives, cross-cutting
infrastructure, and stable shared contracts where justified. They must
not become a dumping ground for domain entities, business rules, or
domain-specific persistence logic.

## 6. Domain Responsibility Matrix

The companion document
`docs/architecture/domain-responsibility-matrix.md` records the proposed
initial ownership map. It is a supporting architecture artifact, not an
independent approval to change domain boundaries.

## 7. Change history proposal

  -----------------------------------------------------------------------
  Date                                Change
  ----------------------------------- -----------------------------------
  2026-12-24                          Proposed clarification of domain
                                      ownership, adjacent-domain
                                      responsibilities, and event
                                      terminology. Not yet applied or
                                      accepted.

  -----------------------------------------------------------------------
