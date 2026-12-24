# CoreSite Domain Responsibility Matrix

**Document path:** `docs/architecture/domain-responsibility-matrix.md`\
**Status:** Draft for architecture/domain-owner review\
**Related ADRs:** ADR-0001, ADR-0003, ADR-0004, ADR-0005, ADR-0006\
**Date:** 2026-12-24

> This matrix is a proposed elaboration of the 15-domain catalog. It
> does not claim that every entity, command, event, or state transition
> is already approved. Items marked **TBD** require domain-owner
> decisions before implementation.

## 1. Purpose and rules

This matrix defines the initial responsibility boundary for each
CoreSite domain. It is intended to prevent duplicated sources of truth,
cross-domain repository access, circular dependencies, and unclear state
ownership.

Rules:

1.  One authoritative domain owns each operational record and its
    lifecycle.
2.  Other domains interact through the owner's application capabilities
    or documented read contracts.
3.  A shared database does not grant cross-domain write permission.
4.  Cross-domain workflows may be orchestrated by an application
    service, but each domain retains ownership of its own state
    transitions.
5.  Domain events describe committed facts; integration events are
    separately versioned published contracts.
6.  Reporting owns projections, not source transactions.
7.  Authorization and subscription entitlements remain separate
    controls.
8.  Exact schema/table names and final Rust crate boundaries are
    intentionally out of scope.

## 2. Domain catalog

  ------------------------------------------------------------------------------------------------
                 \# Domain          Primary              Owns (logical records)   Does not own
                                    responsibility                                
  ----------------- --------------- -------------------- ------------------------ ----------------
                  1 Organizations   Organization         Organization records,    Mall-specific
                                    identity, type,      organization             operations,
                                    lifecycle, and       status/type,             tenant
                                    organization-level   organization-level       commercial
                                    metadata             settings                 agreements, user
                                                                                  authentication
                                                                                  credentials

                  2 Malls           Mall business        Mall profile, mall       Tenant identity,
                                    identity and         configuration, mall      leasing contract
                                    mall-specific        operational metadata     lifecycle, store
                                    operational                                   inventory
                                    configuration                                 

                  3 Tenants         Tenant business      Tenant profile, tenant   Mall identity,
                                    identity and tenant  status, tenant business  leasing contract
                                    lifecycle            metadata                 lifecycle,
                                                                                  store-level
                                                                                  stock

                  4 Leasing         Commercial leasing   Lease/occupancy          Mall/Tenant
                                    and occupancy        agreements, terms,       organization
                                    relationship between lifecycle, agreement     identity, sale
                                    Mall and Tenant      references               records, payment
                                                                                  ledger

                  5 Stores          Store identity and   Store profile, store     Tenant
                                    operational          status, store-to-tenant  organization
                                    lifecycle within     and location             identity,
                                    permitted            relationships            product catalog,
                                    tenant/mall context                           stock ledger

                  6 Catalog         Product/service      Product/service          Price
                                    identity and         definitions,             calculation,
                                    descriptive          identifiers, descriptive stock quantity,
                                    attributes           attributes, catalog      sales
                                                         lifecycle                transactions

                  7 Inventory       Stock control and    Stock                    Product
                                    stock movement       balances/projections,    identity,
                                    invariants           stock movements,         pricing rules,
                                                         reservations, inventory  sale lifecycle
                                                         adjustments              

                  8 Pricing         Price lists, pricing Price lists, price       Product
                                    rules, and price     rules, effective         identity, stock
                                    calculation          periods, pricing         balances, sale
                                                         calculations/quotes      records

                  9 POS             Checkout and         POS sessions,            Authoritative
                                    point-of-sale        carts/checkouts,         sale lifecycle,
                                    workflow             checkout workflow state, payment ledger,
                                    orchestration        device/session           refund
                                                         operational records      lifecycle,
                                                         where applicable         settlement
                                                                                  ledger

                 10 Sales           Authoritative retail Sale records, sale       POS session
                                    sale record and sale lines/snapshots, sale    workflow,
                                    lifecycle            status and business      payment
                                                         corrections under policy execution
                                                                                  ledger, refund
                                                                                  lifecycle

                 11 Refunds         Refund request,      Refund records, refund   Original sale
                                    eligibility,         status, approval         source record,
                                    approval, and refund evidence, refund-to-sale SeyPay payment
                                    lifecycle            references               ledger,
                                                                                  settlement
                                                                                  lifecycle

                 12 Settlements     CoreSite settlement  Settlement records,      SeyPay payment
                                    records and          settlement               ledger,
                                    reconciliation       line/adjustment records, authoritative
                                    lifecycle            reconciliation outcomes  refund records,
                                                         and exceptions           original sales
                                                                                  records

                 13 Customers       Customer profiles    Customer profiles,       Authentication
                                    and customer-domain  customer                 credentials,
                                    classifications      preferences/attributes   employee roles,
                                                         as permitted, customer   organization
                                                         relationship records     membership,
                                                                                  payment ledger

                 14 Subscriptions   Subscription         Subscription records,    User
                                    lifecycle and        plans/entitlements,      permissions,
                                    feature entitlement  entitlement lifecycle    role grants,
                                    state                and usage allowance      authentication
                                                         state where assigned     identity

                 15 Reporting       Read models and      Derived projections,     Authoritative
                                    reporting            report definitions,      operational
                                    projections          refresh/checkpoint       sales, refunds,
                                                         metadata                 inventory,
                                                                                  settlement, or
                                                                                  payment records
  ------------------------------------------------------------------------------------------------

