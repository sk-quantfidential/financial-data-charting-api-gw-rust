use charting_api_gw::domain::value_objects::price::Price;
use rust_decimal::Decimal;
use std::str::FromStr;

#[test]
fn test_price_value_object_validation() {
    // Red phase: Price value object doesn't exist yet
    let valid_price = Price::new(Decimal::from_str("123.45").unwrap(), "USD");
    assert!(valid_price.is_ok());

    let invalid_negative_price = Price::new(Decimal::from_str("-10.00").unwrap(), "USD");
    assert!(invalid_negative_price.is_err());

    let invalid_currency = Price::new(Decimal::from_str("100.00").unwrap(), "INVALID");
    assert!(invalid_currency.is_err());
}

#[test]
fn test_price_serialization_precision() {
    // Red phase: Ensure financial precision is maintained
    let price = Price::new(Decimal::from_str("123.456789").unwrap(), "USD").unwrap();

    let serialized = serde_json::to_string(&price).unwrap();
    let deserialized: Price = serde_json::from_str(&serialized).unwrap();

    assert_eq!(price.amount(), deserialized.amount());
    assert_eq!(price.currency(), deserialized.currency());
}