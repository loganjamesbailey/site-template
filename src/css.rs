//! CSS custom properties.
//!
//! [`universal_declarations`] is the published `:root` contract, built from
//! the token math. [`custom_properties`] reads those declarations back out of
//! a stylesheet. [`parse_project_theme`] reads the one file that changes per
//! project: fifteen colors and three font stacks.

use crate::color::{
    parse_css_color, validate_palette, ColorParseError, Palette, PaletteError, Rgb,
};
use crate::layout::LayoutKind;
use crate::motion::TransitionKind;
use crate::phi::{golden_angle_css, phi_css, phi_inv_css, phi_inv_sq_css};
use crate::radius::{radius_for, Radius, RadiusUse};
use crate::spacing::Space;
use crate::type_scale::TypeStep;
use crate::typography::{parse_font_stack, FontError, FontRole, FontStack, ProjectFonts};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

/// One custom property.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Declaration {
    /// Name, including the leading `--`.
    pub name: &'static str,
    /// The published value, with its unit.
    pub value: String,
}

/// A parsed project token file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProjectTheme {
    /// The fifteen color tokens.
    pub palette: Palette,
    /// Display, body, and accent.
    pub fonts: ProjectFonts,
}

/// Universal `:root` declarations, in the same order as `design-tokens.css`.
pub fn universal_declarations() -> Vec<Declaration> {
    let mut out = Vec::with_capacity(30);
    for step in TypeStep::ALL {
        out.push(Declaration {
            name: step.css_name(),
            value: step.css_value(),
        });
    }
    for step in Space::ALL {
        out.push(Declaration {
            name: step.css_name(),
            value: step.css_value(),
        });
    }
    out.push(decl("--radius-petal-sm", radius_for(RadiusUse::Control)));
    out.push(decl("--radius-petal-md", radius_for(RadiusUse::Card)));
    out.push(decl("--radius-petal-lg", radius_for(RadiusUse::Feature)));
    out.push(decl("--radius-bloom", radius_for(RadiusUse::Circle)));
    out.push(decl("--radius-soft", radius_for(RadiusUse::Structural)));
    for kind in [
        TransitionKind::Fast,
        TransitionKind::Default,
        TransitionKind::Slow,
    ] {
        out.push(Declaration {
            name: kind.css_name(),
            value: kind.css_value().to_string(),
        });
    }
    out.push(Declaration {
        name: "--phi",
        value: phi_css(),
    });
    out.push(Declaration {
        name: "--phi-inv",
        value: phi_inv_css(),
    });
    out.push(Declaration {
        name: "--phi-inv-sq",
        value: phi_inv_sq_css(),
    });
    out.push(Declaration {
        name: "--golden-angle",
        value: golden_angle_css(),
    });
    out
}

fn decl(name: &'static str, radius: Radius) -> Declaration {
    Declaration {
        name,
        value: radius.css_value(),
    }
}

/// Published layout classes and their `grid-template-columns` values.
pub fn layout_classes() -> Result<Vec<(&'static str, String)>, crate::layout::LayoutError> {
    let kinds = [
        LayoutKind::Golden,
        LayoutKind::Golden3,
        LayoutKind::GoldenReverse,
    ];
    let mut out = Vec::with_capacity(kinds.len());
    for kind in kinds {
        out.push((kind.class_name(), kind.columns_css()?));
    }
    Ok(out)
}

const COLOR_NAMES: &[&str] = &[
    "--primary",
    "--primary-dark",
    "--secondary",
    "--secondary-dark",
    "--accent",
    "--signature",
    "--signature-dark",
    "--signature-deep",
    "--warm",
    "--warm-dark",
    "--dark-canvas",
    "--dark-surface",
    "--dark-border",
    "--light-primary",
    "--light-muted",
];

