//! Exact decimal literals with at most three fractional digits.
//!
//! Token spellings such as `1.200` and `11.09` are parsed as integer
//! thousandths so spacing and type comparisons do not depend on binary
//! floating point.

use std::fmt;

/// Failure while parsing a short decimal literal into thousandths.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DecimalError {
    /// The literal was empty or only a decimal point.
    Empty,
    /// A character other than an ASCII digit or a single dot was present.
    Invalid,
    /// More than three digits followed the decimal point.
    TooManyPlaces,
    /// The value does not fit in `u32` thousandths.
    Overflow,
}

impl fmt::Display for DecimalError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Empty => write!(f, "decimal literal is empty"),
            Self::Invalid => write!(f, "decimal literal is not an unsigned number"),
            Self::TooManyPlaces => write!(f, "decimal literal has more than 3 fractional digits"),
            Self::Overflow => write!(f, "decimal literal does not fit in u32 thousandths"),
        }
    }
}

impl std::error::Error for DecimalError {}

/// Parse `1`, `1.2`, `1.20`, or `1.200` into thousandths (`1200` for `1.2`).
pub fn parse_milli(literal: &str) -> Result<u32, DecimalError> {
    if literal.is_empty() || literal == "." {
        return Err(DecimalError::Empty);
    }
    let (whole, frac) = match literal.split_once('.') {
        Some((whole, frac)) => (whole, frac),
        None => (literal, ""),
    };
    if whole.is_empty() || !whole.chars().all(|c| c.is_ascii_digit()) {
        return Err(DecimalError::Invalid);
    }
    if !frac.chars().all(|c| c.is_ascii_digit()) {
        return Err(DecimalError::Invalid);
    }
    if frac.len() > 3 {
        return Err(DecimalError::TooManyPlaces);
    }
    let whole: u32 = whole.parse().map_err(|_| DecimalError::Overflow)?;
    let mut frac_num: u32 = if frac.is_empty() {
        0
    } else {
        frac.parse().map_err(|_| DecimalError::Overflow)?
    };
    for _ in frac.len()..3 {
        frac_num = frac_num.checked_mul(10).ok_or(DecimalError::Overflow)?;
    }
    whole
        .checked_mul(1000)
        .and_then(|scaled| scaled.checked_add(frac_num))
        .ok_or(DecimalError::Overflow)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_published_spellings() {
        assert_eq!(parse_milli("0.694").unwrap(), 694);
        assert_eq!(parse_milli("1").unwrap(), 1000);
        assert_eq!(parse_milli("1.200").unwrap(), 1200);
        assert_eq!(parse_milli("11.09").unwrap(), 11090);
        assert_eq!(parse_milli("1.05").unwrap(), 1050);
        assert_eq!(parse_milli("1.4").unwrap(), 1400);
    }

    #[test]
    fn rejects_bad_literals() {
        assert_eq!(parse_milli("").unwrap_err(), DecimalError::Empty);
        assert_eq!(parse_milli(".").unwrap_err(), DecimalError::Empty);
        assert_eq!(parse_milli("-1").unwrap_err(), DecimalError::Invalid);
        assert_eq!(
            parse_milli("1.6180").unwrap_err(),
            DecimalError::TooManyPlaces
        );
        assert_eq!(parse_milli("1.2.3").unwrap_err(), DecimalError::Invalid);
        assert!(parse_milli("9999999999").is_err());
    }
}
