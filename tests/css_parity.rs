//! The published stylesheets are the contract for the token spellings.

use site_template_tokens::css::{custom_properties, layout_classes, universal_declarations};
use site_template_tokens::{
    motion, TransitionKind, BODY_LINE_HEIGHT, HEADLINE_LINE_HEIGHT, REDUCED_MOTION_NANOS,
};
use std::fs;
use std::path::PathBuf;

fn read(path: &str) -> String {
    let full = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(path);
    fs::read_to_string(&full).unwrap_or_else(|error| panic!("read {}: {error}", full.display()))
}

#[test]
fn universal_declarations_match_design_tokens_css() {
    let css = read("src/styles/design-tokens.css");
    let line_count = css
        .lines()
        .filter(|line| line.contains("--") && line.contains(':'))
        .count();
    assert_eq!(
        line_count, 30,
        "design-tokens.css declaration lines drifted"
    );

    let found = custom_properties(&css).expect("design-tokens.css parses");
    let expected = universal_declarations();
    assert_eq!(found.len(), expected.len());
    for (found, expected) in found.iter().zip(expected.iter()) {
        assert_eq!(found.0, expected.name);
        assert_eq!(found.1, expected.value);
    }
}

#[test]
fn layout_classes_match_the_stylesheet() {
    let css = read("src/styles/design-tokens.css");
    for (class_name, columns) in layout_classes().expect("layout classes") {
        let needle = format!("grid-template-columns: {columns}");
        assert!(
            css.contains(&needle),
            "{class_name} columns {columns} missing from design-tokens.css"
        );
    }
}

#[test]
fn motion_and_line_height_match_the_stylesheets() {
    let tokens = read("src/styles/design-tokens.css");
    let reduced = tokens.matches("0.01ms").count();
    assert_eq!(reduced, 2);
    assert!(tokens.contains("animation-duration: 0.01ms"));
    assert!(tokens.contains("transition-duration: 0.01ms"));
    assert_eq!(
        motion::parse_duration_nanos("0.01ms").unwrap(),
        REDUCED_MOTION_NANOS
    );
    assert!(REDUCED_MOTION_NANOS < TransitionKind::Fast.nanos());

    let globals = read("src/app/globals.css");
    assert!(globals.contains(&format!("line-height: {BODY_LINE_HEIGHT}")));
    assert!(globals.contains(&format!("line-height: {HEADLINE_LINE_HEIGHT}")));
}
