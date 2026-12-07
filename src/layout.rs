//! Golden-ratio layout splits.
//!
//! Two columns are `round(1000 / phi)` and an independent rounding of
//! `1 / phi^2`. Three columns round `1/phi`, `1/phi^3`, and `1/phi^4` to
//! per-mille weights. Those weights are the published 61.8% / 38.2% and
//! 61.8% / 23.6% / 14.6% splits.
//!
//! Pixel allocation uses integer arithmetic. Leftover pixels go to the
//! largest fractional parts, and equal fractions prefer the earlier column.

use crate::phi::phi;
use std::fmt;

/// A published golden layout.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum LayoutKind {
    /// 61.8% / 38.2%.
    Golden,
    /// 38.2% / 61.8%.
    GoldenReverse,
    /// 61.8% / 23.6% / 14.6%.
    Golden3,
}

impl LayoutKind {
    /// Class name without the leading dot.
    pub const fn class_name(self) -> &'static str {
        match self {
            Self::Golden => "layout-golden",
            Self::GoldenReverse => "layout-golden-reverse",
            Self::Golden3 => "layout-golden-3",
        }
    }

    /// Column weights in per-mille (thousandths of the viewport).
    pub fn per_mille(self) -> Result<Vec<u16>, LayoutError> {
        let phi = phi();
        if !phi.is_finite() || phi <= 1.0 {
            return Err(LayoutError::Phi);
        }
        let major = round_per_mille(1.0 / phi)?;
        let minor = round_per_mille(1.0 / (phi * phi))?;
        match self {
            Self::Golden => Ok(vec![major, minor]),
            Self::GoldenReverse => Ok(vec![minor, major]),
            Self::Golden3 => {
                let second = round_per_mille(1.0 / phi.powi(3))?;
                let third = round_per_mille(1.0 / phi.powi(4))?;
                Ok(vec![major, second, third])
            }
        }
    }

    /// CSS `grid-template-columns` value.
    pub fn columns_css(self) -> Result<String, LayoutError> {
        let weights = self.per_mille()?;
        let parts: Vec<String> = weights.iter().copied().map(format_percent).collect();
        Ok(parts.join(" "))
    }
}

/// Round a fraction of the viewport to per-mille.
fn round_per_mille(fraction: f64) -> Result<u16, LayoutError> {
    if !fraction.is_finite() || !(0.0..=1.0).contains(&fraction) {
        return Err(LayoutError::Phi);
    }
    let rounded = (fraction * 1000.0).round();
    if !(0.0..=1000.0).contains(&rounded) {
        return Err(LayoutError::Phi);
    }
    u16::try_from(rounded as u64).map_err(|_| LayoutError::Phi)
}

fn format_percent(per_mille: u16) -> String {
    format!("{}.{}%", per_mille / 10, per_mille % 10)
}

/// Split `total` pixels by per-mille weights that sum to 1000.
pub fn allocate_per_mille(total: u32, weights: &[u16]) -> Result<Vec<u32>, LayoutError> {
    if weights.is_empty() {
        return Err(LayoutError::Empty);
    }
    let sum: u32 = weights.iter().map(|weight| u32::from(*weight)).sum();
    if sum != 1000 {
        return Err(LayoutError::WeightSum { sum });
    }

    let mut widths = Vec::with_capacity(weights.len());
    let mut remainders = Vec::with_capacity(weights.len());
    for &weight in weights {
        let product = u64::from(total) * u64::from(weight);
        let floor = u32::try_from(product / 1000).map_err(|_| LayoutError::Overflow)?;
        let remainder = u32::try_from(product % 1000).map_err(|_| LayoutError::Overflow)?;
        widths.push(floor);
        remainders.push(remainder);
    }

    let assigned = checked_sum(&widths)?;
    let mut leftover = total.checked_sub(assigned).ok_or(LayoutError::Overflow)?;

    let mut order: Vec<usize> = (0..weights.len()).collect();
    order.sort_by(|&left, &right| {
        remainders[right]
            .cmp(&remainders[left])
            .then(left.cmp(&right))
    });
    for index in order {
        if leftover == 0 {
            break;
        }
        widths[index] = widths[index].checked_add(1).ok_or(LayoutError::Overflow)?;
        leftover -= 1;
    }
    if leftover != 0 {
        return Err(LayoutError::Unassigned { leftover });
    }
    let summed = checked_sum(&widths)?;
    if summed != total {
        return Err(LayoutError::Unassigned {
            leftover: total.saturating_sub(summed),
        });
    }
    Ok(widths)
}

