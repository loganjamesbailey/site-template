//! Font roles and line heights.
//!
//! A project has exactly three stacks: display, body, and accent. Display
//! uses the type scale from `xl` upward, body uses `sm` through `lg`, and
//! accent uses `xs` through `base`. Line heights are the published literals:
//! body `1.618`, headlines `1.1` inside the inclusive `1.05`–`1.15` band,
//! captions `1.4`.

use crate::decimal::{parse_milli, DecimalError};
use crate::phi::phi;
use crate::type_scale::TypeStep;
use std::fmt;

/// The three font roles.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FontRole {
    /// Headlines, hero text, and navigation.
    Display,
    /// Paragraphs and UI labels.
    Body,
    /// Captions, metadata, and code.
    Accent,
}

impl FontRole {
    /// Display, body, and accent.
    pub const ALL: [FontRole; 3] = [Self::Display, Self::Body, Self::Accent];

    /// Custom property name, including the leading `--`.
    pub const fn css_name(self) -> &'static str {
        match self {
            Self::Display => "--font-display",
            Self::Body => "--font-body",
            Self::Accent => "--font-accent",
        }
    }

    /// Smallest and largest type step this role may use, inclusive.
    pub const fn scale_bounds(self) -> (TypeStep, TypeStep) {
        match self {
            Self::Display => (TypeStep::Xl, TypeStep::X5l),
            Self::Body => (TypeStep::Sm, TypeStep::Lg),
            Self::Accent => (TypeStep::Xs, TypeStep::Base),
        }
    }
}

/// Published body line height, three decimal places.
pub const BODY_LINE_HEIGHT: &str = "1.618";
/// Published headline line height.
pub const HEADLINE_LINE_HEIGHT: &str = "1.1";
/// Published caption line height.
pub const CAPTION_LINE_HEIGHT: &str = "1.4";
/// Inclusive lower bound of the headline line-height band.
pub const HEADLINE_LINE_HEIGHT_MIN: &str = "1.05";
/// Inclusive upper bound of the headline line-height band.
pub const HEADLINE_LINE_HEIGHT_MAX: &str = "1.15";

/// `true` when `literal` sits inside the inclusive headline band.
pub fn headline_line_height_in_range(literal: &str) -> Result<bool, DecimalError> {
    let value = parse_milli(literal)?;
    let min = parse_milli(HEADLINE_LINE_HEIGHT_MIN)?;
    let max = parse_milli(HEADLINE_LINE_HEIGHT_MAX)?;
    Ok((min..=max).contains(&value))
}

/// `true` when `step` is inside the role's published range.
pub fn role_allows(role: FontRole, step: TypeStep) -> bool {
    let (min, max) = role.scale_bounds();
    let order = TypeStep::ALL;
    let start = order.iter().position(|item| *item == min);
    let end = order.iter().position(|item| *item == max);
    let at = order.iter().position(|item| *item == step);
    match (start, end, at) {
        (Some(start), Some(end), Some(at)) => (start..=end).contains(&at),
        _ => false,
    }
}

/// A CSS generic family the token system accepts.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum GenericFamily {
    /// `serif`.
    Serif,
    /// `sans-serif`.
    SansSerif,
    /// `monospace`.
    Monospace,
}

impl GenericFamily {
    /// CSS keyword in lowercase.
    pub const fn css(self) -> &'static str {
        match self {
            Self::Serif => "serif",
            Self::SansSerif => "sans-serif",
            Self::Monospace => "monospace",
        }
    }

    fn parse(value: &str) -> Result<Self, FontError> {
        match value.trim().to_ascii_lowercase().as_str() {
            "serif" => Ok(Self::Serif),
            "sans-serif" => Ok(Self::SansSerif),
            "monospace" => Ok(Self::Monospace),
            _ => Err(FontError::Generic),
        }
    }
}

/// One font stack: a family name plus one generic.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FontStack {
    /// The specific family, without surrounding quotes.
    pub family: String,
    /// The fallback generic.
    pub generic: GenericFamily,
}

impl FontStack {
    /// CSS `font-family` value. The family is quoted.
    pub fn css_value(&self) -> String {
        let escaped = self.family.replace('\\', "\\\\").replace('\'', "\\'");
        format!("'{escaped}', {}", self.generic.css())
    }
}

/// The three required stacks.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProjectFonts {
    /// `--font-display`.
    pub display: FontStack,
    /// `--font-body`.
    pub body: FontStack,
    /// `--font-accent`.
    pub accent: FontStack,
}

/// Parse `Family, generic` or `'Family Name', generic`.
pub fn parse_font_stack(value: &str) -> Result<FontStack, FontError> {
    let items = split_font_list(value)?;
    if items.len() != 2 {
        return Err(FontError::Count);
    }
    let family = unquote(&items[0])?;
    if family.is_empty() {
        return Err(FontError::EmptyFamily);
    }
    let generic = GenericFamily::parse(&items[1])?;
    Ok(FontStack { family, generic })
}

