# ADR-0006: CoreSite Authorization Architecture

## 1. Document Metadata

| Field | Value |
|---|---|
| ADR ID | ADR-0006 |
| Title | CoreSite Authorization Architecture |
| Status | Proposed |
| Decision Date | 2026-12-24 |
| Decision Owner | CoreSite Architecture |
| Scope | Identity Authorization, RBAC, ABAC, Permission Management |
| Related ADRs | ADR-0001, ADR-0002, ADR-0003, ADR-0004, ADR-0005 |

## 2. Context

CoreSite is an enterprise Mall and Retail Management SaaS platform built using a Domain-Oriented Modular Monolith architecture.

The platform serves multiple independent organizations, including Mall Organizations and Tenant Organizations, with different operational responsibilities and authorization requirements.

CoreSite requires an authorization architecture capable of enforcing access based on:

- Identity and authentication state.
- Organization membership.
- Assigned roles.
- Canonical permissions.
- Resource ownership and scope.
- Contextual attributes.
- Business and security policies.

A simple role-based authorization mechanism is insufficient for all enterprise scenarios because users may operate across different organizations, malls, stores, and business contexts.

The authorization architecture must also prevent privilege escalation, unauthorized cross-organization access, and inappropriate access to financial or operational resources.

## 3. Decision Drivers

The authorization architecture must:

- Support enterprise RBAC and ABAC.
- Establish one global standard role catalog.
- Enforce organization-specific role assignment policies.
- Use a centralized canonical permission registry.
- Support organization and resource-level authorization.
- Enforce least privilege and deny-by-default.
- Prevent unauthorized role grants and privilege escalation.
- Support separation of duties.
- Provide auditable authorization decisions.
- Separate authorization from subscription entitlements.
- Support secure identity and authorization evolution.
- Remain compatible with the Rust application architecture.

## 4. Architectural Decision

### 4.1 Hybrid RBAC and ABAC

CoreSite shall implement a hybrid Role-Based Access Control (RBAC) and Attribute-Based Access Control (ABAC) authorization model.

RBAC determines the permissions associated with an assigned role.

ABAC evaluates contextual attributes and policies, including:

- Active identity.
- Organization membership.
- Organization type.
- Resource ownership.
- Resource scope.
- Operational context.
- Resource state.
- Applicable security policies.

A role assignment alone does not automatically authorize access to every resource.

### 4.2 Centralized Authorization Governance

CoreSite shall maintain:

- A global standard role catalog.
- A canonical permission registry.
- An explicit role-permission matrix.
- Organization-specific role grant policies.
- Resource-scope policies.
- Centralized authorization evaluation rules.

Authorization decisions must be enforced server-side.

### 4.3 Deny-by-Default

Access must be denied unless all applicable authorization requirements are satisfied.

Missing, invalid, expired, revoked, or insufficient authorization context must not result in access being granted.

Wildcard permission grants and unrestricted privilege bypasses must not be used as ordinary authorization mechanisms.

## 5. Global Role Catalog

### 5.1 Standard Role Catalog

CoreSite shall maintain one global catalog containing 36 standard role entries.

The catalog is a standard authorization reference. It does not require every organization to assign or use every available role.

### 5.2 Platform Roles

The five Platform roles are:

1. Super Admin
2. Platform Admin
3. Support Admin
4. Compliance Admin
5. Billing Administrator

These roles are reserved for authorized CoreSite platform operations.

They must not be assignable by Mall Organizations or Tenant Organizations.

### 5.3 Mall Management Roles

The ten Mall Management roles are:

1. Mall Owner
2. Mall Administrator
3. Mall Operator
4. Mall Manager
5. Tenant Relations Manager
6. Leasing Manager
7. Mall Finance Manager
8. Mall Security Manager
9. Facility Manager
10. Mall Auditor

These roles are assignable only within the permitted Mall Organization context.

### 5.4 Tenant Roles

The seven Tenant roles are:

1. Tenant Owner
2. Tenant Administrator
3. Tenant Manager
4. Tenant Finance Manager
5. Tenant Accountant
6. Tenant Auditor
7. Brand Manager

These roles are assignable only within the permitted Tenant Organization context.

### 5.5 Store Operations Roles

The ten Store Operations roles are:

1. Store Manager
2. Assistant Store Manager
3. POS Operator
4. Inventory Manager
5. Warehouse Manager
6. Product Manager
7. Pricing Manager
8. Customer Service
9. Shift Supervisor
10. Refund Administrator

