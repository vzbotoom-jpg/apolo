# ADR-0005: CoreSite Integration Strategy

## 1. Document Metadata

| Field | Value |
|---|---|
| ADR ID | ADR-0005 |
| Title | CoreSite Integration Strategy |
| Status | Proposed |
| Decision Date | 2026-12-24 |
| Decision Owner | CoreSite Architecture |
| Scope | Internal and External Integration Architecture |
| Related ADRs | ADR-0001, ADR-0002, ADR-0003, ADR-0004 |

## 2. Context

CoreSite is an enterprise Mall and Retail Management SaaS platform built using a Domain-Oriented Modular Monolith architecture.

The platform contains multiple independently governed business domains and integrates with external systems within the Apolo ecosystem, including SeyPay and SwechAI.

These integrations require explicit communication contracts, reliable failure handling, security controls, and clear ownership boundaries.

Without a defined integration strategy, the system may develop tightly coupled modules, inconsistent event handling, duplicated business operations, and unreliable external integrations.

This ADR establishes the integration principles and technical strategy for CoreSite.

## 3. Decision Drivers

The integration architecture must:

- Preserve domain boundaries established in ADR-0004.
- Minimize unnecessary coupling.
- Support synchronous and asynchronous communication.
- Maintain reliable business state transitions.
- Support idempotent processing.
- Provide explicit API and event contracts.
- Secure external system communication.
- Support observability and operational troubleshooting.
- Avoid unnecessary distributed infrastructure.
- Allow future integration architecture evolution.

## 4. Architectural Decision

### 4.1 Integration Architecture

CoreSite shall use a contract-driven integration architecture.

Integration mechanisms must be selected according to business workflow requirements rather than technical preference alone.

The initial architecture shall prioritize:

- In-process application interfaces for internal domain communication.
- Synchronous API communication for operations requiring immediate responses.
- Asynchronous event communication for independently processed workflows.
- Explicit adapters for external systems.

### 4.2 Integration Categories

CoreSite integration is divided into:

| Category | Responsibility |
|---|---|
| Internal Domain Integration | Communication between CoreSite business domains |
| External API Integration | Communication with external applications and platforms |
| Event Integration | Publication and consumption of business events |
| Data Integration | Controlled data synchronization and analytical read models |
| Infrastructure Integration | Communication with databases, storage, and infrastructure services |

Each integration must have an identified owner and documented contract.

## 5. Internal Domain Integration

### 5.1 In-Process Communication

Internal domain communication shall initially use in-process application interfaces.

Domains must invoke published application capabilities rather than accessing another domain's internal repositories or implementation details.

The initial architecture does not require a message broker for internal communication.

### 5.2 Application Interfaces

Application interfaces must define:

- Operation responsibility.
- Input and output types.
- Validation requirements.
- Authorization requirements.
- Error semantics.
- Transaction expectations.
- Relevant business invariants.

Application interfaces must not expose internal persistence implementation details.

### 5.3 Dependency Management

Dependencies between domains must be explicit.

Circular domain dependencies must be avoided.

When two domains require mutual business coordination, the integration design must be reviewed to establish appropriate ownership and workflow coordination.

## 6. Synchronous Integration

### 6.1 Request-Response Communication

Synchronous communication shall be used when a caller requires an immediate result to continue its operation.

Examples include:

- Validating an organization context.
- Retrieving a published product price.
- Checking an operational business capability.
- Initiating a synchronous external API request when required by the business workflow.

### 6.2 Timeout Requirements

Every network-based synchronous integration must define:

- Connection timeout.
- Request timeout.
- Response handling.
- Cancellation behavior.
- Failure semantics.

Timeout values must be based on workload and service requirements.

Unbounded waiting is prohibited.

### 6.3 Retry Policy

Retries may be applied to transient failures when the operation is safe to retry.

Retry policies must define:

- Retryable failure categories.
- Maximum attempts.
- Backoff strategy.
- Overall deadline.
- Idempotency requirements.

Non-idempotent operations must not be retried without appropriate duplicate-prevention mechanisms.

### 6.4 Circuit Breaker

Circuit breakers may be introduced for external dependencies when failure isolation is required.

Their configuration must be based on observed failure patterns and operational requirements.

Circuit breakers must not replace proper timeout and error-handling mechanisms.

## 7. Asynchronous Integration

### 7.1 Event-Driven Communication

CoreSite may use asynchronous events for workflows that do not require an immediate response.

