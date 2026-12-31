#![forbid(unsafe_code)]

//! Pagination primitives.

mod page_request;

pub use page_request::{MAX_PAGE_SIZE, PageRequest, PaginationError};
