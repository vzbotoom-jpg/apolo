//! Business-domain modules.
//!
//! Cross-domain collaboration must use explicit application-level contracts;
//! domain modules must not depend on another domain's internal implementation.

pub mod catalog;
pub mod customers;
pub mod inventory;
pub mod leasing;
pub mod malls;
pub mod organizations;
pub mod pos;
pub mod pricing;
pub mod refunds;
pub mod reporting;
pub mod sales;
pub mod settlements;
pub mod stores;
pub mod subscriptions;
pub mod tenants;
