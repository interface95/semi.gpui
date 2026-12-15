# Theme ownership and switching

## GPUI Kit

The [starter implementation](../assets/kit-starter/src/lib.rs) and [tests](../assets/kit-starter/src/tests.rs) target GPUI Kit 1.0.0. Check the resolved `gpui-component` sources under `src/theme` for other releases. Direct gpui-component consumers may use different imports and initialization.

- Initialize the host toolkit once before registering palettes. A library should not open its own window to install a theme.
- Load embedded theme sets with `ThemeRegistry::global_mut(cx).load_themes_from_str(...)`. In this version an existing name wins. Names identify individual variants, including their appearance. A successful load does not guarantee replacement. Check a collision explicitly when it matters.
- Resolve both configs from `ThemeRegistry::global(cx).themes()`. Validate both modes before mutation. Choose the current mode unless the caller explicitly selects one.
- In one `Theme::update`, assign the inactive config to the corresponding slot and call `theme.apply_config(&active)`. This installs the active slot and its mode. A subsequent `Theme::change(mode, None, cx)` should stay in the pair. Use `cx.theme().theme_name()` for the selected menu label.
- `Theme::update` reconciles colors and renderable backgrounds, updates the Base projection and refreshes windows. Direct mutation through `global_mut` can leave stale projections. A mode change can reload colors, so apply ad hoc overrides after the intended config has loaded.

### Partial definitions

The starter intentionally sets matching geometry fields in both modes. In Kit 1.0.0, omitted palette fields use toolkit defaults, while some optional non-color properties retain their last values. A dark-only radius of 12 can survive a switch back to a light theme whose host radius was 3.

For a known pair, specify corresponding geometry fields consistently. For a loader accepting sparse themes, fill a one-sided property from the original host value before activating either side. Reuse that resolved value when the same pair is reselected under the other mode. Keep properties absent on both sides host-controlled. Work on clones and test that the registry's original definitions remain unchanged. See [a working implementation](https://github.com/interface95/semi.gpui/blob/2034ae745c84465c9c355fbbfa609f84ae261ba7/src/theme/tokens.rs).

### Consumer verification

Use the project's Rust toolchain. In the starter directory run `cargo check --lib`, `cargo test` and `cargo clippy --all-targets -- -D warnings`. Its tests require Kit's `test-support` dev feature. Keep that feature out of regular dependencies. After renaming a package, update Rust import paths in doctests. For external consumption, exercise a tiny host using the published API and check that `include_str!` files ship in `cargo package --list`.

## Raw GPUI

For a new application with a single application-wide palette, a typed global is enough. Resolve external data into a complete value before publishing it. Install the initial value before the first read. An existing app may already have a per-window entity or context, in which case update that owner and notify its readers.

```rust
use gpui::{App, Global, Hsla, IntoElement, ParentElement as _, Styled as _, div};

pub struct Palette {
    pub canvas: Hsla,
    pub text: Hsla,
}

impl Global for Palette {}

pub fn activate(next: Palette, cx: &mut App) {
    cx.set_global(next);
    cx.refresh_windows();
}

pub fn sample(cx: &App) -> impl IntoElement {
    let colors = cx.global::<Palette>();
    div().bg(colors.canvas).text_color(colors.text).child("Preview")
}
```

Read the active value during rendering. Caching resolved colors inside long-lived application state requires explicit invalidation. Keep external configuration errors recoverable and leave the last valid theme active.