/// Read every custom property from every `:root` block.
pub fn custom_properties(css: &str) -> Result<Vec<(String, String)>, ParseFailure> {
    let stripped = strip_comments(css).map_err(|error| ParseFailure {
        errors: vec![error],
    })?;
    let bodies = root_bodies(&stripped).map_err(|error| ParseFailure {
        errors: vec![error],
    })?;
    let mut seen = BTreeSet::new();
    let mut out = Vec::new();
    let mut errors = Vec::new();
    for body in bodies {
        match declarations(&body) {
            Ok(pairs) => {
                for (name, value) in pairs {
                    if !seen.insert(name.clone()) {
                        errors.push(ParseError::Duplicate(name));
                    } else {
                        out.push((name, value));
                    }
                }
            }
            Err(found) => errors.extend(found),
        }
    }
    if errors.is_empty() {
        Ok(out)
    } else {
        Err(ParseFailure { errors })
    }
}

/// Parse `project-tokens.css` into colors and font stacks.
///
/// A successful result has already passed [`validate_palette`].
pub fn parse_project_theme(css: &str) -> Result<ProjectTheme, ParseFailure> {
    let props = custom_properties(css)?;
    let mut colors: BTreeMap<String, Rgb> = BTreeMap::new();
    let mut fonts: BTreeMap<String, FontStack> = BTreeMap::new();
    let mut failed = BTreeSet::new();
    let mut errors = Vec::new();

    for (name, value) in props {
        if COLOR_NAMES.contains(&name.as_str()) {
            match parse_css_color(&value) {
                Ok(color) => {
                    colors.insert(name, color);
                }
                Err(source) => {
                    failed.insert(name.clone());
                    errors.push(ParseError::Color {
                        property: name,
                        source,
                    });
                }
            }
        } else if FontRole::ALL.iter().any(|role| role.css_name() == name) {
            match parse_font_stack(&value) {
                Ok(stack) => {
                    fonts.insert(name, stack);
                }
                Err(source) => {
                    failed.insert(name.clone());
                    errors.push(ParseError::Font {
                        property: name,
                        source,
                    });
                }
            }
        } else {
            errors.push(ParseError::Unknown(name));
        }
    }

    for name in COLOR_NAMES {
        if !colors.contains_key(*name) && !failed.contains(*name) {
            errors.push(ParseError::Missing((*name).to_string()));
        }
    }
    for role in FontRole::ALL {
        let name = role.css_name();
        if !fonts.contains_key(name) && !failed.contains(name) {
            errors.push(ParseError::Missing(name.to_string()));
        }
    }
    if !errors.is_empty() {
        return Err(ParseFailure { errors });
    }

    let theme = ProjectTheme {
        palette: assemble_palette(&colors)?,
        fonts: ProjectFonts {
            display: require_font(&fonts, FontRole::Display.css_name())?,
            body: require_font(&fonts, FontRole::Body.css_name())?,
            accent: require_font(&fonts, FontRole::Accent.css_name())?,
        },
    };
    let report = validate_palette(&theme.palette);
    if !report.errors.is_empty() {
        return Err(ParseFailure {
            errors: report.errors.into_iter().map(ParseError::Palette).collect(),
        });
    }
    Ok(theme)
}

fn require_font(
    fonts: &BTreeMap<String, FontStack>,
    name: &str,
) -> Result<FontStack, ParseFailure> {
    fonts.get(name).cloned().ok_or_else(|| ParseFailure {
        errors: vec![ParseError::Missing(name.to_string())],
    })
}

fn assemble_palette(colors: &BTreeMap<String, Rgb>) -> Result<Palette, ParseFailure> {
    fn take(colors: &BTreeMap<String, Rgb>, name: &str) -> Result<Rgb, ParseFailure> {
        colors.get(name).copied().ok_or_else(|| ParseFailure {
            errors: vec![ParseError::Missing(name.to_string())],
        })
    }
    Ok(Palette {
        primary: take(colors, "--primary")?,
        primary_dark: take(colors, "--primary-dark")?,
        secondary: take(colors, "--secondary")?,
        secondary_dark: take(colors, "--secondary-dark")?,
        accent: take(colors, "--accent")?,
        signature: take(colors, "--signature")?,
        signature_dark: take(colors, "--signature-dark")?,
        signature_deep: take(colors, "--signature-deep")?,
        warm: take(colors, "--warm")?,
        warm_dark: take(colors, "--warm-dark")?,
        dark_canvas: take(colors, "--dark-canvas")?,
        dark_surface: take(colors, "--dark-surface")?,
        dark_border: take(colors, "--dark-border")?,
        light_primary: take(colors, "--light-primary")?,
        light_muted: take(colors, "--light-muted")?,
    })
}

