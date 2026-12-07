//! Transition durations.
//!
//! The published shorthands are `0.2s ease`, `0.3s ease`, and
//! `0.5s ease-in-out`. Reduced motion replaces the duration with `0.01ms`
//! and leaves the easing token unchanged. Durations are integer nanoseconds
//! parsed from those spellings, so `0.2` cannot drift through binary floats.

use std::fmt;

/// A published transition.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TransitionKind {
    /// 0.2s ease.
    Fast,
    /// 0.3s ease.
    Default,
    /// 0.5s ease-in-out.
    Slow,
}

/// Easing keywords used by the token system.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Easing {
    /// `ease`.
    Ease,
    /// `ease-in-out`.
    EaseInOut,
}

impl Easing {
    /// CSS keyword.
    pub const fn css(self) -> &'static str {
        match self {
            Self::Ease => "ease",
            Self::EaseInOut => "ease-in-out",
        }
    }
}

/// Reduced-motion duration. `0.01ms`.
pub const REDUCED_MOTION_CSS: &str = "0.01ms";
/// Reduced-motion duration in nanoseconds.
pub const REDUCED_MOTION_NANOS: u64 = 10_000;

impl TransitionKind {
    /// Custom property name, including the leading `--`.
    pub const fn css_name(self) -> &'static str {
        match self {
            Self::Fast => "--transition-fast",
            Self::Default => "--transition-default",
            Self::Slow => "--transition-slow",
        }
    }

    /// Published shorthand.
    pub const fn css_value(self) -> &'static str {
        match self {
            Self::Fast => "0.2s ease",
            Self::Default => "0.3s ease",
            Self::Slow => "0.5s ease-in-out",
        }
    }

    /// Duration in nanoseconds, ignoring reduced motion.
    pub const fn nanos(self) -> u64 {
        match self {
            Self::Fast => 200_000_000,
            Self::Default => 300_000_000,
            Self::Slow => 500_000_000,
        }
    }

    /// Easing keyword for this transition.
    pub const fn easing(self) -> Easing {
        match self {
            Self::Fast | Self::Default => Easing::Ease,
            Self::Slow => Easing::EaseInOut,
        }
    }
}

/// Duration to apply. Reduced motion wins over the published duration.
pub fn effective_duration_nanos(kind: TransitionKind, prefers_reduced_motion: bool) -> u64 {
    if prefers_reduced_motion {
        REDUCED_MOTION_NANOS
    } else {
        kind.nanos()
    }
}

/// Parse a duration token such as `0.2s` or `0.01ms` into nanoseconds.
///
/// The number is scaled in integer arithmetic. A fractional digit that does
/// not divide the unit evenly is rejected rather than rounded.
pub fn parse_duration_nanos(literal: &str) -> Result<u64, MotionError> {
    let (number, unit_nanos) = if let Some(number) = literal.strip_suffix("ms") {
        (number, 1_000_000u64)
    } else if let Some(number) = literal.strip_suffix('s') {
        (number, 1_000_000_000u64)
    } else {
        return Err(MotionError::Duration);
    };
    decimal_to_nanos(number, unit_nanos)
}

fn decimal_to_nanos(literal: &str, unit_nanos: u64) -> Result<u64, MotionError> {
    if literal.is_empty() || literal == "." {
        return Err(MotionError::Duration);
    }
    let (whole, frac) = match literal.split_once('.') {
        Some((whole, frac)) => (whole, frac),
        None => (literal, ""),
    };
    if whole.is_empty()
        || !whole.bytes().all(|byte| byte.is_ascii_digit())
        || !frac.bytes().all(|byte| byte.is_ascii_digit())
    {
        return Err(MotionError::Duration);
    }
    let whole: u64 = whole.parse().map_err(|_| MotionError::Duration)?;
    let mut divisor = 1u64;
    let mut frac_value = 0u64;
    for digit in frac.bytes() {
        divisor = divisor.checked_mul(10).ok_or(MotionError::Duration)?;
        frac_value = frac_value
            .checked_mul(10)
            .and_then(|value| value.checked_add(u64::from(digit - b'0')))
            .ok_or(MotionError::Duration)?;
    }
    if unit_nanos % divisor != 0 {
        return Err(MotionError::Duration);
    }
    let whole_nanos = whole.checked_mul(unit_nanos).ok_or(MotionError::Duration)?;
    let frac_nanos = frac_value
        .checked_mul(unit_nanos / divisor)
        .ok_or(MotionError::Duration)?;
    whole_nanos
        .checked_add(frac_nanos)
        .ok_or(MotionError::Duration)
}

/// Parse a transition shorthand into nanoseconds and an optional easing.
pub fn parse_transition(value: &str) -> Result<(u64, Option<Easing>), MotionError> {
    let mut parts = value.split_whitespace();
    let duration = parts.next().ok_or(MotionError::Duration)?;
    let easing = match parts.next() {
        None => None,
        Some("ease") => Some(Easing::Ease),
        Some("ease-in-out") => Some(Easing::EaseInOut),
        Some(_) => return Err(MotionError::Easing),
    };
    if parts.next().is_some() {
        return Err(MotionError::Easing);
    }
    Ok((parse_duration_nanos(duration)?, easing))
}

/// Motion parse failures.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MotionError {
    /// The duration was missing, not a number, or not an exact nanosecond count.
    Duration,
    /// The easing keyword is not one the token system publishes.
    Easing,
}

impl fmt::Display for MotionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Duration => write!(f, "duration is not an exact published time"),
            Self::Easing => write!(f, "easing must be ease or ease-in-out"),
        }
    }
}

impl std::error::Error for MotionError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn published_shorthands_parse_to_the_integer_durations() {
        for kind in [
            TransitionKind::Fast,
            TransitionKind::Default,
            TransitionKind::Slow,
        ] {
            let (nanos, easing) = parse_transition(kind.css_value()).unwrap();
            assert_eq!(nanos, kind.nanos());
            assert_eq!(easing, Some(kind.easing()));
            assert!(effective_duration_nanos(kind, true) < kind.nanos());
        }
        assert_eq!(
            parse_duration_nanos(REDUCED_MOTION_CSS).unwrap(),
            REDUCED_MOTION_NANOS
        );
        assert_eq!(effective_duration_nanos(TransitionKind::Slow, true), 10_000);
        assert_eq!(
            parse_transition("1s linear").unwrap_err(),
            MotionError::Easing
        );
        assert_eq!(
            parse_duration_nanos("0.0000000001s").unwrap_err(),
            MotionError::Duration
        );
    }
}
