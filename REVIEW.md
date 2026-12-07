# Review

Reviewed the Rust port against `src/styles/design-tokens.css`, `src/styles/project-tokens.css`, `src/app/globals.css`, `docs/examples/victorian-dahlia-tokens.css`, and `CLAUDE.md`. Commands that passed on this tree: `cargo test` (33 tests) and `cargo clippy --all-targets -- -D warnings`. Both are VERIFIED here. No open critical defects remain in the library.

Line numbers are the current tree.

## Fixed

These were real defects in the first cut. They are fixed in the lines cited.

1. **A failed type literal became 0.** `TypeStep::milli` parsed the spelling and turned a parse error into `0`, so nearest-step math would have treated a broken token as zero. `src/type_scale.rs:88` is a `const` table. `src/type_scale.rs:180` asserts each spelling's thousandths equal that table.
2. **`is_ok` ignored the "2 or 3 groups" rule.** One group was only a warning, so `SectionReport::is_ok` was true for a section the architecture does not allow. `src/color.rs:327` records one group as `SectionIssue::Sparse` (`src/color.rs:282`) in `errors`. `is_ok` at `src/color.rs:312` is false unless the count is 2 or 3.
3. **`parse_project_theme` accepted pure white.** Hex `#fff` parsed as a color and the theme constructor did not run the palette rules, so a caller who only parsed got an illegal palette. `src/css.rs:224` runs `validate_palette` before `Ok`. `tests/palette.rs` replaces Victorian `#E8DDD0` with `#ffffff` and expects that failure.
4. **`:root` matched any prefix.** A selector `:rooter` was consumed as a `:root` block. `src/css.rs:449` requires the next character to end the ident. The test feeds `:rooter { --a: 1; }` and expects `MissingRoot`.
5. **`!important` was a substring search.** It matched inside a font string. `src/css.rs:575` scans only outside quotes and treats a bare `!` as the flag. `'a!b'` is kept; `1 !important` is rejected.
6. **A backslash did not escape a font quote.** `'O\'Brien'` closed the string at the escaped quote. `src/typography.rs:160` consumes the escaped character as data. The unit test expects the family `O'Brien`.
7. **Width totals used saturating addition.** A saturated sum equal to `u32::MAX` could have been reported as a successful allocation. `src/layout.rs:126` uses `checked_add` and returns `LayoutError::Overflow`.
8. **Hex channels were sliced with `[]`.** A length bug would have panicked. `src/color.rs:368` uses `get` and returns `ColorParseError::Hex`.

## Inherited, and deliberately not "fixed"

Changing these would make the library disagree with the stylesheet. They are locked by tests instead.

1. **Truncated phi inverses do not add to 1.** `src/styles/design-tokens.css:43` and `src/styles/design-tokens.css:44` are 12-decimal truncations. Their integer sum is `10^12 - 1`. `src/phi.rs:89` asserts that. Rounding both up so they sum to 1 would change the published custom properties.
2. **The prose and the type scale disagree.** `CLAUDE.md:79` says every step multiplies by phi. `src/styles/design-tokens.css:8` is `0.694rem` and the next step is `0.833rem`, a 1.2 ratio. Pure phi below the base would be about `0.618rem`. `src/type_scale.rs:1` documents the two regimes. `type_scale::tests::pure_phi_below_xl_is_not_the_published_scale` fails if someone "corrects" `sm` to `1/phi`.
3. **The reference page is not on the scale.** `docs/universal-design-principles.html:26` sets `max-width: 900px`. `docs/universal-design-principles.html:40` sets `font-size: 0.875rem`. `docs/universal-design-principles.html:149` draws the 199px step as `height:150px` and labels it 199. The parity test does not read this file.
4. **Caption line height is only in the prose.** `CLAUDE.md:114` specifies `1.4`. `src/app/globals.css:9` and `src/app/globals.css:16` set body `1.618` and headlines `1.1`, and never set `1.4`. `typography::CAPTION_LINE_HEIGHT` holds the prose value. Nothing in the CSS applies it.

## Residual

Not critical. Left as they are.

1. **`validate_palette` does not know what a color is for.** `src/color.rs:255` checks extremes and the dark ramp only. Warm-on-static is `src/color.rs:135`. A section's group count is `src/color.rs:318`. A caller can validate a palette and still paint warm on a paragraph. The stylesheet does not say which elements are interactive, so the theme parser cannot check it.
2. **No absolute "dark" threshold.** `src/color.rs:255` requires canvas < surface < border by relative luminance. Three light grays in that order pass. The spec never gives a luminance cap. Inventing one would reject palettes the spec allows.
3. **Custom property names are ASCII.** `src/css.rs:598` rejects anything past `[A-Za-z0-9_-]`. The published tokens are ASCII. A project that used a non-ASCII custom property would fail the parser. UNVERIFIED against any such file; the repo has none.
4. **`scale` panics if a `u32` add overflows.** `src/spacing.rs:103` is a `const fn`. The seeds are 4 and 7 and the length is 9, so the panic is not reachable. The public `fibonacci` function returns `SpacingError::Overflow` instead.
5. **`f64` derivations are host-checked, not proved.** Layout per-mille and the type-scale derivation use `f64` multiply and `round`. On this machine they match the CSS. Another libm could theoretically land on a different side of a halfway case. None of these published values sit on a halfway boundary. The spelling test in `tests/css_parity.rs` does not use `f64` at all.
6. **The Next.js app is still the app.** Routing, React, and Tailwind are untouched. That is the partial port, not a broken token.

## Verdict

No critical finding is still open. `cargo test` and `cargo clippy --all-targets -- -D warnings` both passed on the tree this file describes.
