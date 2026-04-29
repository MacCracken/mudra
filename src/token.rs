//! Token — a specific amount of a specific asset.

use serde::{Deserialize, Serialize};

use crate::{Amount, AssetId};

/// A token: a specific quantity of a specific asset.
///
/// This is the fundamental unit of value in AGNOS. A token is not money —
/// it is any quantified asset: credits, compute hours, storage bytes,
/// reputation points, resource quotas.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Token {
    asset_id: AssetId,
    amount: Amount,
}

impl Token {
    /// Create a new token.
    #[must_use]
    pub fn new(asset_id: AssetId, amount: Amount) -> Self {
        Self { asset_id, amount }
    }

    /// The asset type of this token.
    #[must_use]
    pub fn asset_id(&self) -> &AssetId {
        &self.asset_id
    }

    /// The amount of this token.
    #[must_use]
    pub fn amount(&self) -> &Amount {
        &self.amount
    }
}