/// One stylesheet problem. A [`ParseFailure`] can carry several.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ParseError {
    /// A `/*` comment never closed.
    UnclosedComment,
    /// A quote never closed.
    UnclosedString,
    /// A `:root` block never closed.
    UnclosedBlock,
    /// The stylesheet has no `:root` block.
    MissingRoot,
    /// A `:root` block contains another rule.
    NestedRule,
    /// A `!` flag appears outside a string.
    Important(String),
    /// A declaration is not `--name: value`.
    BadDeclaration(String),
    /// The same custom property appears twice.
    Duplicate(String),
    /// The property is not a project color or font token.
    Unknown(String),
    /// A required project token is absent.
    Missing(String),
    /// A color token did not parse.
    Color {
        /// Custom property name.
        property: String,
        /// Why the value was rejected.
        source: ColorParseError,
    },
    /// A font token did not parse.
    Font {
        /// Custom property name.
        property: String,
        /// Why the stack was rejected.
        source: FontError,
    },
    /// The colors parsed, then failed a palette rule.
    Palette(PaletteError),
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnclosedComment => write!(f, "unclosed comment"),
            Self::UnclosedString => write!(f, "unclosed string"),
            Self::UnclosedBlock => write!(f, "unclosed :root block"),
            Self::MissingRoot => write!(f, "missing :root block"),
            Self::NestedRule => write!(f, ":root contains a nested rule"),
            Self::Important(name) => write!(f, "{name} uses !important"),
            Self::BadDeclaration(text) => write!(f, "bad declaration `{text}`"),
            Self::Duplicate(name) => write!(f, "duplicate property {name}"),
            Self::Unknown(name) => write!(f, "unknown property {name}"),
            Self::Missing(name) => write!(f, "missing property {name}"),
            Self::Color { property, source } => write!(f, "{property}: {source}"),
            Self::Font { property, source } => write!(f, "{property}: {source}"),
            Self::Palette(error) => write!(f, "{error}"),
        }
    }
}

impl std::error::Error for ParseError {}

/// Every problem found while reading a stylesheet.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ParseFailure {
    /// Problems, in source order where the parser can keep going.
    pub errors: Vec<ParseError>,
}

impl fmt::Display for ParseFailure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let text = self
            .errors
            .iter()
            .map(ParseError::to_string)
            .collect::<Vec<_>>()
            .join("; ");
        write!(f, "{text}")
    }
}

impl std::error::Error for ParseFailure {}

fn next_char(input: &str, index: usize) -> Option<(char, usize)> {
    let ch = input[index..].chars().next()?;
    Some((ch, index + ch.len_utf8()))
}

fn strip_comments(input: &str) -> Result<String, ParseError> {
    let mut out = String::with_capacity(input.len());
    let mut index = 0;
    let mut quote: Option<char> = None;
    while let Some((ch, next)) = next_char(input, index) {
        if let Some(open) = quote {
            out.push(ch);
            index = next;
            if ch == '\\' {
                if let Some((escaped, after)) = next_char(input, index) {
                    out.push(escaped);
                    index = after;
                }
                continue;
            }
            if ch == open {
                quote = None;
            }
            continue;
        }
        if ch == '\'' || ch == '"' {
            quote = Some(ch);
            out.push(ch);
            index = next;
            continue;
        }
        if ch == '/' {
            if let Some(('*', after_star)) = next_char(input, next) {
                index = after_star;
                loop {
                    match next_char(input, index) {
                        Some(('*', after_mark)) => {
                            if let Some(('/', done)) = next_char(input, after_mark) {
                                index = done;
                                break;
                            }
                            index = after_mark;
                        }
                        Some((_, after)) => index = after,
                        None => return Err(ParseError::UnclosedComment),
                    }
                }
                out.push(' ');
                continue;
            }
        }
        out.push(ch);
        index = next;
    }
    if quote.is_some() {
        return Err(ParseError::UnclosedString);
    }
    Ok(out)
}

