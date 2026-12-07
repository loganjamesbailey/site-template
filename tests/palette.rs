//! Project palettes: the blank template is not a palette, Victorian Dahlia is.

use site_template_tokens::{parse_project_theme, validate_palette, ColorGroup, PaletteError, Rgb};
use std::fs;
use std::path::PathBuf;

fn read(path: &str) -> String {
    let full = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(path);
    fs::read_to_string(&full).unwrap_or_else(|error| panic!("read {}: {error}", full.display()))
}

#[test]
fn placeholder_tokens_are_not_a_palette() {
    let css = read("src/styles/project-tokens.css");
    let error = parse_project_theme(&css).expect_err("placeholder colors are undefined");
    let text = error.to_string();
    assert!(text.contains("--primary"), "{text}");
}

#[test]
fn victorian_dahlia_satisfies_the_palette_rules() {
    let css = read("docs/examples/victorian-dahlia-tokens.css");
    let theme = parse_project_theme(&css).expect("victorian dahlia parses");
    let report = validate_palette(&theme.palette);
    assert!(report.is_ok(), "{:?}", report.errors);

    let canvas = theme.palette.dark_canvas.relative_luminance();
    let surface = theme.palette.dark_surface.relative_luminance();
    let border = theme.palette.dark_border.relative_luminance();
    assert!(canvas < surface && surface < border);

    assert_eq!(theme.fonts.display.family, "Playfair Display");
    assert_eq!(theme.fonts.body.family, "Source Serif 4");
    assert_eq!(theme.fonts.accent.family, "JetBrains Mono");
    assert_eq!(theme.palette.tokens().len(), 15);
    assert_eq!(ColorGroup::ALL.len(), 7);

    let mut washed = theme.palette;
    washed.primary = Rgb::new(255, 255, 255);
    let bad = validate_palette(&washed);
    assert!(bad
        .errors
        .iter()
        .any(|error| matches!(error, PaletteError::PureExtreme { token: "--primary" })));

    let mut inverted = theme.palette;
    inverted.dark_canvas = theme.palette.dark_border;
    inverted.dark_border = theme.palette.dark_canvas;
    assert!(validate_palette(&inverted)
        .errors
        .iter()
        .any(|error| matches!(error, PaletteError::ElevationOrder)));

    let washed_css = css.replace("#E8DDD0", "#ffffff");
    let washed_theme = parse_project_theme(&washed_css).expect_err("pure white fails the theme");
    assert!(
        washed_theme
            .to_string()
            .contains("pure black or pure white"),
        "{washed_theme}"
    );
}