**Important qualification:** the logical ownership above is a proposed
boundary model inferred from the ADR descriptions and prior audit. It
must be reviewed against actual business workflows before schema design
is finalized.

## 3. Domain-specific capabilities and invariants

  ---------------------------------------------------------------------------------------------
  Domain            Core capabilities (proposed)   Invariants the domain Open decisions
                                                   must protect          
  ----------------- ------------------------------ --------------------- ----------------------
  Organizations     Create/update organization,    Organization type and Identity provider
                    change lifecycle status,       identity are          boundary; organization
                    retrieve organization profile  authoritative; Mall   merge/split policy
                                                   and Tenant are        
                                                   independent           
                                                   organization types    

  Malls             Manage mall                    Mall-specific data    Mall
                    profile/configuration and      cannot redefine       hierarchy/multi-site
                    operational status             organization identity model; mall
                                                                         operational
                                                                         configuration scope

  Tenants           Manage tenant profile and      Tenant identity is    Brand/group structure
                    lifecycle                      independent of Mall;  and multi-tenant legal
                                                   tenant status is      entity representation
                                                   authoritative         

  Leasing           Create/amend/terminate lease   Agreement parties and Approval workflow,
                    and occupancy agreements       terms are validated;  amendments, renewal,
                                                   agreement lifecycle   disputes, occupancy
                                                   is authoritative here dates

  Stores            Register/update/close store    Store belongs to a    Whether a store may
                    and maintain store context     permitted Tenant;     operate across
                                                   mall/location         multiple malls or
                                                   relationship must be  multiple tenancy
                                                   valid                 agreements

  Catalog           Create/update/archive          Product identity is   Variants, bundles,
                    product/service definitions    stable; descriptive   units of measure,
                                                   changes do not        tenant-specific
                                                   silently rewrite      catalog ownership
                                                   historical sale       
                                                   snapshots             

  Inventory         Receive, reserve, adjust,      Stock movements are   Reservation expiry,
                    transfer, release, and issue   auditable; concurrent negative stock policy,
                    stock                          updates preserve      multi-location
                                                   stock invariants      transfers

  Pricing           Maintain price lists/rules and Price calculation is  Tax/discount
                    calculate applicable prices    deterministic for a   ownership, promotion
                                                   defined               domain boundary,
                                                   input/time/context;   rounding policy
                                                   historical sale price 
                                                   is snapshotted by     
                                                   Sales                 

  POS               Open/close sessions, build     Checkout transitions  Payment state machine
                    checkout, validate cart,       are valid; duplicate  boundary, offline POS
                    coordinate checkout            submission is safe;   behavior, device
                                                   POS does not write    ownership
                                                   Sales internals       

  Sales             Commit sale, retrieve sale,    Sale identity and     Commit point relative
                    apply permitted post-sale      committed sale facts  to payment
                    corrections                    are authoritative;    confirmation;
                                                   historical            void/correction policy
                                                   line/price/tax        
                                                   snapshots are         
                                                   preserved             

  Refunds           Request, validate, approve,    Refund references a   Partial refund rules,
                    execute/coordinate, and track  valid sale; refund    external payment
                    refund                         amount cannot exceed  result mapping,
                                                   permitted refundable  cancellation policy
                                                   amount; approval SoD  
                                                   is enforced           

  Settlements       Build/record settlement,       Settlement records    Settlement period,
                    reconcile, record adjustments  reconcile to source   beneficiary model,
                    and exceptions                 business/payment      timing, adjustment
                                                   references;           approval
                                                   adjustments are       
                                                   traceable             

  Customers         Create/update customer profile Customer              Guest-to-registered
                    and classification             classification does   merge, duplicate
                                                   not grant             profile resolution,
                                                   employee/platform     classification overlap
                                                   authorization         

  Subscriptions     Activate/change/renew/cancel   Entitlement does not  Usage allowance
                    subscription and evaluate      grant authorization;  source, grace periods,
                    entitlements                   subscription state    suspension behavior
                                                   changes are auditable 

  Reporting         Build/query projections and    Projection provenance Projection update
                    reports                        and freshness are     mechanism, acceptable
                                                   visible; reporting    staleness,
                                                   cannot mutate source  report-level access
                                                   operational records   policy
  ---------------------------------------------------------------------------------------------