fn skip_ws(input: &str, mut index: usize) -> usize {
    while let Some((ch, next)) = next_char(input, index) {
        if !ch.is_whitespace() {
            break;
        }
        index = next;
    }
    index
}

fn root_bodies(css: &str) -> Result<Vec<String>, ParseError> {
    let mut bodies = Vec::new();
    let mut index = 0;
    let mut quote: Option<char> = None;
    while index < css.len() {
        let Some((ch, next)) = next_char(css, index) else {
            break;
        };
        if let Some(open) = quote {
            index = next;
            if ch == '\\' {
                if let Some((_, after)) = next_char(css, index) {
                    index = after;
                }
                continue;
            }
            if ch == open {
                quote = None;
            }
            continue;
        }
        if ch == '\'' || ch == '"' {
            quote = Some(ch);
            index = next;
            continue;
        }
        if css[index..].starts_with(":root") {
            let after_name = index + ":root".len();
            let ident_continues = match next_char(css, after_name) {
                Some((ch, _)) => ch.is_ascii_alphanumeric() || ch == '-' || ch == '_',
                None => false,
            };
            if ident_continues {
                index = next;
                continue;
            }
            index = skip_ws(css, after_name);
            let Some((brace, after_brace)) = next_char(css, index) else {
                return Err(ParseError::UnclosedBlock);
            };
            if brace != '{' {
                continue;
            }
            let (body, after) = read_block(css, after_brace)?;
            bodies.push(body);
            index = after;
            continue;
        }
        index = next;
    }
    if quote.is_some() {
        return Err(ParseError::UnclosedString);
    }
    if bodies.is_empty() {
        return Err(ParseError::MissingRoot);
    }
    Ok(bodies)
}

fn read_block(css: &str, mut index: usize) -> Result<(String, usize), ParseError> {
    let mut body = String::new();
    let mut depth = 1usize;
    let mut quote: Option<char> = None;
    let mut nested = false;
    while let Some((ch, next)) = next_char(css, index) {
        if let Some(open) = quote {
            body.push(ch);
            index = next;
            if ch == '\\' {
                if let Some((escaped, after)) = next_char(css, index) {
                    body.push(escaped);
                    index = after;
                }
                continue;
            }
            if ch == open {
                quote = None;
            }
            continue;
        }
        match ch {
            '\'' | '"' => {
                quote = Some(ch);
                body.push(ch);
                index = next;
            }
            '{' => {
                nested = true;
                depth += 1;
                body.push(ch);
                index = next;
            }
            '}' => {
                depth -= 1;
                if depth == 0 {
                    if nested {
                        return Err(ParseError::NestedRule);
                    }
                    return Ok((body, next));
                }
                body.push(ch);
                index = next;
            }
            _ => {
                body.push(ch);
                index = next;
            }
        }
    }
    Err(ParseError::UnclosedBlock)
}

fn declarations(body: &str) -> Result<Vec<(String, String)>, Vec<ParseError>> {
    let parts = split_semicolons(body).map_err(|error| vec![error])?;
    let mut errors = Vec::new();
    let mut out = Vec::new();
    let mut seen = BTreeSet::new();
    for part in parts {
        let text = part.trim();
        if text.is_empty() {
            continue;
        }
        if bang_outside_strings(text) {
            let name = text
                .split_once(':')
                .map(|(name, _)| name.trim())
                .unwrap_or(text)
                .to_string();
            errors.push(ParseError::Important(name));
            continue;
        }
        let Some((name, value)) = text.split_once(':') else {
            errors.push(ParseError::BadDeclaration(text.to_string()));
            continue;
        };
        let name = name.trim();
        let value = value.trim();
        if !is_custom_name(name) || value.is_empty() {
            errors.push(ParseError::BadDeclaration(text.to_string()));
            continue;
        }
        if !seen.insert(name.to_string()) {
            errors.push(ParseError::Duplicate(name.to_string()));
            continue;
        }
        out.push((name.to_string(), value.to_string()));
    }
    if errors.is_empty() {
        Ok(out)
    } else {
        Err(errors)
    }
}

