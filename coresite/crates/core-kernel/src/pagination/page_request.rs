#![forbid(unsafe_code)]

//! Validated pagination request.

use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Maximum permitted page size.
pub const MAX_PAGE_SIZE: u32 = 100;

/// Pagination request.
///
/// Values are validated through [`PageRequest::new`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct PageRequest {
    page: u32,
    page_size: u32,
}

impl PageRequest {
    /// Creates a validated pagination request.
    ///
    /// Page numbering starts at one.
    pub fn new(page: u32, page_size: u32) -> Result<Self, PaginationError> {
        if page == 0 {
            return Err(PaginationError::InvalidPage);
        }

        if page_size == 0 {
            return Err(PaginationError::InvalidPageSize);
        }

        if page_size > MAX_PAGE_SIZE {
            return Err(PaginationError::PageSizeTooLarge);
        }

        Ok(Self { page, page_size })
    }

    /// Returns the current page number.
    pub const fn page(&self) -> u32 {
        self.page
    }

    /// Returns the requested page size.
    pub const fn page_size(&self) -> u32 {
        self.page_size
    }

    /// Calculates the database offset.
    ///
    /// Returns `None` if the calculation overflows.
    pub const fn offset(&self) -> Option<u64> {
        let page_index = self.page - 1;

        (page_index as u64).checked_mul(self.page_size as u64)
    }
}

/// Pagination validation errors.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum PaginationError {
    /// Page number must be greater than zero.
    #[error("page number must be greater than zero")]
    InvalidPage,

    /// Page size must be greater than zero.
    #[error("page size must be greater than zero")]
    InvalidPageSize,

    /// Page size exceeds the configured maximum.
    #[error("page size exceeds the maximum of 100")]
    PageSizeTooLarge,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_valid_pagination() {
        let request = PageRequest::new(2, 20).unwrap();

        assert_eq!(request.page(), 2);
        assert_eq!(request.page_size(), 20);
        assert_eq!(request.offset(), Some(20));
    }

    #[test]
    fn rejects_zero_page() {
        assert_eq!(PageRequest::new(0, 20), Err(PaginationError::InvalidPage));
    }

    #[test]
    fn rejects_zero_page_size() {
        assert_eq!(
            PageRequest::new(1, 0),
            Err(PaginationError::InvalidPageSize)
        );
    }

    #[test]
    fn rejects_page_size_above_limit() {
        assert_eq!(
            PageRequest::new(1, 101),
            Err(PaginationError::PageSizeTooLarge)
        );
    }

    #[test]
    fn accepts_maximum_page_size() {
        assert!(PageRequest::new(1, MAX_PAGE_SIZE).is_ok());
    }
}