## 4. Cross-domain interaction matrix

The following table identifies expected interaction direction. It is not
a final API/event schema.

  -------------------------------------------------------------------------------------------
  Caller / workflow Provider domain         Interaction purpose        Contract style
  ----------------- ----------------------- -------------------------- ----------------------
  Malls             Organizations           Validate and retrieve      Application query
                                            owning organization        
                                            context                    

  Tenants           Organizations           Validate and retrieve      Application query
                                            owning organization        
                                            context                    

  Leasing           Malls, Tenants          Validate agreement parties Application
                                            and permitted relationship query/capability

  Stores            Tenants, Malls          Validate tenant ownership  Application query
                                            and mall/location context  

  Catalog           Organizations/Tenants   Resolve catalog ownership  Application query
                                            context where              
                                            tenant-scoped              

  Pricing           Catalog                 Resolve product/service    Application query/read
                                            identity and relevant      contract
                                            attributes                 

  Inventory         Catalog, Stores         Validate item identity and Application query
                                            stock location context     

  POS               Catalog, Pricing,       Resolve checkout items,    Application
                    Inventory               price quote, and stock     capabilities/queries
                                            availability/reservation   

  POS               Sales                   Request sale               Application command
                                            creation/commit through    
                                            Sales-owned capability     

  POS               Payment integration     Initiate or query payment  External integration
                    adapter / SeyPay        execution                  contract

  Sales             POS                     Receive checkout           Application contract;
                                            context/reference where    avoid reverse internal
                                            required                   dependency

  Refunds           Sales                   Validate sale and          Application query
                                            refundable facts           

  Refunds           SeyPay adapter          Request/query external     External integration
                                            payment refund where       contract
                                            applicable                 

  Settlements       Sales, Refunds, SeyPay  Obtain authorized source   Application
                    adapter                 references and reconcile   queries/contracts
                                            financial effects          

  Reporting         All source domains      Build read projections     Read contract/event
                                            from approved              subscription
                                            contracts/events           

  Application       Authorization           Evaluate principal,        Shared authorization
  capabilities      capability              permission, active         contract
                                            organization, and resource 
                                            scope                      

  Protected         Subscriptions           Evaluate required feature  Entitlement contract
  capabilities                              entitlement                
  -------------------------------------------------------------------------------------------

**Dependency note:** the table is workflow-oriented, not permission for
direct module imports. Provider domains must expose stable
application-facing contracts. Avoid bidirectional compile-time
dependencies; use orchestration, events, or read contracts to break
cycles.

## 5. Proposed command and event ownership

