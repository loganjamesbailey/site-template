//! Design-token calculations for the universal site template.
//!
//! The Next.js template keeps an immutable token system in CSS. This crate
//! ports the part that has behavior: golden-ratio constants, the Fibonacci
//! spacing scale, the type scale, petal radii, layout splits, motion
//! durations, and the palette rules that can be checked.
//!
//! Published CSS is the spelling contract. Where a published figure is a
//! rounded or truncated form of an exact expression, both forms exist and
//! the tests lock them together.

#![forbid(unsafe_code)]

pub mod color;
pub mod css;
pub mod decimal;
pub mod layout;
pub mod motion;
pub mod phi;
pub mod radius;
pub mod spacing;
pub mod type_scale;
pub mod typography;

pub use color::{
    check_color_use, validate_palette, validate_section, ColorGroup, ColorUse, ElementKind,
    Palette, PaletteError, PaletteReport, Rgb, SectionReport,
};
pub use css::{custom_properties, parse_project_theme, universal_declarations, Declaration};
pub use layout::{allocate_per_mille, column_widths, LayoutKind};
pub use motion::{effective_duration_nanos, TransitionKind, REDUCED_MOTION_NANOS};
pub use phi::{phi, PHI_INV_SCALED, PHI_INV_SQ_SCALED, PHI_SCALED};
pub use radius::{radius_for, Radius, RadiusUse};
pub use spacing::{fibonacci, nearest_space, Space, SCALE_LEN};
pub use type_scale::{nearest_type_milli, nearest_type_step, TypeStep};
pub use typography::{
    headline_line_height_in_range, role_allows, FontRole, FontStack, ProjectFonts,
    BODY_LINE_HEIGHT, CAPTION_LINE_HEIGHT, HEADLINE_LINE_HEIGHT,
};
