//! Seven-group palette rules.
//!
//! Every project has the same token names. Values change. The checks that
//! have a decision procedure are: no pure `#fff` or `#000`, dark surfaces
//! ascend canvas < surface < border by relative luminance, a section uses
//! two or three groups, and warm is reserved for interactive elements.

use std::fmt;

/// Palette groups. The set is fixed; the hues are not.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ColorGroup {
    /// Brand identity.
    Primary,
    /// Supporting hue.
    Secondary,
    /// Highlight and emphasis.
    Accent,
    /// Decorative depth.
    Signature,
    /// Interactive elements only.
    Warm,
    /// Surfaces and elevation.
    Dark,
    /// Text and readable content.
    Light,
}

impl ColorGroup {
    /// The seven groups, in architecture order.
    pub const ALL: [ColorGroup; 7] = [
        Self::Primary,
        Self::Secondary,
        Self::Accent,
        Self::Signature,
        Self::Warm,
        Self::Dark,
        Self::Light,
    ];

    /// Index in [`ColorGroup::ALL`].
    pub const fn index(self) -> usize {
        match self {
            Self::Primary => 0,
            Self::Secondary => 1,
            Self::Accent => 2,
            Self::Signature => 3,
            Self::Warm => 4,
            Self::Dark => 5,
            Self::Light => 6,
        }
    }

    /// Role sentence from the color architecture table.
    pub const fn role(self) -> &'static str {
        match self {
            Self::Primary => "Brand identity, main visual anchor",
            Self::Secondary => "Supporting hue, contrast to primary",
            Self::Accent => "Highlight, callout, emphasis",
            Self::Signature => "Gradients, decorative depth",
            Self::Warm => "Interactive elements only",
            Self::Dark => "Surfaces and elevation",
            Self::Light => "Text and readable content",
        }
    }
}

/// An sRGB color. Omitted alpha in CSS is stored as opaque (`255`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Rgb {
    /// Red channel.
    pub r: u8,
    /// Green channel.
    pub g: u8,
    /// Blue channel.
    pub b: u8,
    /// Alpha channel. `255` is opaque.
    pub a: u8,
}

impl Rgb {
    /// Opaque color.
    pub const fn new(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b, a: 255 }
    }

    /// `true` when the RGB channels are `#000` or `#fff`. Alpha is ignored.
    pub const fn is_pure_extreme(self) -> bool {
        let black = self.r == 0 && self.g == 0 && self.b == 0;
        let white = self.r == 255 && self.g == 255 && self.b == 255;
        black || white
    }

    /// sRGB relative luminance, ignoring alpha. `0` is black and `1` is white.
    pub fn relative_luminance(self) -> f64 {
        fn linear(channel: u8) -> f64 {
            let encoded = f64::from(channel) / 255.0;
            if encoded <= 0.04045 {
                encoded / 12.92
            } else {
                ((encoded + 0.055) / 1.055).powf(2.4)
            }
        }
        0.2126 * linear(self.r) + 0.7152 * linear(self.g) + 0.0722 * linear(self.b)
    }
}

/// How a color is being used.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ElementKind {
    /// A control the person activates.
    Interactive,
    /// Everything else.
    Static,
}

/// Failures from [`check_color_use`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ColorUse {
    /// Warm was applied to something that is not interactive.
    WarmOnStatic,
}

impl fmt::Display for ColorUse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::WarmOnStatic => write!(f, "warm is reserved for interactive elements"),
        }
    }
}

impl std::error::Error for ColorUse {}

/// Enforce the warm-is-interactive rule.
pub fn check_color_use(group: ColorGroup, kind: ElementKind) -> Result<(), ColorUse> {
    if group == ColorGroup::Warm && kind != ElementKind::Interactive {
        Err(ColorUse::WarmOnStatic)
    } else {
        Ok(())
    }
}

/// One project palette. Field names match the CSS custom properties.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Palette {
    /// `--primary`.
    pub primary: Rgb,
    /// `--primary-dark`.
    pub primary_dark: Rgb,
    /// `--secondary`.
    pub secondary: Rgb,
    /// `--secondary-dark`.
    pub secondary_dark: Rgb,
    /// `--accent`.
    pub accent: Rgb,
    /// `--signature`.
    pub signature: Rgb,
    /// `--signature-dark`.
    pub signature_dark: Rgb,
    /// `--signature-deep`.
    pub signature_deep: Rgb,
    /// `--warm`.
    pub warm: Rgb,
    /// `--warm-dark`.
    pub warm_dark: Rgb,
    /// `--dark-canvas`.
    pub dark_canvas: Rgb,
    /// `--dark-surface`.
    pub dark_surface: Rgb,
    /// `--dark-border`.
    pub dark_border: Rgb,
    /// `--light-primary`.
    pub light_primary: Rgb,
    /// `--light-muted`.
    pub light_muted: Rgb,
}

