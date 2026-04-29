//! Error types for mudra.

use thiserror::Error;

/// Errors that can occur in mudra operations.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum MudraError {
    /// Amount cannot be negative.
    #[error("amount cannot be negative: {0}")]
    NegativeAmount(i64),

    /// Asset not found.
    #[error("asset not found: {0}")]
    AssetNotFound(String),

    /// Insufficient balance for the operation.
    #[error("insufficient balance: have {available}, need {required}")]
    InsufficientBalance {
        /// Available amount.
        available: u64,
        /// Required amount.
        required: u64,
    },
}

/// A non-negative quantity of an asset.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
pub struct Amount(u64);

impl Amount {
    /// Create a new amount. Always succeeds since u64 is non-negative.
    #[must_use]
    pub fn new(value: u64) -> Result<Self, MudraError> {
        Ok(Self(value))
    }

    /// Get the raw value.
    #[must_use]
    pub fn value(&self) -> u64 {
        self.0
    }

    /// Returns true if the amount is zero.
    #[must_use]
    pub fn is_zero(&self) -> bool {
        self.0 == 0
    }
}
