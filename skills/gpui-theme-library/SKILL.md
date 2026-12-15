---
name: gpui-theme-library
description: Build or extend reusable Rust theme libraries for GPUI and GPUI Kit. Use for theme crates, semantic color roles, component variants, importing Zed palettes, light/dark switching and rendering regressions. Skip end-user editor preferences and unrelated app layout changes.
---

# GPUI theme library

## Find the theme owner

Inspect the host manifest, lockfile, feature flags and a real call site from application startup to a rendered control. Identify who owns the active theme, how it changes and which concrete field supplies the visible paint. Check the resolved source when the public docs differ from the locked version.

- For GPUI Kit or gpui-component, extend the host registry and native controls. Read [runtime and registration](references/runtime.md) for version-specific behavior.
- For raw GPUI, follow the host's existing state model. The same reference includes a small typed global for a new application.
- For a palette port or a state that paints incorrectly, use [palette mapping and rendering checks](references/palettes.md). Zed theme JSON and GPUI Kit theme JSON have different schemas.

Keep the existing stack and public entry points unless a migration is requested. Check for duplicate GPUI versions or git sources if `App`, `Entity` or event types seem identical but fail to unify.

## Choose the smallest reusable change

| Request | Where the change belongs |
| --- | --- |
| Add a color family | Theme data, its registration and a selection path in the host if needed |
| Adjust hover, press, selection or disabled paint | Component state rules reading semantic roles at render time |
| Change density, radius or typography | Existing sizing and typography tokens, with layout choices in the host |
| Package a design system | Library API, palette assets, reusable controls and an example consumer |

For a new library, separate registration from activation so embedding it keeps the host's selection intact. Resolve both names and appearances before changing either mode. Keep raw definitions reusable. Place app state, navigation destinations, persistence and window policy in the consumer. Expose a small public surface through crate-root exports.

For a new **GPUI Kit** crate, [the Harbor starter](assets/kit-starter/Cargo.toml) includes a real palette pair, a button adapter and rendering tests. Copy its directory into an empty working location and adapt the crate name, doc imports, theme names, fixtures and dependency version together. Run the tests from the copy. In an existing crate, port just the needed pattern. A single palette edit rarely needs new modules.

## Prove the result

Start behavior changes with a focused failing case. For appearance-only work, capture a baseline with the same page, scale, window size and state. Exercise the paths touched by the change.

- Register while the host is dark. Check that registration alone keeps the current theme. Reject a wrong mode or missing partner without a partial update.
- Switch light → dark → light and reselect the pair while dark. Check resolved values and the next rendered frame. Keep live input, selected page and menu state.
- For state-specific styling, exercise real controls. Compare the final fill, text and focus indicator over the actual surrounding surface. Check compact layouts when geometry or navigation changes.
- Check a normal library build separately from tests, then run the host's formatting, lint, test and example checks. Verify packaged assets when embedding files. Report actual checks, remaining gaps and how a consumer activates the result.