These are illustrative categories, not final event names.

  ---------------------------------------------------------------------------------
  Domain                  Example commands           Example domain facts/events
  ----------------------- -------------------------- ------------------------------
  Organizations           RegisterOrganization,      OrganizationRegistered,
                          ChangeOrganizationStatus   OrganizationStatusChanged

  Malls                   RegisterMall,              MallRegistered,
                          UpdateMallConfiguration    MallConfigurationChanged

  Tenants                 RegisterTenant,            TenantRegistered,
                          ChangeTenantStatus         TenantStatusChanged

  Leasing                 CreateLease, AmendLease,   LeaseCreated, LeaseAmended,
                          TerminateLease             LeaseTerminated

  Stores                  RegisterStore, CloseStore  StoreRegistered, StoreClosed

  Catalog                 CreateProduct,             ProductCreated,
                          UpdateProduct,             ProductUpdated,
                          ArchiveProduct             ProductArchived

  Inventory               ReceiveStock,              StockReceived, StockReserved,
                          ReserveStock, AdjustStock, StockAdjusted,
                          TransferStock              StockTransferred

  Pricing                 PublishPriceList,          PriceListPublished,
                          CalculatePrice             PriceQuoteCalculated

  POS                     OpenSession,               CheckoutSubmitted,
                          SubmitCheckout,            CheckoutCompleted,
                          CancelCheckout             CheckoutCancelled

  Sales                   CommitSale, CorrectSale    SaleCommitted, SaleCorrected

  Refunds                 RequestRefund,             RefundRequested,
                          ApproveRefund,             RefundApproved,
                          ProcessRefund              RefundProcessed

  Settlements             CreateSettlement,          SettlementCreated,
                          ReconcileSettlement,       SettlementReconciled,
                          RecordAdjustment           SettlementAdjustmentRecorded

  Customers               RegisterCustomerProfile,   CustomerProfileRegistered,
                          UpdateCustomerProfile      CustomerProfileUpdated

  Subscriptions           ActivateSubscription,      SubscriptionActivated,
                          ChangePlan,                SubscriptionPlanChanged,
                          CancelSubscription         SubscriptionCancelled

  Reporting               RefreshProjection,         ProjectionRefreshed,
                          GenerateReport             ReportGenerated
  ---------------------------------------------------------------------------------

A command is not an event. An event is emitted only after the owning
domain has committed the corresponding state transition. External
publication requires an explicit integration-event contract and ADR-0005
delivery controls.

## 6. Critical workflow ownership

### 6.1 Checkout to sale

1.  POS owns the checkout workflow.
2.  POS resolves product identity through Catalog, pricing through
    Pricing, and stock checks/reservations through Inventory as
    required.
3.  POS coordinates payment through the payment integration boundary.
4.  POS requests sale commit from Sales through a Sales-owned
    application capability.
5.  Sales owns the authoritative sale record and its lifecycle.
6.  The exact commit/payment ordering, compensation behavior, and
    unknown-payment handling must be finalized in the POS/Sales/SeyPay
    contract.

Do not assume a payment timeout means payment failure. Do not create
duplicate sales or payment attempts during retry.

### 6.2 Refund to settlement

1.  Refunds owns the refund request and refund lifecycle.
2.  Refunds validates the source sale through a Sales-owned
    query/capability.
3.  External refund execution is coordinated through the SeyPay
    integration boundary where applicable.
4.  Settlements records the settlement impact using stable refund and
    payment references.
5.  Settlements does not create a duplicate authoritative refund record.
6.  Reconciliation handles delayed, duplicated, missing, or out-of-order
    external outcomes.

### 6.3 Leasing and store occupancy

1.  Malls and Tenants own their respective organization-specific
    business identities.
2.  Leasing owns the agreement linking the parties and defining
    occupancy terms.
3.  Stores owns the store record and its operational lifecycle.
4.  A store's tenant and mall/location references must be validated
    against permitted agreements and effective dates where required.
5.  A lease relationship does not grant blanket access to the other
    party's internal data.

### 6.4 Reporting projections

1.  Source domains remain authoritative for operational records.
2.  Reporting consumes approved events or application read contracts.
3.  Every projection documents source, refresh semantics, expected
    staleness, and rebuild/replay procedure.
4.  Report access is authorized using the requesting principal's
    organization/resource scope.
5.  Reporting cannot mutate source operational records.

## 7. Cross-cutting ownership boundaries

  -------------------------------------------------------------------------
  Concern                 Owner / authority         Consumer rule
  ----------------------- ------------------------- -----------------------
  Authentication identity Identity/authentication   Domains consume trusted
                          capability (exact domain  principal context; do
                          placement TBD)            not store credentials
                                                    in customer profiles

  Authorization policy    Central authorization     Protected capabilities
  and evaluation          capability/governance     enforce authorization;
                                                    domains declare
                                                    capability requirements

  Subscription            Subscriptions             Authorization and
  entitlement                                       entitlement are
                                                    evaluated independently

  Payment execution and   SeyPay                    CoreSite stores
  payment ledger                                    references and business
                                                    outcomes, not a
                                                    duplicate payment
                                                    ledger

  CoreSite retail         Settlements               Must reconcile to
  settlement records                                authoritative source
                                                    references

  AI inference/model      SwechAI                   CoreSite validates and
  behavior                                          authorizes use of
                                                    returned outputs

  Audit/security event    Cross-cutting security    Domain and platform
  policy                  governance; storage       events follow approved
                          ownership TBD             audit contract

  Reporting projections   Reporting                 Derived, rebuildable,
                                                    access-controlled;
                                                    never source of truth
  -------------------------------------------------------------------------

