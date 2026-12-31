# Architecture Consistency Remediation Register

**Project:** CoreSite — Apolo Inc.  
**Phase:** Phase 0 — Architecture Readiness  
**Status:** Initial Baseline — Pending Validation  
**Document Owner:** CoreSite Architecture  
**Scope:** Architecture documentation, domain ownership, integration contracts, security architecture, engineering standards, and repository architecture consistency.

## 1. Purpose

This register tracks architecture inconsistencies, unresolved decisions, documentation gaps, and verification requirements that must be addressed before Phase 1 implementation is authorized.

The register is the authoritative tracking document for Phase 0 remediation.

## 2. Remediation Status Definitions

| Status | Meaning |
|---|---|
| Open | Finding identified; remediation not completed. |
| In Progress | Remediation work has started. |
| Pending Decision | Requires an explicit architecture or domain-owner decision. |
| Pending Validation | Proposed correction exists but has not been independently validated. |
| Remediated | Required correction has been applied. |
| Verified | Correction has passed its defined verification criteria. |
| Accepted Risk | Explicitly accepted by an authorized decision owner, with rationale. |
| Deferred | Formally deferred with owner, reason, and target milestone. |

A finding must not be marked Verified solely because documentation has been edited.

## 3. Initial Findings

| ID | Finding | Priority | Primary References | Initial Status |
|---|---|---|---|---|
| ARC-001 | ADR decision status and cross-document consistency | P1 | ADR-0001–0008 | Open |
| ARC-002 | Domain ownership and boundaries | P0 | ADR-0004, DRM, ADR-0008 | Open |
| ARC-003 | POS–Sales–SeyPay transaction contract | P0 | ADR-0005, DRM | Pending Decision |
| ARC-004 | Refund–Settlements–SeyPay reconciliation | P0 | ADR-0005, DRM | Pending Decision |
| ARC-005 | Identity and authentication ownership | P0 | ADR-0006, DRM, ADR-0008 | Pending Decision |
| ARC-006 | Authorization and resource-scope enforcement | P0 | ADR-0006, security documentation | Pending Decision |
| ARC-007 | Domain event and integration event distinction | P1 | ADR-0005, DRM | Open |
| ARC-008 | Outbox, Inbox, delivery, retry, and replay policy | P1 | ADR-0005 | Open |
| ARC-009 | Catalog, Pricing, tax, discount, and promotion ownership | P1 | DRM | Pending Decision |
| ARC-010 | Stores and Inventory ownership, location, and reservation | P1 | DRM | Pending Decision |
| ARC-011 | Subscription entitlements and SwechAI usage metering | P1 | ADR-0005, DRM | Pending Decision |
| ARC-012 | Audit and security event ownership | P1 | DRM, Engineering Standards | Open |
| ARC-013 | Physical schema ownership and cross-domain FK policy | P1 | ADR-0003, DRM | Pending Decision |
| ARC-014 | Reporting freshness, rebuild, and recovery | P2 | ADR-0005, DRM | Open |
| ARC-015 | Engineering Standards governance and evidence requirements | P1 | Engineering Standards | Open |
| ARC-016 | Dependency rules and architecture guard consistency | P1 | ADR-0007, Dependency Rules | Open |
| ARC-017 | API contracts, versioning, errors, timeout, and retry | P1 | ADR-0005, API Architecture | Open |
| ARC-018 | Secrets, observability, backup, and incident response | P2 | Security and Operations documentation | Open |

## 4. Finding Record Requirements

Every finding must contain:

- Finding ID.
- Description and impact.
- Severity and priority.
- Evidence and source references.
- Affected documents and architectural components.
- Required decision.
- Decision owner.
- Remediation owner.
- Dependencies.
- Proposed remediation.
- Acceptance criteria.
- Verification evidence.
- Current status.
- Resolution date.

## 5. Phase 0 Workstreams

| Workstream | Scope | Exit Requirement |
|---|---|---|
| WS-01 | Architecture decision consistency | ADR references and statuses agree. |
| WS-02 | Domain ownership | Every operational entity and state machine has an authoritative owner. |
| WS-03 | Transaction and financial integration | Critical workflows and failure semantics are approved. |
| WS-04 | Identity and authorization | Identity, authentication, authorization, and entitlements have explicit boundaries. |
| WS-05 | Integration architecture | Commands, queries, events, and delivery contracts are distinguished. |
| WS-06 | Data architecture | Database ownership, schema boundaries, and persistence rules are approved. |
| WS-07 | Engineering standards | Standards have owners, approval states, and verification criteria. |
| WS-08 | Architecture validation | Cross-document and repository consistency checks pass. |

## 6. Phase 0 Exit Criteria

Phase 0 may be declared complete only when:

1. All P0 findings are Verified or explicitly accepted as risks by authorized decision owners.
2. No unresolved critical architecture contradiction remains.
3. Domain ownership and cross-domain contracts are documented.
4. Identity, authentication, authorization, and entitlement boundaries are explicit.
5. Transaction and financial integration workflows have approved contracts.
6. ADRs and supporting architecture documents are mutually consistent.
7. Engineering standards distinguish defined, approved, implemented, and verified controls.
8. Architecture dependency rules have corresponding validation criteria.
9. Repository baseline and documentation changes are auditable.
10. A final Architecture Readiness Report records the GO/NO-GO decision for Phase 1.

## 7. Change Control

Phase 0 is documentation and architecture-decision work.

Source code, Cargo manifests, database migrations, runtime configuration, and infrastructure implementation must not be changed under this workstream without separate authorization.

No finding may be closed without recorded evidence and validation.

## 8. Final Approval

**Phase 0 Decision:** Pending  
**Architecture Approval:** Pending  
**Phase 1 Authorization:** Not Granted