These roles are assigned within permitted Tenant Organization and store operational scopes.

### 5.6 Customer Categories

The four Customer categories are:

1. Guest Customer
2. Registered Customer
3. Loyalty Member
4. Business Customer

Customer categories represent customer identity or classification.

They are not ordinary organizational role grants and must not be treated as substitutes for employee or platform authorization roles.

## 6. Organization and Role Assignment Boundaries

### 6.1 Independent Organization Model

Mall Organizations and Tenant Organizations are independent organizational entities.

Their business relationship is established through leasing and occupancy arrangements, not through an assumed parent-child organizational hierarchy.

### 6.2 Organization-Specific Role Eligibility

Role assignment must follow organization type and permitted authority.

| Organization Context | Permitted Role Catalog |
|---|---|
| CoreSite Platform | 5 Platform roles |
| Mall Organization | 10 Mall Management roles |
| Tenant Organization | 7 Tenant roles and 10 Store Operations roles |
| Customer Identity | 4 Customer categories |

A role must not be assigned outside its permitted organization context.

### 6.3 Role Grant Authority

Role grants must validate:

- Granting actor identity.
- Granting actor authority.
- Target identity.
- Target organization membership.
- Organization type.
- Role eligibility.
- Applicable resource scope.
- Grant validity period.
- Separation-of-duties restrictions.

An actor must not grant privileges beyond their own authorized grant authority.

### 6.4 Role Revocation

Role assignments must support explicit revocation.

Revocation must take effect according to the system's authorization consistency requirements and must be auditable.

Expired and revoked assignments must not authorize protected operations.

## 7. Canonical Permission Architecture

### 7.1 Permission Registry

CoreSite shall maintain a centralized canonical permission registry.

Each permission must have:

- A unique stable identifier.
- A canonical permission key.
- A domain or functional ownership classification.
- An operation or capability definition.
- A documented resource scope.
- A lifecycle status.

Permission identifiers must be stable and must not be derived implicitly from display names.

### 7.2 Permission Naming

Permission keys must follow a consistent naming convention.

The naming convention must clearly identify:

- Business domain.
- Resource or capability.
- Permitted operation.

Examples of conceptual permission keys:

- `organizations.read`
- `organizations.update`
- `stores.read`
- `pos.transactions.create`
- `refunds.approve`
- `settlements.reconcile`

These examples do not constitute the final permission registry.

### 7.3 Role-Permission Matrix

Role permissions must be defined through an explicit role-permission matrix.

The matrix must document:

- Role identifier.
- Permission identifier.
- Grant status.
- Applicable scope.
- Relevant restrictions.
- Approval or separation-of-duties requirements.

Roles must not automatically receive every registered permission.

### 7.4 Permission Ownership

Business domains own their business capabilities and must define the authorization requirements associated with those capabilities.

The centralized authorization architecture governs permission registration, role assignment, policy evaluation, and enforcement consistency.

## 8. ABAC and Contextual Authorization

### 8.1 Attribute-Based Evaluation

ABAC policies must evaluate applicable identity, organization, resource, and contextual attributes.

Attributes may include:

- Identity status.
- Membership status.
- Organization identifier.
- Organization type.
- Assigned role.
- Resource owner.
- Mall identifier.
- Tenant identifier.
- Store identifier.
- Resource state.
- Operational context.

Only trusted and validated attributes may influence authorization decisions.

### 8.2 Resource Ownership

Authorization must validate whether the requested resource belongs to or is accessible within the active organization and permitted resource scope.

Knowledge of a resource identifier must not grant access to that resource.

### 8.3 Resource Scope

CoreSite must support resource scopes appropriate to its business architecture, including:

- Platform scope.
- Organization scope.
- Mall scope.
- Tenant scope.
- Store scope.
- Individual resource scope.

The applicable scope must be evaluated for every protected operation.

### 8.4 Active Organization Context

When an identity belongs to multiple organizations, authorization must evaluate the explicitly established active organization context.

Membership in one organization must not automatically grant access to another organization.

## 9. Authorization Evaluation

### 9.1 Evaluation Requirements

Every protected application capability must evaluate authorization before performing the protected business operation.

The evaluation must consider:

1. Authenticated principal.
2. Active identity status.
3. Active organization context.
4. Valid membership.
5. Assigned role.
6. Required canonical permission.
7. Resource ownership and scope.
8. Applicable ABAC policies.
9. Separation-of-duties restrictions.
10. Relevant business constraints.

### 9.2 Authorization Decision

Authorization evaluation must produce an explicit decision.

Supported conceptual outcomes include:

- Permit.
- Deny.
- Indeterminate or policy evaluation failure.

Indeterminate decisions must not be treated as permission grants.

### 9.3 Server-Side Enforcement

Authorization must be enforced by trusted server-side application components.

Frontend visibility, route hiding, client-side role checks, and UI restrictions are not security boundaries.

### 9.4 Sensitive Operations

Financial, settlement, refund, privileged administration, and other sensitive operations require operation-specific authorization.

A general permission to access a module must not automatically authorize every operation within that module.

## 10. Separation of Duties

### 10.1 Financial Separation

Financial permissions must follow explicit separation-of-duties policies.

Sensitive operations may require different actors for initiation, approval, execution, and reconciliation.

### 10.2 Privileged Operations

Privileged operations must follow restricted authorization policies.

Platform-level authority must remain separate from ordinary Mall and Tenant operational authority.

### 10.3 Self-Privilege Escalation

Users must not grant themselves additional privileges or bypass required approval processes.

Role grant and privilege escalation attempts must be subject to authorization and audit controls.

## 11. Subscription and Feature Entitlement Separation

### 11.1 Independent Responsibilities

Subscription entitlements and authorization are separate control mechanisms.

Authorization determines whether an identity may perform an operation.

Subscription entitlements determine whether a subscribed organization has access to a particular product feature or service capability.

### 11.2 Enforcement

A protected operation requiring both authorization and a subscription entitlement must satisfy both controls.

A valid subscription must not grant permissions to an otherwise unauthorized identity.

A valid permission must not bypass a required subscription entitlement.

### 11.3 Independent Policy Evaluation

Subscription state and authorization state must be evaluated through their respective application capabilities.

Neither system may silently replace the responsibilities of the other.

## 12. Authentication and Identity Boundaries

Authentication and authorization are separate security responsibilities.

Authentication establishes the identity and validity of the principal.

Authorization evaluates the principal's permitted actions and resource scope.

Authorization must not rely solely on unverified client-provided identity, organization, role, or permission claims.

Changes to membership, role assignments, revocation, and identity status must be reflected according to defined authorization consistency and token/session invalidation requirements.

## 13. Application Architecture and Enforcement

### 13.1 Application Layer

Protected application capabilities must enforce authorization before executing sensitive business operations.

Authorization checks must be associated with the requested capability and resource context.

### 13.2 Domain Boundaries

Business domains must not access another domain's internal authorization implementation or persistence structures.

Cross-domain authorization requirements must use explicitly defined application interfaces and shared authorization contracts.

### 13.3 Infrastructure Layer

Infrastructure components may provide persistence, identity verification, policy data retrieval, and supporting authorization mechanisms.

Infrastructure implementation details must not define business authorization policy independently.

### 13.4 Presentation Layer

HTTP middleware and route-level guards may provide early authorization checks.

They must not replace application-level enforcement for protected business capabilities.

## 14. Data Ownership and Persistence

Authorization data must have explicit ownership and persistence boundaries.

The architecture must define ownership for:

- Role definitions.
- Permission definitions.
- Role-permission assignments.
- Identity memberships.
- Role grants.
- Resource scopes.
- Authorization policies.
- Authorization audit records.

Each persistent record must have a clear owning component or domain.

Cross-domain access must follow ADR-0003 and ADR-0004.

Database constraints, indexes, transaction boundaries, and migration procedures must preserve authorization integrity.

## 15. Audit and Security Monitoring

Authorization-sensitive activities must be auditable.

Audit records should capture relevant information, including:

- Actor identity.
- Target identity or resource.
- Organization context.
- Requested capability.
- Authorization outcome.
- Relevant role or permission context.
- Timestamp.
- Correlation identifier.
- Reason or policy reference where appropriate.

Sensitive credentials, secrets, and unnecessary personal data must not be recorded.

Security monitoring must support detection of:

- Unauthorized access attempts.
- Privilege escalation attempts.
- Invalid role grants.
- Cross-organization access attempts.
- Repeated authorization failures.
- Sensitive permission changes.

## 16. Legacy Authorization Migration

### 16.1 Legacy Role Exclusion