## 8. Decisions required before implementation

  ----------------------------------------------------------------------------
  ID                Decision             Suggested owner     Required before
  ----------------- -------------------- ------------------- -----------------
  DRM-01            Exact                Organizations,      Stores schema
                    organization/store   Tenants, Malls,     
                    relationship         Stores domain       
                    cardinality          owners              

  DRM-02            Leasing approval,    Leasing domain      Leasing
                    amendment, renewal,  owner               implementation
                    and termination                          
                    lifecycle                                

  DRM-03            Catalog ownership    Catalog domain      Catalog schema
                    model (platform-wide owner               
                    vs tenant-scoped)                        

  DRM-04            Tax, discounts,      Pricing + relevant  Pricing/POS
                    promotions, and      business owner      
                    price calculation                        
                    ownership                                

  DRM-05            Inventory            Inventory domain    POS/inventory
                    reservation and      owner               integration
                    negative-stock                           
                    policy                                   

  DRM-06            Exact POS-to-Sales   POS, Sales, SeyPay  Production
                    commit point and     integration owners  checkout
                    payment ordering                         

  DRM-07            Sale void/correction Sales and Refunds   Sales/refund
                    versus refund        owners              implementation
                    lifecycle                                

  DRM-08            Partial refund and   Refunds owner +     Refund production
                    refund approval      finance/security    approval
                    rules                                    

  DRM-09            Settlement           Settlements owner + Settlement
                    beneficiary, period, finance             production
                    adjustments, and                         approval
                    reconciliation rules                     

  DRM-10            Customer category    Customers owner     Customer
                    overlap and                              classification
                    lifecycle                                

  DRM-11            Authentication       Identity/security   Protected API
                    identity ownership   architecture        implementation
                    and                                      
                    service-principal                        
                    model                                    

  DRM-12            Subscription usage   Subscriptions +     Usage
                    allowance and        SwechAI owners      billing/limits
                    SwechAI metering                         
                    ownership                                

  DRM-13            Reporting freshness, Reporting owner     Reporting
                    rebuild, and access                      production
                    policy                                   

  DRM-14            Domain event versus  Domain owners +     Async integration
                    integration event    integration         
                    catalog              governance          

  DRM-15            Physical             Data architecture   Database schema
                    schema/table                             approval
                    ownership and                            
                    cross-domain FK                          
                    exception policy                         
  ----------------------------------------------------------------------------

## 9. Acceptance criteria

-   [ ] All 15 domains have a named accountable owner (person/team)
    before implementation.
-   [ ] Each operational entity has exactly one authoritative owning
    domain.
-   [ ] Each state machine has one authoritative owner.
-   [ ] Cross-domain reads and writes use documented application
    contracts.
-   [ ] No domain accesses another domain's private repository or
    persistence model.
-   [ ] Mall and Tenant organizations remain independent; Leasing owns
    their commercial relationship.
-   [ ] POS/Sales, Refunds/Settlements, Catalog/Pricing, and
    Stores/Inventory boundaries are approved.
-   [ ] SeyPay payment ledger and CoreSite settlement ownership are
    distinct.
-   [ ] Reporting projections document source and freshness.
-   [ ] Authentication, authorization, and subscription entitlement
    ownership are distinct.
-   [ ] Commands, domain events, and integration events are
    distinguished.
-   [ ] Cross-domain workflow failure and idempotency behavior is
    documented.
-   [ ] ADR-0001 and ADR-0004 references agree with this matrix.

## 10. Change history

  -----------------------------------------------------------------------
  Date                                Change
  ----------------------------------- -----------------------------------
  2026-12-24                          Initial proposed matrix drafted
                                      from ADR-0001 through ADR-0006
                                      review. Requires domain-owner
                                      review; not accepted.

  -----------------------------------------------------------------------