fn bang_outside_strings(text: &str) -> bool {
    let mut quote = None;
    let mut chars = text.chars();
    while let Some(ch) = chars.next() {
        if let Some(open) = quote {
            if ch == '\\' {
                chars.next();
                continue;
            }
            if ch == open {
                quote = None;
            }
            continue;
        }
        match ch {
            '\'' | '"' => quote = Some(ch),
            '!' => return true,
            _ => {}
        }
    }
    false
}

fn is_custom_name(name: &str) -> bool {
    let Some(rest) = name.strip_prefix("--") else {
        return false;
    };
    let mut chars = rest.chars();
    match chars.next() {
        Some(ch) if ch.is_ascii_alphabetic() || ch == '_' => {}
        _ => return false,
    }
    chars.all(|ch| ch.is_ascii_alphanumeric() || ch == '-' || ch == '_')
}

fn split_semicolons(body: &str) -> Result<Vec<String>, ParseError> {
    let mut parts = Vec::new();
    let mut current = String::new();
    let mut index = 0;
    let mut quote: Option<char> = None;
    while let Some((ch, next)) = next_char(body, index) {
        if let Some(open) = quote {
            current.push(ch);
            index = next;
            if ch == '\\' {
                if let Some((escaped, after)) = next_char(body, index) {
                    current.push(escaped);
                    index = after;
                }
                continue;
            }
            if ch == open {
                quote = None;
            }
            continue;
        }
        match ch {
            '\'' | '"' => {
                quote = Some(ch);
                current.push(ch);
                index = next;
            }
            ';' => {
                parts.push(std::mem::take(&mut current));
                index = next;
            }
            _ => {
                current.push(ch);
                index = next;
            }
        }
    }
    if quote.is_some() {
        return Err(ParseError::UnclosedString);
    }
    if !current.trim().is_empty() {
        parts.push(current);
    }
    Ok(parts)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_values_and_keeps_comment_text_inside_strings() {
        let css = r#"
            :root {
                --primary: /* swatch */ #abc;
                --font-display: 'keep /* this */', serif;
            }
        "#;
        let props = custom_properties(css).unwrap();
        assert_eq!(props[0], ("--primary".to_string(), "#abc".to_string()));
        assert_eq!(props[1].1, "'keep /* this */', serif");
    }

    #[test]
    fn rejects_broken_stylesheets() {
        assert!(matches!(
            custom_properties(":root { --a: 1").unwrap_err().errors[0],
            ParseError::UnclosedBlock
        ));
        assert!(matches!(
            custom_properties("body { color: red; }")
                .unwrap_err()
                .errors[0],
            ParseError::MissingRoot
        ));
        assert!(matches!(
            custom_properties(":root { --a: 1; --a: 2; }")
                .unwrap_err()
                .errors[0],
            ParseError::Duplicate(_)
        ));
        assert!(matches!(
            custom_properties(":root { --a: 1 !important; }")
                .unwrap_err()
                .errors[0],
            ParseError::Important(_)
        ));
        assert!(matches!(
            custom_properties(":root { color: red; }")
                .unwrap_err()
                .errors[0],
            ParseError::BadDeclaration(_)
        ));
        assert!(custom_properties(":root { /* ").is_err());
        assert!(custom_properties(":root { .nested { color: red; } }").is_err());
        assert!(matches!(
            custom_properties(":rooter { --a: 1; }").unwrap_err().errors[0],
            ParseError::MissingRoot
        ));
        let kept = custom_properties(":root { --font-display: 'a!b', serif; }").unwrap();
        assert_eq!(kept[0].1, "'a!b', serif");
    }

    #[test]
    fn universal_list_has_the_thirty_published_properties() {
        let declarations = universal_declarations();
        assert_eq!(declarations.len(), 30);
        assert_eq!(declarations[0].name, "--text-xs");
        assert_eq!(declarations[0].value, "0.694rem");
        assert_eq!(declarations[29].name, "--golden-angle");
        assert_eq!(declarations[29].value, "137.508deg");
        let classes = layout_classes().unwrap();
        assert_eq!(classes[0].1, "61.8% 38.2%");
    }
}
