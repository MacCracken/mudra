# Mudra

**Mudra** (Sanskrit: मुद्रा — coin, seal, token) — Token and value primitives for AGNOS.

Mudra defines *what* value is: assets, tokens, amounts, and accounts. It does not define how value moves (that's [vinimaya](https://github.com/MacCracken/vinimaya)) or how it's recorded (that's [libro](https://github.com/MacCracken/libro)).

## Quick Start

```rust
use mudra::{AssetId, Amount, Token};

// Define an asset type
let credits = AssetId::new("AGNOS", "credit");

// Create a token (a specific amount of an asset)
let token = Token::new(credits, Amount::new(1000).unwrap());

assert_eq!(token.asset_id().qualified_name(), "AGNOS:credit");
assert_eq!(token.amount().value(), 1000);
```

## License

GPL-3.0-only
