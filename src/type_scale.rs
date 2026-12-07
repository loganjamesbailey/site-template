//! Golden-ratio type scale, as published.
//!
//! The scale is not one ratio all the way down.
//!
//! - Below `xl`, steps use a 1.2 minor third around the 1rem base:
//!   `xs = round(round(1/1.2, 3) / 1.2, 3)`, `lg = 1.200`.
//! - `xl` is `phi` rounded to three decimals (`1.618`), not `lg * phi`.
//! - `2xl` through `4xl` multiply the previous published step by `phi` and
//!   round to three decimals.
//! - `5xl` multiplies `4xl` by `phi` and rounds to two decimals (`11.09`).

use crate::phi::phi;
use std::fmt;

/// A step on the published type scale.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TypeStep {
    /// 0.694rem.
    Xs,
    /// 0.833rem.
    Sm,
    /// 1rem.
    Base,
    /// 1.200rem.
    Lg,
    /// 1.618rem.
    Xl,
    /// 2.618rem.
    X2l,
    /// 4.236rem.
    X3l,
    /// 6.854rem.
    X4l,
    /// 11.09rem.
    X5l,
}

impl TypeStep {
    /// Every step, from smallest to largest.
    pub const ALL: [TypeStep; 9] = [
        Self::Xs,
        Self::Sm,
        Self::Base,
        Self::Lg,
        Self::Xl,
        Self::X2l,
        Self::X3l,
        Self::X4l,
        Self::X5l,
    ];

    /// Custom property name, including the leading `--`.
    pub const fn css_name(self) -> &'static str {
        match self {
            Self::Xs => "--text-xs",
            Self::Sm => "--text-sm",
            Self::Base => "--text-base",
            Self::Lg => "--text-lg",
            Self::Xl => "--text-xl",
            Self::X2l => "--text-2xl",
            Self::X3l => "--text-3xl",
            Self::X4l => "--text-4xl",
            Self::X5l => "--text-5xl",
        }
    }

    /// Numeric rem spelling, without the unit.
    pub const fn rem_literal(self) -> &'static str {
        match self {
            Self::Xs => "0.694",
            Self::Sm => "0.833",
            Self::Base => "1",
            Self::Lg => "1.200",
            Self::Xl => "1.618",
            Self::X2l => "2.618",
            Self::X3l => "4.236",
            Self::X4l => "6.854",
            Self::X5l => "11.09",
        }
    }

    /// CSS font-size value.
    pub fn css_value(self) -> String {
        format!("{}rem", self.rem_literal())
    }

    /// Size in thousandths of a rem. `1rem` is `1000`.
    pub const fn milli(self) -> u32 {
        match self {
            Self::Xs => 694,
            Self::Sm => 833,
            Self::Base => 1000,
            Self::Lg => 1200,
            Self::Xl => 1618,
            Self::X2l => 2618,
            Self::X3l => 4236,
            Self::X4l => 6854,
            Self::X5l => 11090,
        }
    }
}

/// Errors from type-scale snapping.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TypeScaleError {
    /// The rem value was negative, infinite, or NaN.
    NotASize,
    /// Rounding to thousandths of a rem overflowed.
    Overflow,
}

impl fmt::Display for TypeScaleError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotASize => write!(f, "type size must be a finite non-negative rem value"),
            Self::Overflow => write!(f, "type size overflowed u32 thousandths of a rem"),
        }
    }
}

impl std::error::Error for TypeScaleError {}

/// Nearest published step to an integer thousandth-of-a-rem.
///
/// Ties resolve to the smaller step. Values outside the scale clamp to the
/// nearest end.
pub fn nearest_type_milli(milli_rem: u32) -> TypeStep {
    let mut best = TypeStep::Xs;
    let mut best_dist = u32::MAX;
    for step in TypeStep::ALL {
        let dist = milli_rem.abs_diff(step.milli());
        if dist < best_dist {
            best = step;
            best_dist = dist;
        }
    }
    best
}

/// Nearest published step to `rem`.
///
/// The input is rounded to the nearest thousandth of a rem with [`f64::round`]
/// (half away from zero) before the integer distance test.
pub fn nearest_type_step(rem: f64) -> Result<TypeStep, TypeScaleError> {
    if !rem.is_finite() || rem < 0.0 {
        return Err(TypeScaleError::NotASize);
    }
    let milli = (rem * 1000.0).round();
    if !milli.is_finite() || milli < 0.0 || milli > f64::from(u32::MAX) {
        return Err(TypeScaleError::Overflow);
    }
    Ok(nearest_type_milli(milli as u32))
}

fn round_places(value: f64, places: i32) -> f64 {
    let factor = 10f64.powi(places);
    (value * factor).round() / factor
}

/// Recompute the published rem numbers from the two-regime rule.
pub fn derive_rem() -> [f64; 9] {
    let phi = phi();
    let sm = round_places(1.0 / 1.2, 3);
    let xs = round_places(sm / 1.2, 3);
    let lg = round_places(1.2, 3);
    let xl = round_places(phi, 3);
    let x2 = round_places(xl * phi, 3);
    let x3 = round_places(x2 * phi, 3);
    let x4 = round_places(x3 * phi, 3);
    let x5 = round_places(x4 * phi, 2);
    [xs, sm, 1.0, lg, xl, x2, x3, x4, x5]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::decimal::parse_milli;

    #[test]
    fn literals_match_thousandths_and_derivation() {
        let derived = derive_rem();
        for (index, step) in TypeStep::ALL.iter().copied().enumerate() {
            let milli = parse_milli(step.rem_literal()).unwrap();
            assert_eq!(step.milli(), milli);
            let places = if step == TypeStep::X5l { 2 } else { 3 };
            let spelled = if step == TypeStep::Base {
                "1".to_string()
            } else {
                format!("{:.*}", places, derived[index])
            };
            assert_eq!(spelled, step.rem_literal(), "{step:?}");
        }
    }

    #[test]
    fn pure_phi_below_xl_is_not_the_published_scale() {
        let sm = TypeStep::Sm.milli();
        let pure_sm = (1000.0 / phi()).round() as u32;
        assert_eq!(pure_sm, 618);
        assert_ne!(sm, pure_sm);
    }

    #[test]
    fn nearest_is_distance_on_thousandths() {
        for milli in 0..12_000 {
            let chosen = nearest_type_milli(milli);
            for other in TypeStep::ALL {
                let best = milli.abs_diff(chosen.milli());
                let alt = milli.abs_diff(other.milli());
                assert!(best < alt || (best == alt && chosen.milli() <= other.milli()));
            }
        }
        for step in TypeStep::ALL {
            let rem: f64 = step.rem_literal().parse().unwrap();
            assert_eq!(nearest_type_step(rem).unwrap(), step);
        }
    }

    #[test]
    fn nearest_rejects_non_sizes() {
        assert_eq!(
            nearest_type_step(-0.1).unwrap_err(),
            TypeScaleError::NotASize
        );
        assert_eq!(
            nearest_type_step(f64::NAN).unwrap_err(),
            TypeScaleError::NotASize
        );
        assert_eq!(
            nearest_type_step(f64::INFINITY).unwrap_err(),
            TypeScaleError::NotASize
        );
    }
}