fn checked_sum(widths: &[u32]) -> Result<u32, LayoutError> {
    let mut acc = 0u32;
    for width in widths {
        acc = acc.checked_add(*width).ok_or(LayoutError::Overflow)?;
    }
    Ok(acc)
}

/// Pixel widths of `kind` across a viewport.
pub fn column_widths(viewport_px: u32, kind: LayoutKind) -> Result<Vec<u32>, LayoutError> {
    let weights = kind.per_mille()?;
    allocate_per_mille(viewport_px, &weights)
}

/// 61.8% text measure, in pixels.
pub fn content_max_width(viewport_px: u32) -> Result<u32, LayoutError> {
    let widths = column_widths(viewport_px, LayoutKind::Golden)?;
    widths.first().copied().ok_or(LayoutError::Empty)
}

/// Offset of the vertical golden point (38.2% of the height), in pixels.
pub fn vertical_golden_offset(viewport_px: u32) -> Result<u32, LayoutError> {
    let widths = column_widths(viewport_px, LayoutKind::Golden)?;
    widths.get(1).copied().ok_or(LayoutError::Empty)
}

/// Layout arithmetic failures.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LayoutError {
    /// No columns were given.
    Empty,
    /// Per-mille weights did not sum to 1000.
    WeightSum {
        /// The sum that was found.
        sum: u32,
    },
    /// A width did not fit in `u32`.
    Overflow,
    /// Leftover pixels could not be placed.
    Unassigned {
        /// Pixels still unplaced.
        leftover: u32,
    },
    /// `phi` was not a finite number greater than 1, or a fraction was outside 0..=1.
    Phi,
}

impl fmt::Display for LayoutError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Empty => write!(f, "layout has no columns"),
            Self::WeightSum { sum } => write!(f, "per-mille weights sum to {sum}, not 1000"),
            Self::Overflow => write!(f, "layout width overflowed u32"),
            Self::Unassigned { leftover } => {
                write!(f, "{leftover} px could not be assigned to a column")
            }
            Self::Phi => write!(f, "golden-ratio fraction was not usable"),
        }
    }
}

impl std::error::Error for LayoutError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn published_splits_sum_to_a_full_viewport() {
        assert_eq!(LayoutKind::Golden.per_mille().unwrap(), vec![618, 382]);
        assert_eq!(
            LayoutKind::GoldenReverse.per_mille().unwrap(),
            vec![382, 618]
        );
        assert_eq!(
            LayoutKind::Golden3.per_mille().unwrap(),
            vec![618, 236, 146]
        );
        assert_eq!(LayoutKind::Golden.columns_css().unwrap(), "61.8% 38.2%");
        assert_eq!(
            LayoutKind::Golden3.columns_css().unwrap(),
            "61.8% 23.6% 14.6%"
        );
        assert_eq!(
            LayoutKind::GoldenReverse.columns_css().unwrap(),
            "38.2% 61.8%"
        );
    }

    #[test]
    fn allocation_preserves_the_total_and_breaks_ties_toward_the_earlier_column() {
        assert_eq!(
            allocate_per_mille(1000, &[618, 382]).unwrap(),
            vec![618, 382]
        );
        assert_eq!(
            allocate_per_mille(10, &[618, 236, 146]).unwrap(),
            vec![6, 2, 2]
        );
        assert_eq!(allocate_per_mille(1, &[500, 500]).unwrap(), vec![1, 0]);
        assert_eq!(allocate_per_mille(0, &[618, 382]).unwrap(), vec![0, 0]);
        assert_eq!(
            allocate_per_mille(u32::MAX, &[618, 382])
                .unwrap()
                .iter()
                .sum::<u32>(),
            u32::MAX
        );
        assert_eq!(
            allocate_per_mille(10, &[100]).unwrap_err(),
            LayoutError::WeightSum { sum: 100 }
        );
        assert_eq!(allocate_per_mille(10, &[]).unwrap_err(), LayoutError::Empty);
    }

    #[test]
    fn content_width_and_vertical_point_are_the_two_column_shares() {
        assert_eq!(content_max_width(1000).unwrap(), 618);
        assert_eq!(vertical_golden_offset(1000).unwrap(), 382);
    }
}