The following legacy role names must not remain as target authorization roles:

- `admin`
- `seller`
- `staff`
- `developer`

They must not be retained as universal or unrestricted authorization roles.

### 16.2 Explicit Migration Mapping

Legacy identities and assignments must be evaluated through explicit migration rules.

Migration must not automatically translate legacy role names into unrestricted target privileges.

Each migrated assignment must validate:

- Identity ownership.
- Organization membership.
- Organization type.
- Target role eligibility.
- Permission mapping.
- Resource scope.
- Conflicting or excessive privileges.

### 16.3 Unmapped Assignments

Unmapped, ambiguous, or invalid legacy assignments must not receive automatic authorization grants.

They must be handled through an explicit review and remediation process.

### 16.4 Migration Verification

Migration must include validation, reconciliation, auditability, and rollback planning appropriate to the migration stage.

## 17. Testing Requirements

Authorization testing must cover:

- Canonical permission registry validation.
- Role-permission matrix validation.
- Organization-specific role eligibility.
- Role grant and revocation.
- Active membership validation.
- Cross-organization isolation.
- Resource ownership and scope.
- ABAC policy evaluation.
- Deny-by-default behavior.
- Privilege escalation prevention.
- Separation-of-duties enforcement.
- Subscription and authorization separation.
- Sensitive operation authorization.
- Legacy migration mapping.
- Authorization audit records.
- Concurrent role and membership changes.

Tests must include negative and adversarial scenarios, not only successful authorization paths.

## 18. Observability and Operations

Authorization operations must support:

- Structured audit events.
- Authorization failure metrics.
- Role grant and revocation monitoring.
- Policy evaluation failure monitoring.
- Privileged operation monitoring.
- Correlation identifiers.
- Operational investigation procedures.

Sensitive authorization context must be protected from unnecessary exposure in logs and telemetry.

## 19. Consequences

### Positive Consequences

- Consistent enterprise authorization governance.
- Explicit organization-specific role boundaries.
- Stronger resource-level access control.
- Reduced privilege escalation risk.
- Improved financial separation of duties.
- Better cross-organization isolation.
- Auditable authorization decisions.
- Clear separation between subscription and authorization.

### Negative Consequences

- More complex authorization evaluation.
- Additional role and permission governance.
- Increased testing requirements.
- Additional migration and operational controls.
- More complex management of contextual attributes and resource scopes.

### Trade-offs

CoreSite prioritizes explicit authorization boundaries, least privilege, and resource-level security over unrestricted role grants and simplified permission checks.

## 20. Open Decisions

The following implementation decisions require further technical evaluation:

- Canonical permission registry implementation.
- Final permission catalog and naming convention.
- ABAC policy evaluation implementation.
- Role and membership persistence model.
- Authorization cache strategy and invalidation.
- Session and token revocation behavior.
- Authorization consistency requirements.
- Policy administration interfaces.
- Audit retention and access policies.
- Privileged access review procedures.
- Exact database schema and migration strategy.
- Authorization performance benchmarks.

Each decision must have an assigned owner, evaluation criteria, and target milestone.

Unresolved implementation decisions may remain open while this ADR is Proposed. Required security decisions must be resolved before production approval.

## 21. Acceptance Criteria

This ADR may be accepted when:

- The hybrid RBAC and ABAC model is approved.
- The 36-entry standard role catalog is documented.
- Organization-specific role eligibility is established.
- Customer categories are separated from ordinary organizational role grants.
- The canonical permission registry governance is defined.
- Role-permission matrix requirements are documented.
- Resource-scope and ownership policies are established.
- Authorization enforcement boundaries are explicit.
- Separation-of-duties requirements are documented.
- Subscription entitlements are separated from authorization.
- Legacy role migration restrictions are established.
- Audit and security monitoring requirements are documented.
- Testing requirements cover both permitted and denied operations.
- Consistency with ADR-0001 through ADR-0005 has been reviewed.
- Architecture and security reviews have been completed.

## 22. References

- ADR-0001: CoreSite System Architecture.
- ADR-0002: CoreSite Rust Technology Stack.
- ADR-0003: CoreSite Database Selection.
- ADR-0004: CoreSite Domain Boundaries.
- ADR-0005: CoreSite Integration Strategy.

## 23. Change History

| Date | Change |
|---|---|
| 2026-12-24 | Initial recreated proposal for CoreSite authorization architecture. |