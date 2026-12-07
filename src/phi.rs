//! Golden-ratio constants.
//!
//! `phi()` is the mathematical value `(1 + sqrt(5)) / 2`. The CSS custom
//! properties truncate that value to 12 decimal places. Those published
//! integers are the spelling contract; they are not rounded, and the
//! truncated pair `--phi-inv` + `--phi-inv-sq` is 1e-12 short of 1.

use std::fmt;

/// Published `--phi`, scaled by 1e12. Truncation of `(1 + sqrt(5)) / 2`.
pub const PHI_SCALED: u64 = 1_618_033_988_749;
/// Published `--phi-inv`, scaled by 1e12. Truncation of `1 / phi`.
pub const PHI_INV_SCALED: u64 = 618_033_988_749;
/// Published `--phi-inv-sq`, scaled by 1e12. Truncation of `1 / phi^2`.
pub const PHI_INV_SQ_SCALED: u64 = 381_966_011_250;
/// Published `--golden-angle` in milli-degrees. `360 / phi^2`, rounded to 3 decimals.
pub const GOLDEN_ANGLE_MILLI_DEG: u32 = 137_508;
const SCALE_PLACES: u32 = 12;

/// Mathematical golden ratio.
pub fn phi() -> f64 {
    (1.0 + 5.0_f64.sqrt()) / 2.0
}

/// Format a fixed-point integer with exactly `places` fractional digits.
pub fn format_fixed(scaled: u64, places: u32) -> String {
    let factor = 10u64.pow(places);
    let whole = scaled / factor;
    let frac = scaled % factor;
    format!("{whole}.{frac:0width$}", width = places as usize)
}

/// CSS spelling of `--phi`.
pub fn phi_css() -> String {
    format_fixed(PHI_SCALED, SCALE_PLACES)
}

/// CSS spelling of `--phi-inv`.
pub fn phi_inv_css() -> String {
    format_fixed(PHI_INV_SCALED, SCALE_PLACES)
}

/// CSS spelling of `--phi-inv-sq`.
pub fn phi_inv_sq_css() -> String {
    format_fixed(PHI_INV_SQ_SCALED, SCALE_PLACES)
}

/// CSS spelling of `--golden-angle`.
pub fn golden_angle_css() -> String {
    format!("{}deg", format_fixed(u64::from(GOLDEN_ANGLE_MILLI_DEG), 3))
}

/// Insert the decimal point into a 12-place scaled constant and parse it back.
pub fn scaled_to_f64(scaled: u64) -> Result<f64, PhiError> {
    let text = format_fixed(scaled, SCALE_PLACES);
    text.parse().map_err(|_| PhiError::Unparsed)
}

/// Errors from golden-ratio helpers.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PhiError {
    /// A published constant did not parse as `f64`.
    Unparsed,
}

impl fmt::Display for PhiError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unparsed => write!(f, "published golden-ratio constant did not parse"),
        }
    }
}

impl std::error::Error for PhiError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn published_spellings_match_the_css_contract() {
        assert_eq!(phi_css(), "1.618033988749");
        assert_eq!(phi_inv_css(), "0.618033988749");
        assert_eq!(phi_inv_sq_css(), "0.381966011250");
        assert_eq!(golden_angle_css(), "137.508deg");
    }

    #[test]
    fn truncated_inverses_sum_one_ulp_short_of_one() {
        let sum = PHI_INV_SCALED + PHI_INV_SQ_SCALED;
        assert_eq!(sum, 1_000_000_000_000 - 1);
    }

    #[test]
    fn mathematical_phi_identities_hold() {
        let phi = phi();
        assert!((phi * phi - (phi + 1.0)).abs() < 1e-12);
        assert!((phi - 1.0 - 1.0 / phi).abs() < 1e-12);
        assert!((1.0 / (phi * phi) - (1.0 - 1.0 / phi)).abs() < 1e-12);
    }

    #[test]
    fn published_values_are_truncations_of_the_mathematical_ones() {
        let phi = phi();
        let published = scaled_to_f64(PHI_SCALED).unwrap();
        assert!(phi > published);
        assert!(phi - published < 1e-12);

        let inv = scaled_to_f64(PHI_INV_SCALED).unwrap();
        assert!(1.0 / phi > inv);
        assert!(1.0 / phi - inv < 1e-12);

        let inv_sq = scaled_to_f64(PHI_INV_SQ_SCALED).unwrap();
        assert!(1.0 / (phi * phi) > inv_sq);
        assert!(1.0 / (phi * phi) - inv_sq < 1e-12);
    }

    #[test]
    fn golden_angle_rounds_from_the_definition() {
        let angle = 360.0 / (phi() * phi());
        let milli = (angle * 1000.0).round();
        assert_eq!(milli, f64::from(GOLDEN_ANGLE_MILLI_DEG));
    }
}