impl Palette {
    /// Every color token as `(css name, group, color)`.
    pub fn tokens(self) -> [(&'static str, ColorGroup, Rgb); 15] {
        [
            ("--primary", ColorGroup::Primary, self.primary),
            ("--primary-dark", ColorGroup::Primary, self.primary_dark),
            ("--secondary", ColorGroup::Secondary, self.secondary),
            (
                "--secondary-dark",
                ColorGroup::Secondary,
                self.secondary_dark,
            ),
            ("--accent", ColorGroup::Accent, self.accent),
            ("--signature", ColorGroup::Signature, self.signature),
            (
                "--signature-dark",
                ColorGroup::Signature,
                self.signature_dark,
            ),
            (
                "--signature-deep",
                ColorGroup::Signature,
                self.signature_deep,
            ),
            ("--warm", ColorGroup::Warm, self.warm),
            ("--warm-dark", ColorGroup::Warm, self.warm_dark),
            ("--dark-canvas", ColorGroup::Dark, self.dark_canvas),
            ("--dark-surface", ColorGroup::Dark, self.dark_surface),
            ("--dark-border", ColorGroup::Dark, self.dark_border),
            ("--light-primary", ColorGroup::Light, self.light_primary),
            ("--light-muted", ColorGroup::Light, self.light_muted),
        ]
    }
}

/// A palette rule that failed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PaletteError {
    /// A token is `#fff` or `#000`.
    PureExtreme {
        /// Custom property name.
        token: &'static str,
    },
    /// Canvas, surface, and border are not strictly increasing in luminance.
    ElevationOrder,
}

impl fmt::Display for PaletteError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::PureExtreme { token } => write!(f, "{token} is pure black or pure white"),
            Self::ElevationOrder => write!(
                f,
                "dark surfaces must ascend canvas < surface < border by relative luminance"
            ),
        }
    }
}

impl std::error::Error for PaletteError {}

/// Result of checking a palette.
#[derive(Clone, Debug, PartialEq, Eq)]
#[must_use]
pub struct PaletteReport {
    /// Rules that the palette breaks.
    pub errors: Vec<PaletteError>,
}

impl PaletteReport {
    /// `true` when no rule failed.
    pub fn is_ok(&self) -> bool {
        self.errors.is_empty()
    }
}

/// Check pure extremes and dark-surface order.
pub fn validate_palette(palette: &Palette) -> PaletteReport {
    let mut errors = Vec::new();
    for (token, _, color) in palette.tokens() {
        if color.is_pure_extreme() {
            errors.push(PaletteError::PureExtreme { token });
        }
    }
    let canvas = palette.dark_canvas.relative_luminance();
    let surface = palette.dark_surface.relative_luminance();
    let border = palette.dark_border.relative_luminance();
    if !(canvas < surface && surface < border) {
        errors.push(PaletteError::ElevationOrder);
    }
    PaletteReport { errors }
}

/// A section-level color rule.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SectionIssue {
    /// The section named no palette groups.
    Empty,
    /// More than three distinct groups.
    TooMany {
        /// How many distinct groups were present.
        count: usize,
    },
    /// Only one group. The architecture asks for two or three.
    Sparse,
}

impl fmt::Display for SectionIssue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Empty => write!(f, "a section needs at least one palette group"),
            Self::TooMany { count } => {
                write!(f, "a section uses {count} palette groups; the maximum is 3")
            }
            Self::Sparse => {
                write!(
                    f,
                    "a section uses one palette group; two or three is the rule"
                )
            }
        }
    }
}

/// Failures for a section's palette groups.
#[derive(Clone, Debug, PartialEq, Eq)]
#[must_use]
pub struct SectionReport {
    /// The section is empty or outside the two-to-three group rule.
    pub errors: Vec<SectionIssue>,
}

impl SectionReport {
    /// `true` when the section uses two or three distinct groups.
    pub fn is_ok(&self) -> bool {
        self.errors.is_empty()
    }
}

/// Count distinct groups. The architecture allows two or three, and nothing else.
pub fn validate_section(groups: &[ColorGroup]) -> SectionReport {
    let mut seen = [false; 7];
    for group in groups {
        seen[group.index()] = true;
    }
    let count = seen.iter().filter(|present| **present).count();
    let mut errors = Vec::new();
    match count {
        0 => errors.push(SectionIssue::Empty),
        1 => errors.push(SectionIssue::Sparse),
        2 | 3 => {}
        _ => errors.push(SectionIssue::TooMany { count }),
    }
    SectionReport { errors }
}

