# Port

The Next.js template stays in place. The part that has behavior — golden-ratio constants, the Fibonacci spacing scale, the type scale, petal radii, layout splits, motion durations, and the palette rules — is a Rust library in this repo, crate `site-template-tokens`.

Status: **partial**. The token engine is implemented and tested. The Next.js shell is not a Rust program: there is no App Router, no React renderer, and no Tailwind runtime here.

## What the library does

- Publishes the same custom properties as `src/styles/design-tokens.css`, in the same order. `tests/css_parity.rs` reads that file and compares every declaration.
- Builds the spacing scale as the Fibonacci recurrence with seeds 4 and 7. From 7 upward, each step is also `round(previous * phi)`. `round(4 * phi)` is 6, and the scale does not use 6. That exception is tested.
- Snaps an arbitrary pixel length to the nearest published step. Ties go to the smaller step. Lengths outside the scale stay on the nearest end. The scale is not extended.
- Treats the type scale as two regimes. Below `xl` the ratio is 1.2. From `xl` upward the ratio is phi, and `5xl` is rounded to two decimals (`11.09`). `CLAUDE.md` says every step is phi. The stylesheet does not. The library follows the stylesheet and tests the difference.
- Keeps `--phi`, `--phi-inv`, and `--phi-inv-sq` as the 12-decimal truncations in the CSS. Those integers are the spelling. `phi()` is the mathematical value. The truncated inverses add up to `1 - 1e-12`.
- Rounds `1/phi`, `1/phi^2`, `1/phi^3`, and `1/phi^4` to per-mille weights. That is `61.8% / 38.2%` and `61.8% / 23.6% / 14.6%`. Pixel columns are integer, leftover pixels go to the largest remainder, and equal remainders prefer the earlier column.
- Petal corners start at 2px and double. The wide corner is six times the tight corner.
- Parses project colors and the three font stacks. A successful `parse_project_theme` has already rejected pure `#fff` / `#000` and a dark ramp that is not canvas < surface < border. Victorian Dahlia passes. The placeholder `project-tokens.css` does not.
- Sections must use two or three palette groups. Warm is rejected on non-interactive elements. Elevation has a background token and no shadow.

## What was not ported

- `src/app/` pages, `layout.tsx`, and the Tailwind/PostCSS pipeline.
- The interactive reference in `docs/universal-design-principles.html`. It demonstrates the system and also uses lengths that are not tokens (`900px`, `0.875rem`, a 150px bar labeled 199). It is not the numeric contract.
- Font loading, responsive breakpoints, and a browser.

## Tests

VERIFIED on rustc 1.83.0, in this workspace:

```bash
cargo test
cargo clippy --all-targets -- -D warnings
```

`cargo test` ran 33 tests (28 unit, 5 integration) and 0 doc tests. All passed. Clippy with `-D warnings` passed.

Cross-platform bit-identity of the `f64` derivations is UNVERIFIED. The CSS spellings are compared as text, so a derivation drift fails `cargo test` on the machine that runs it.

## License

VERIFIED: this repository has no `LICENSE` file, `package.json` has no license field, and the public GitHub repository `loganjamesbailey/site-template` reports `license: null`. The crate sets `publish = false`. No license was added.

## Running it

The library is not a website. From the repo root:

```bash
cargo test
```

The original template still runs with `npm install` and `npm run dev`. That path was not re-tested in this port.
