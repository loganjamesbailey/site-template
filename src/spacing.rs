//! Fibonacci spacing scale.
//!
//! The published steps are 4, 7, 11, 18, 29, 47, 76, 123, 199. From 7 onward
//! each step is `round(previous * phi)`. The first step is not: `round(4 * phi)`
//! is 6, and the scale still uses the Fibonacci recurrence with seeds 4 and 7.
//!
//! [`nearest_space`] picks a step on this fixed scale. It does not grow new
//! Fibonacci terms. Ties resolve to the smaller step.

use std::fmt;

/// Number of published spacing steps.
pub const SCALE_LEN: usize = 9;

/// A step on the published spacing scale.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum Space {
    /// 4px. Micro gaps.
    Xs = 0,
    /// 7px. Tight relationships.
    Sm = 1,
    /// 11px. Default inner padding.
    Md = 2,
    /// 18px. Related groups.
    Lg = 3,
    /// 29px. Section sub-groups.
    Xl = 4,
    /// 47px. Section padding.
    X2l = 5,
    /// 76px. Major sections.
    X3l = 6,
    /// 123px. Page-level rhythm.
    X4l = 7,
    /// 199px. Dramatic separation.
    X5l = 8,
}

impl Space {
    /// Every step, ascending.
    pub const ALL: [Space; SCALE_LEN] = [
        Self::Xs,
        Self::Sm,
        Self::Md,
        Self::Lg,
        Self::Xl,
        Self::X2l,
        Self::X3l,
        Self::X4l,
        Self::X5l,
    ];

    /// Pixel length of this step.
    pub const fn px(self) -> u32 {
        scale()[self as usize]
    }

    /// Custom property name, including the leading `--`.
    pub const fn css_name(self) -> &'static str {
        match self {
            Self::Xs => "--space-xs",
            Self::Sm => "--space-sm",
            Self::Md => "--space-md",
            Self::Lg => "--space-lg",
            Self::Xl => "--space-xl",
            Self::X2l => "--space-2xl",
            Self::X3l => "--space-3xl",
            Self::X4l => "--space-4xl",
            Self::X5l => "--space-5xl",
        }
    }

    /// CSS length for this step.
    pub fn css_value(self) -> String {
        format!("{}px", self.px())
    }

    /// What the step is for, from the spacing usage guide.
    pub const fn usage(self) -> &'static str {
        match self {
            Self::Xs => "Micro gaps",
            Self::Sm => "Tight relationships",
            Self::Md => "Default inner padding",
            Self::Lg => "Related groups",
            Self::Xl => "Section sub-groups",
            Self::X2l => "Section padding",
            Self::X3l => "Major sections",
            Self::X4l => "Page-level rhythm",
            Self::X5l => "Dramatic separation",
        }
    }
}

/// Canonical nine-step scale. Seeds are 4 and 7; later terms are their sum.
pub const fn scale() -> [u32; SCALE_LEN] {
    let mut out = [0u32; SCALE_LEN];
    out[0] = 4;
    out[1] = 7;
    let mut i = 2;
    while i < SCALE_LEN {
        out[i] = match out[i - 1].checked_add(out[i - 2]) {
            Some(n) => n,
            None => panic!("canonical spacing scale overflowed u32"),
        };
        i += 1;
    }
    out
}

/// Build `len` Fibonacci terms from `first` and `second`.
///
/// `len == 1` returns just `first`. Overflow of `u32` is an error, not a wrap.
pub fn fibonacci(first: u32, second: u32, len: usize) -> Result<Vec<u32>, SpacingError> {
    if len == 0 {
        return Err(SpacingError::Empty);
    }
    let mut out = Vec::with_capacity(len);
    out.push(first);
    if len == 1 {
        return Ok(out);
    }
    out.push(second);
    while out.len() < len {
        let last = out[out.len() - 1];
        let prev = out[out.len() - 2];
        let next = last.checked_add(prev).ok_or(SpacingError::Overflow)?;
        out.push(next);
    }
    Ok(out)
}

/// Nearest published spacing step to `px`.
///
/// Values outside the scale clamp to the nearest end. When two steps are the
/// same distance away, the smaller step wins.
pub fn nearest_space(px: u32) -> Space {
    let mut best = Space::Xs;
    let mut best_dist = u32::MAX;
    for step in Space::ALL {
        let dist = px.abs_diff(step.px());
        if dist < best_dist {
            best = step;
            best_dist = dist;
        }
    }
    best
}

/// Errors from the general Fibonacci builder.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SpacingError {
    /// A scale of length zero was requested.
    Empty,
    /// The next term did not fit in `u32`.
    Overflow,
}

impl fmt::Display for SpacingError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Empty => write!(f, "a spacing scale needs at least one step"),
            Self::Overflow => write!(f, "fibonacci term overflowed u32"),
        }
    }
}

impl std::error::Error for SpacingError {}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::phi::phi;

    #[test]
    fn canonical_scale_matches_the_recurrence_builder() {
        let built = fibonacci(4, 7, SCALE_LEN).unwrap();
        assert_eq!(built.as_slice(), scale().as_slice());
        assert_eq!(
            Space::ALL.map(Space::px),
            [4, 7, 11, 18, 29, 47, 76, 123, 199]
        );
    }

    #[test]
    fn recurrence_and_phi_rounding() {
        let steps = scale();
        for window in steps.windows(3) {
            assert_eq!(window[2], window[0] + window[1]);
        }
        let rounded_from_seed = (f64::from(steps[0]) * phi()).round() as u32;
        assert_eq!(rounded_from_seed, 6);
        assert_ne!(rounded_from_seed, steps[1]);
        for pair in steps.windows(2).skip(1) {
            let rounded = (f64::from(pair[0]) * phi()).round() as u32;
            assert_eq!(rounded, pair[1]);
        }
    }

    #[test]
    fn nearest_resolves_ties_toward_the_smaller_step() {
        assert_eq!(nearest_space(0), Space::Xs);
        assert_eq!(nearest_space(4), Space::Xs);
        assert_eq!(nearest_space(9), Space::Sm);
        assert_eq!(nearest_space(38), Space::Xl);
        assert_eq!(nearest_space(161), Space::X4l);
        assert_eq!(nearest_space(10_000), Space::X5l);
        assert_eq!(nearest_space(u32::MAX), Space::X5l);
    }

    #[test]
    fn nearest_matches_absolute_distance_for_every_pixel_through_250() {
        for px in 0..250 {
            let chosen = nearest_space(px);
            for other in Space::ALL {
                let best = px.abs_diff(chosen.px());
                let alt = px.abs_diff(other.px());
                assert!(
                    best < alt || (best == alt && chosen.px() <= other.px()),
                    "{px} chose {chosen:?} over {other:?}"
                );
            }
        }
    }

    #[test]
    fn builder_reports_overflow_and_empty() {
        assert_eq!(fibonacci(1, 1, 0).unwrap_err(), SpacingError::Empty);
        assert_eq!(
            fibonacci(u32::MAX, u32::MAX, 3).unwrap_err(),
            SpacingError::Overflow
        );
        assert_eq!(fibonacci(4, 7, 1).unwrap(), vec![4]);
    }
}