Events must represent meaningful business facts or explicitly defined integration commands.

Business events and commands must remain distinguishable.

### 7.2 Event Ownership

Every event must have:

- An owning domain.
- A documented event name.
- A defined schema.
- A unique event identifier.
- A schema version.
- An occurrence timestamp.
- Relevant correlation information.
- Documented delivery and processing expectations.

Events must not expose internal database structures or sensitive information unnecessarily.

### 7.3 Event Delivery

The event delivery mechanism must define:

- Delivery guarantees.
- Duplicate delivery behavior.
- Retry behavior.
- Failure handling.
- Dead-letter or equivalent recovery strategy.
- Event retention requirements.

Consumers must not assume that event delivery occurs exactly once.

### 7.4 Idempotent Consumers

Event consumers must safely handle duplicate delivery.

Consumers must define an idempotency strategy based on event identity and business operation requirements.

Repeated processing of the same event must not produce unintended duplicate business effects.

## 8. Transactional Messaging Patterns

### 8.1 Transactional Outbox

The Transactional Outbox pattern shall be considered for workflows requiring reliable coordination between database state changes and event publication.

When adopted:

- Business state changes and outbox records must be committed atomically within the owning database transaction.
- Event publication must occur outside the business transaction.
- Publication failures must be recoverable.
- Duplicate publication must be safely handled by consumers.
- Outbox processing must be observable.

The implementation mechanism and operational configuration remain subject to technical validation.

### 8.2 Inbox Pattern

An Inbox pattern may be implemented when reliable duplicate detection and event-consumption tracking are required.

The inbox record and relevant business processing must follow clearly defined transactional consistency requirements.

### 8.3 Event Ordering

Event ordering requirements must be defined per workflow.

The architecture must not assume global event ordering.

Where ordering is required, the event contract and delivery mechanism must define the relevant ordering scope.

## 9. External API Integration

### 9.1 Integration Adapters

External systems must be accessed through infrastructure adapters and explicit application ports.

Domain business logic must not depend directly on external HTTP clients, SDK implementations, or transport-specific response structures.

### 9.2 API Contracts

External API contracts must document:

- Endpoint responsibility.
- Authentication mechanism.
- Request and response structures.
- Error mapping.
- Timeout expectations.
- Retry requirements.
- Idempotency behavior.
- Version compatibility.
- Security requirements.

### 9.3 API Versioning

Public and partner-facing APIs must use an explicit versioning strategy.

Breaking changes require compatibility planning and a documented migration process.

### 9.4 External Failure Handling

External service failures must not silently corrupt CoreSite business state.

The integration layer must distinguish between:

- Transient failures.
- Permanent failures.
- Authentication failures.
- Validation failures.
- Timeout failures.
- Unknown or unexpected failures.

Recovery behavior must follow the business workflow's consistency requirements.

## 10. SeyPay Integration

### 10.1 Financial System Boundary

SeyPay owns payment execution and its payment ledger.

CoreSite owns its retail business records and workflows, including CoreSite settlement records within its responsibility.

This decision follows the financial ownership principles established in ADR-0003 and ADR-0004.

### 10.2 Payment Integration

CoreSite must communicate with SeyPay through explicitly documented API and event contracts.

Payment integration contracts must define:

- Payment initiation responsibility.
- Payment reference ownership.
- Payment status mapping.
- Idempotency requirements.
- Callback or event verification.
- Failure and timeout handling.
- Reconciliation responsibilities.

### 10.3 Payment State Management

CoreSite must not assume that an initiated payment is automatically successful.

Payment state transitions must be based on authenticated and validated responses or events from SeyPay.

Duplicate notifications must not create duplicate financial business effects.

### 10.4 Financial Reconciliation

CoreSite and SeyPay must maintain explicit reconciliation contracts.

Reconciliation must identify:

- Corresponding financial references.
- Expected financial states.
- Unmatched records.
- Discrepancies.
- Recovery responsibilities.
- Audit requirements.

CoreSite must not silently modify SeyPay-owned financial ledger records.

## 11. SwechAI Integration

### 11.1 AI Service Boundary

SwechAI is an external AI platform within the Apolo ecosystem.

CoreSite must access SwechAI through explicit integration contracts.

### 11.2 AI Request and Response Contracts

AI integration contracts must define:

- Request identity.
- Organization and project context where applicable.
- Model or capability identification.
- Input validation.
- Token and usage accounting responsibilities.
- Response structure.
- Timeout and failure behavior.
- Audit and correlation requirements.

### 11.3 AI-Assisted Operations

AI-generated recommendations or outputs must not automatically authorize or execute sensitive CoreSite business operations.

CoreSite must independently enforce business rules, authorization, validation, and applicable approval workflows.

### 11.4 AI Integration Security

Sensitive data must be handled according to approved data classification and disclosure policies.

Secrets, credentials, and unrestricted internal database access must not be exposed to AI services.

## 12. Security Requirements

All integrations must follow security principles appropriate to their communication boundaries.

Requirements include:

- Authentication of external callers and services.
- Authorization of protected operations.
- Least-privilege access.
- Secure secret management.
- Transport security for network communication.
- Input validation.
- Protection against replay and duplicate processing where relevant.
- Verification of external callbacks and events.
- Audit logging for security-sensitive operations.

Internal integration must not be treated as automatically authorized solely because it occurs within the same process.

## 13. Observability

Integration workflows must support:

- Structured logging.
- Distributed tracing where applicable.
- Correlation identifiers.
- Request and event identifiers.
- Latency measurements.
- Failure classification.
- Retry metrics.
- Event processing metrics.
- External dependency availability monitoring.

Sensitive information and credentials must not be written to logs.

## 14. Resilience and Recovery

Integration components must define recovery behavior appropriate to their business criticality.

Requirements include:

- Bounded timeouts.
- Controlled retries.
- Idempotent processing.
- Failure isolation.
- Recoverable event publication.
- Observable processing failures.
- Documented operational recovery procedures.

Financial and transaction-related integrations require stronger consistency and reconciliation controls than non-critical analytical integrations.

## 15. Testing Requirements

Integration testing must cover:

- Application interface contracts.
- API request and response contracts.
- Authentication and authorization.
- Timeout behavior.
- Retry behavior.
- Duplicate request handling.
- Duplicate event handling.
- Event schema compatibility.
- Outbox and inbox behavior where implemented.
- External service failure scenarios.
- Payment reconciliation workflows.
- AI integration validation.
- Cross-domain boundary enforcement.

Tests must include failure scenarios rather than only successful communication paths.

## 16. Consequences

### Positive Consequences

- Explicit integration ownership.
- Reduced coupling.
- Better failure isolation.
- More reliable asynchronous workflows.
- Improved integration security.
- Better observability.
- Controlled future architectural evolution.

### Negative Consequences

- Additional contract design and maintenance.
- Increased testing requirements.
- Operational complexity for asynchronous messaging.
- Additional recovery and reconciliation workflows.

### Trade-offs

CoreSite prioritizes explicit contracts, controlled failure handling, and domain independence over unrestricted internal communication and premature distributed infrastructure.

## 17. Open Decisions

The following implementation decisions require further technical evaluation:

- Event transport technology.
- Message broker selection, if required.
- Transactional Outbox implementation.
- Inbox implementation.
- Event retention and replay strategy.
- Dead-letter handling.
- Event schema registry requirements.
- API authentication standards.
- External API rate-limit handling.
- Retry and timeout defaults.
- Circuit breaker implementation.
- Integration monitoring and alerting.
- SeyPay API and event contract details.
- SwechAI API and usage-accounting contract details.

Each decision must have an assigned owner, technical evaluation, and target milestone.

Open implementation decisions may remain unresolved at proposal stage. Production capabilities must not be approved until their required decisions have been resolved.

## 18. Acceptance Criteria

This ADR may be accepted when:

- Internal integration principles are documented.
- Synchronous and asynchronous communication boundaries are defined.
- Domain event ownership is explicit.
- Delivery and duplicate-processing requirements are documented.
- External integration principles are established.
- SeyPay integration ownership is consistent with ADR-0003 and ADR-0004.
- SwechAI integration responsibilities are defined.
- Security and observability requirements are documented.
- Failure handling and recovery principles are defined.
- Open decisions have assigned owners and follow-up milestones.
- Architecture review has been completed.

## 19. References

- ADR-0001: CoreSite System Architecture.
- ADR-0002: CoreSite Rust Technology Stack.
- ADR-0003: CoreSite Database Selection.
- ADR-0004: CoreSite Domain Boundaries.

## 20. Change History

| Date | Change |
|---|---|
| 2026-12-24 | Initial proposal for CoreSite integration strategy. |