//! Account — an entity that holds tokens.

use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Identifies an account — any entity that can hold value.
///
/// Accounts are not users. An account can belong to a user, an agent,
/// a service, a node, or any entity that participates in transactions.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AccountId {
    /// Unique identifier for this account.
    pub id: Uuid,
    /// Human-readable label (optional).
    pub label: Option<String>,
}

impl AccountId {
    /// Create a new account with a generated UUID.
    #[must_use]
    pub fn new() -> Self {
        Self {
            id: Uuid::new_v4(),
            label: None,
        }
    }

    /// Create a new account with a label.
    #[must_use]
    pub fn with_label(label: &str) -> Self {
        Self {
            id: Uuid::new_v4(),
            label: Some(label.to_string()),
        }
    }
}

impl Default for AccountId {
    fn default() -> Self {
        Self::new()
    }
}