/// Parse `#RGB`, `#RGBA`, `#RRGGBB`, or `#RRGGBBAA`.
///
/// The words `white` and `black` parse as `#fff` and `#000`. Palette
/// validation rejects those extremes. Any other CSS color syntax is unsupported.
pub fn parse_css_color(input: &str) -> Result<Rgb, ColorParseError> {
    let value = input.trim();
    if value.eq_ignore_ascii_case("white") {
        return Ok(Rgb::new(255, 255, 255));
    }
    if value.eq_ignore_ascii_case("black") {
        return Ok(Rgb::new(0, 0, 0));
    }
    let hex = value
        .strip_prefix('#')
        .ok_or(ColorParseError::Unsupported)?;
    if hex.is_empty() || !hex.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return Err(ColorParseError::Hex);
    }
    let expanded = match hex.len() {
        3 | 4 => hex.chars().flat_map(|ch| [ch, ch]).collect::<String>(),
        6 | 8 => hex.to_string(),
        _ => return Err(ColorParseError::Hex),
    };
    let r = channel(&expanded, 0)?;
    let g = channel(&expanded, 2)?;
    let b = channel(&expanded, 4)?;
    let a = if expanded.len() == 8 {
        channel(&expanded, 6)?
    } else {
        255
    };
    Ok(Rgb { r, g, b, a })
}

fn channel(hex: &str, offset: usize) -> Result<u8, ColorParseError> {
    let digits = hex.get(offset..offset + 2).ok_or(ColorParseError::Hex)?;
    u8::from_str_radix(digits, 16).map_err(|_| ColorParseError::Hex)
}

/// Failures from [`parse_css_color`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ColorParseError {
    /// The hex digits are missing, the wrong length, or not hexadecimal.
    Hex,
    /// Not a hex color and not the words `white` or `black`.
    Unsupported,
}

impl fmt::Display for ColorParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Hex => write!(f, "color is not a 3, 4, 6, or 8 digit hex value"),
            Self::Unsupported => write!(f, "only hex colors are accepted"),
        }
    }
}

impl std::error::Error for ColorParseError {}

/// Elevation is a background token. There is no shadow.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Elevation {
    /// Page background.
    Canvas,
    /// Cards, nav, and other raised surfaces.
    Surface,
    /// Borders and dividers.
    Border,
}

impl Elevation {
    /// All three levels, from the canvas up.
    pub const ALL: [Elevation; 3] = [Self::Canvas, Self::Surface, Self::Border];

    /// Custom property that paints this level.
    pub const fn background_token(self) -> &'static str {
        match self {
            Self::Canvas => "--dark-canvas",
            Self::Surface => "--dark-surface",
            Self::Border => "--dark-border",
        }
    }

    /// Always `None`. The system does not use drop shadows.
    pub const fn box_shadow(self) -> Option<&'static str> {
        match self {
            Self::Canvas | Self::Surface | Self::Border => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn luminance_endpoints_and_hex_expansion() {
        assert_eq!(Rgb::new(0, 0, 0).relative_luminance(), 0.0);
        assert_eq!(Rgb::new(255, 255, 255).relative_luminance(), 1.0);
        let gray = Rgb::new(128, 128, 128).relative_luminance();
        assert!((gray - 0.21586050011389923).abs() < 1e-12);
        assert_eq!(parse_css_color("#abc").unwrap(), Rgb::new(0xaa, 0xbb, 0xcc));
        assert_eq!(parse_css_color("#abcd").unwrap().a, 0xdd);
        assert!(parse_css_color("#fff").unwrap().is_pure_extreme());
        assert!(parse_css_color("#00000000").unwrap().is_pure_extreme());
        assert!(parse_css_color("white").unwrap().is_pure_extreme());
        assert!(parse_css_color("black").unwrap().is_pure_extreme());
        assert!(!parse_css_color("#010101").unwrap().is_pure_extreme());
    }

    #[test]
    fn warm_section_and_shadow_rules() {
        assert_eq!(
            check_color_use(ColorGroup::Warm, ElementKind::Static).unwrap_err(),
            ColorUse::WarmOnStatic
        );
        assert!(check_color_use(ColorGroup::Warm, ElementKind::Interactive).is_ok());
        assert!(check_color_use(ColorGroup::Primary, ElementKind::Interactive).is_ok());
        assert!(!validate_section(&[]).is_ok());
        assert!(!validate_section(&[ColorGroup::Dark]).is_ok());
        assert!(validate_section(&[ColorGroup::Dark, ColorGroup::Light, ColorGroup::Warm]).is_ok());
        let many = [
            ColorGroup::Primary,
            ColorGroup::Secondary,
            ColorGroup::Accent,
            ColorGroup::Light,
        ];
        assert!(!validate_section(&many).is_ok());
        assert!(Elevation::ALL
            .iter()
            .all(|level| level.box_shadow().is_none()));
        assert_eq!(ColorGroup::ALL.len(), 7);
        for group in ColorGroup::ALL {
            assert_eq!(ColorGroup::ALL[group.index()], group);
        }
    }
}
