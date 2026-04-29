//! Asset identity and classification.

use serde::{Deserialize, Serialize};

/// Identifies a specific type of asset within the system.
///
/// An asset is a category of value — "AGNOS credits", "compute hours",
/// "storage bytes", etc. Tokens are instances of assets with specific amounts.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AssetId {
    /// The namespace (e.g., "AGNOS", "marketplace", "compute")
    pub namespace: String,
    /// The asset name within the namespace (e.g., "credit", "hour", "byte")
    pub name: String,
}

impl AssetId {
    /// Create a new asset identifier.
    #[must_use]
    pub fn new(namespace: &str, name: &str) -> Self {
        Self {
            namespace: namespace.to_string(),
            name: name.to_string(),
        }
    }

    /// Returns the fully qualified asset name (namespace:name).
    #[must_use]
    pub fn qualified_name(&self) -> String {
        format!("{}:{}", self.namespace, self.name)
    }
}

/// Properties that define how an asset behaves.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AssetDefinition {
    /// The asset this definition describes.
    pub id: AssetId,
    /// Human-readable display name.
    pub display_name: String,
    /// Number of decimal places for subdivision (0 = indivisible).
    pub decimals: u8,
    /// Whether new units can be minted.
    pub mintable: bool,
    /// Whether units can be burned (destroyed).
    pub burnable: bool,
}