fn split_font_list(value: &str) -> Result<Vec<String>, FontError> {
    let mut items = Vec::new();
    let mut current = String::new();
    let mut quote: Option<char> = None;
    let mut chars = value.chars().peekable();
    while let Some(ch) = chars.next() {
        if let Some(open) = quote {
            if ch == '\\' {
                match chars.next() {
                    Some(escaped) => current.push(escaped),
                    None => return Err(FontError::Quote),
                }
                continue;
            }
            current.push(ch);
            if ch == open {
                quote = None;
            }
            continue;
        }
        match ch {
            '\'' | '"' => {
                quote = Some(ch);
                current.push(ch);
            }
            ',' => {
                items.push(current.trim().to_string());
                current.clear();
            }
            _ => current.push(ch),
        }
    }
    if quote.is_some() {
        return Err(FontError::Quote);
    }
    if !current.trim().is_empty() {
        items.push(current.trim().to_string());
    }
    Ok(items)
}

fn unquote(value: &str) -> Result<String, FontError> {
    let value = value.trim();
    let mut chars = value.chars();
    let first = chars.next();
    let last = value.chars().next_back();
    if value.len() >= 2
        && matches!(
            (first, last),
            (Some('\''), Some('\'')) | (Some('"'), Some('"'))
        )
    {
        return Ok(value[1..value.len() - 1].trim().to_string());
    }
    if value.contains('\'') || value.contains('"') {
        return Err(FontError::Quote);
    }
    Ok(value.to_string())
}

/// Font-stack parse failures.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FontError {
    /// Not exactly one family and one generic.
    Count,
    /// The family name is empty.
    EmptyFamily,
    /// Quotes were unbalanced, or a quote was left inside an unquoted name.
    Quote,
    /// The generic is not `serif`, `sans-serif`, or `monospace`.
    Generic,
}

impl fmt::Display for FontError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Count => write!(f, "a font stack needs one family and one generic"),
            Self::EmptyFamily => write!(f, "font family is empty"),
            Self::Quote => write!(f, "font family quotes are unbalanced"),
            Self::Generic => write!(f, "generic family must be serif, sans-serif, or monospace"),
        }
    }
}

impl std::error::Error for FontError {}

/// Body line height is `phi` rounded to three decimals.
pub fn body_line_height_matches_phi() -> Result<bool, DecimalError> {
    let published = parse_milli(BODY_LINE_HEIGHT)?;
    let rounded = (phi() * 1000.0).round();
    Ok(rounded == f64::from(published))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roles_cover_the_published_ranges_and_nothing_outside_them() {
        assert!(role_allows(FontRole::Display, TypeStep::Xl));
        assert!(role_allows(FontRole::Display, TypeStep::X5l));
        assert!(!role_allows(FontRole::Display, TypeStep::Lg));
        assert!(role_allows(FontRole::Body, TypeStep::Sm));
        assert!(role_allows(FontRole::Body, TypeStep::Lg));
        assert!(!role_allows(FontRole::Body, TypeStep::Xs));
        assert!(role_allows(FontRole::Accent, TypeStep::Xs));
        assert!(role_allows(FontRole::Accent, TypeStep::Base));
        assert!(!role_allows(FontRole::Accent, TypeStep::Lg));
        assert_eq!(FontRole::ALL.len(), 3);
    }

    #[test]
    fn line_heights_and_font_stacks() {
        assert!(headline_line_height_in_range(HEADLINE_LINE_HEIGHT).unwrap());
        assert!(headline_line_height_in_range(HEADLINE_LINE_HEIGHT_MIN).unwrap());
        assert!(headline_line_height_in_range(HEADLINE_LINE_HEIGHT_MAX).unwrap());
        assert!(!headline_line_height_in_range("1.04").unwrap());
        assert!(!headline_line_height_in_range("1.16").unwrap());
        assert!(body_line_height_matches_phi().unwrap());
        assert_eq!(parse_milli(CAPTION_LINE_HEIGHT).unwrap(), 1400);
        let stack = parse_font_stack("'Playfair Display', serif").unwrap();
        assert_eq!(stack.family, "Playfair Display");
        assert_eq!(stack.generic, GenericFamily::Serif);
        assert_eq!(
            parse_font_stack("JetBrains Mono, MONOSPACE")
                .unwrap()
                .generic,
            GenericFamily::Monospace
        );
        assert_eq!(
            parse_font_stack(r"'O\'Brien', serif").unwrap().family,
            "O'Brien"
        );
        assert_eq!(
            parse_font_stack(", serif").unwrap_err(),
            FontError::EmptyFamily
        );
        assert_eq!(
            parse_font_stack("'Playfair Display', fantasy").unwrap_err(),
            FontError::Generic
        );
    }
}
