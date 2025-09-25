use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Price {
    amount: Decimal,
    currency: String,
}

#[derive(Debug, Error)]
pub enum PriceError {
    #[error("Price cannot be negative: {0}")]
    NegativePrice(Decimal),
    #[error("Invalid currency code: {0}")]
    InvalidCurrency(String),
}

impl Price {
    pub fn new(amount: Decimal, currency: &str) -> Result<Self, PriceError> {
        if amount.is_sign_negative() {
            return Err(PriceError::NegativePrice(amount));
        }

        if !Self::is_valid_currency(currency) {
            return Err(PriceError::InvalidCurrency(currency.to_string()));
        }

        Ok(Price {
            amount,
            currency: currency.to_string(),
        })
    }

    pub fn amount(&self) -> Decimal {
        self.amount
    }

    pub fn currency(&self) -> &str {
        &self.currency
    }

    fn is_valid_currency(currency: &str) -> bool {
        // Basic ISO 4217 validation - simplified for now
        matches!(currency, "USD" | "EUR" | "GBP" | "JPY" | "CHF" | "CAD" | "AUD")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::str::FromStr;

    #[test]
    fn test_valid_price_creation() {
        let price = Price::new(Decimal::from_str("123.45").unwrap(), "USD");
        assert!(price.is_ok());
    }

    #[test]
    fn test_negative_price_rejected() {
        let price = Price::new(Decimal::from_str("-10.00").unwrap(), "USD");
        assert!(price.is_err());
    }

    #[test]
    fn test_invalid_currency_rejected() {
        let price = Price::new(Decimal::from_str("100.00").unwrap(), "INVALID");
        assert!(price.is_err());
    }
}