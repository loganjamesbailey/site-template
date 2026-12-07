//! Organic petal radii.
//!
//! Petal steps start at a 2px tight corner and double. The wide corner is
//! six times the tight corner. CSS order is top-left, top-right,
//! bottom-right, bottom-left: the tight corners sit on one diagonal.

use std::fmt;

/// Which radius a component uses.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum RadiusUse {
    /// Buttons, tags, badges, chips, and inputs.
    Control,
    /// Cards, image containers, form groups, and tooltips.
    Card,
    /// Hero cards, featured sections, and modals.
    Feature,
    /// Avatars, status indicators, and floating actions.
    Circle,
    /// Code blocks, tables, and panels.
    Structural,
    /// Full-width sections, dividers, navigation, and the footer.
    Edge,
}

/// A resolved corner radius.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Radius {
    /// Asymmetric petal. Tight corners are top-left and bottom-right.
    Petal {
        /// Top-left and bottom-right, in px.
        tight: u32,
        /// Top-right and bottom-left, in px.
        wide: u32,
    },
    /// A circle, published as `50%`.
    Bloom,
    /// Symmetric radius in px.
    Soft(u32),
    /// Square corners.
    None,
}

impl Radius {
    /// CSS `border-radius` value.
    pub fn css_value(self) -> String {
        match self {
            Self::Petal { tight, wide } => format!("{tight}px {wide}px {tight}px {wide}px"),
            Self::Bloom => "50%".to_string(),
            Self::Soft(px) => format!("{px}px"),
            Self::None => "0".to_string(),
        }
    }
}

/// Radius prescribed for `use_kind`.
pub fn radius_for(use_kind: RadiusUse) -> Radius {
    match use_kind {
        RadiusUse::Control => Radius::Petal { tight: 2, wide: 12 },
        RadiusUse::Card => Radius::Petal { tight: 4, wide: 24 },
        RadiusUse::Feature => Radius::Petal { tight: 8, wide: 48 },
        RadiusUse::Circle => Radius::Bloom,
        RadiusUse::Structural => Radius::Soft(8),
        RadiusUse::Edge => Radius::None,
    }
}

/// The three published petal steps. `step` is 0, 1, or 2.
pub fn petal_step(step: usize) -> Result<Radius, RadiusError> {
    if step >= 3 {
        return Err(RadiusError::StepOutOfRange);
    }
    let tight = 2u32
        .checked_shl(u32::try_from(step).map_err(|_| RadiusError::StepOutOfRange)?)
        .ok_or(RadiusError::StepOutOfRange)?;
    let wide = tight.checked_mul(6).ok_or(RadiusError::StepOutOfRange)?;
    Ok(Radius::Petal { tight, wide })
}

/// Errors from petal generation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RadiusError {
    /// Only the three published petal sizes exist.
    StepOutOfRange,
}

impl fmt::Display for RadiusError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::StepOutOfRange => write!(f, "petal step must be 0, 1, or 2"),
        }
    }
}

impl std::error::Error for RadiusError {}

impl RadiusUse {
    /// Every component class the radius table names.
    pub const ALL: [RadiusUse; 6] = [
        Self::Control,
        Self::Card,
        Self::Feature,
        Self::Circle,
        Self::Structural,
        Self::Edge,
    ];
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn petals_double_and_the_wide_corner_is_six_times_the_tight_one() {
        let mut previous = 1u32;
        for step in 0..3 {
            let Radius::Petal { tight, wide } = petal_step(step).unwrap() else {
                panic!("petal");
            };
            assert_eq!(wide, tight * 6);
            assert_eq!(tight, previous * 2);
            previous = tight;
            assert_eq!(
                radius_for(RadiusUse::ALL[step]).css_value(),
                petal_step(step).unwrap().css_value()
            );
        }
        assert_eq!(petal_step(3).unwrap_err(), RadiusError::StepOutOfRange);
        assert_eq!(radius_for(RadiusUse::Circle).css_value(), "50%");
        assert_eq!(radius_for(RadiusUse::Structural).css_value(), "8px");
        assert_eq!(radius_for(RadiusUse::Edge).css_value(), "0");
        assert_ne!(
            radius_for(RadiusUse::Feature).css_value(),
            radius_for(RadiusUse::Structural).css_value()
        );
    }
}
