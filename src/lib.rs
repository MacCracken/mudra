//! # Mudra — Token and Value Primitives
//!
//! Mudra (Sanskrit: मुद्रा — coin, seal, token) provides the fundamental
//! types for representing tokens, assets, and value within the AGNOS ecosystem.
//!
//! Mudra defines *what* value is. Vinimaya defines how it moves.
//! Libro records that it moved. Sigil authorizes the movement.

#![forbid(unsafe_code)]
#![deny(clippy::unwrap_used, clippy::panic)]
#![warn(missing_docs)]

mod account;
mod asset;
mod error;
mod token;

pub use account::*;
pub use asset::*;
pub use error::*;
pub use token::*;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_asset_id_serde_roundtrip() {
        let id = AssetId::new("AGNOS", "credit");
        let json = serde_json::to_string(&id).expect("serialize");
        let back: AssetId = serde_json::from_str(&json).expect("deserialize");
        assert_eq!(id, back);
    }

    #[test]
    fn test_amount_non_negative() {
        assert!(Amount::new(100).is_ok());
        assert!(Amount::new(0).is_ok());
    }

    #[test]
    fn test_token_serde_roundtrip() {
        let token = Token::new(
            AssetId::new("AGNOS", "credit"),
            Amount::new(1000).expect("valid amount"),
        );
        let json = serde_json::to_string(&token).expect("serialize");
        let back: Token = serde_json::from_str(&json).expect("deserialize");
        assert_eq!(token.asset_id(), back.asset_id());
        assert_eq!(token.amount(), back.amount());
    }
}
