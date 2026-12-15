# Palette ports and control states

## Map meaning before copying colors

Inspect the source role, destination role and actual consumer together. Preserve the source revision, attribution and applicable permissions for redistributed assets. Record intentional adaptations such as different foreground colors for filled buttons.

A Zed family normally contains `themes[].appearance` and `themes[].style`. GPUI Kit 1.0.0 uses `themes[].mode` and `themes[].colors`. Both use dotted keys. Do not pass an editor theme directly to a Kit loader and trust a successful parse. Confirm the resolved fields. A UI palette port can leave unrelated syntax and terminal settings alone.

| Zed role | Candidate Kit field | What to inspect |
| --- | --- | --- |
| `editor.background`, `text`, `text.muted` | `background`, `foreground`, `muted.foreground` | Canvas, label and secondary text |
| `panel.background`, `border` | `sidebar.background`, `sidebar.border` | Panel, outer padding and divider |
| `element.hover`, `element.selected` | `sidebar.accent.background`, `sidebar.primary.background` | Unselected hover and selected row |
| `element.background`, `element.hover`, `element.active` | `secondary.background`, `secondary.hover.background`, `secondary.active.background` | Input wrappers and quiet buttons that actually consume secondary colors |
| `text.accent`, `border.focused` | `primary.background`, `ring` | Brand emphasis and keyboard focus |
| `success`, `warning`, `error` | `success.background`, `warning.background`, `danger.background` | Pair each fill with an appropriate foreground |

These are candidates for an editor-like layout. A pane and the surrounding window can intentionally have different surfaces. [One in Zed](https://github.com/zed-industries/zed/blob/635c316ad0416d98d06e4d6f2262bb8b85fc6e43/assets/themes/one/one.json) and [its GPUI Kit adaptation](https://github.com/interface95/semi.gpui/blob/2034ae745c84465c9c355fbbfa609f84ae261ba7/themes/one/one.json) illustrate the correspondence.

## Follow a wrong color to the paint

1. Verify the current theme name, mode and exact serialized key. Check the resolved color and background token. Kit can retain a gradient alongside a representative solid color.
2. Trace the variant and instance refinements. In Kit 1.0.0, `button.success.*`, `button.warning.*`, `button.info.*` and `button.danger.*` may fall back to tinted fills. Explicitly set the background, foreground, hover and active fields when a solid variant needs them. `ButtonCustomVariant::color` also tints its normal background. The [starter button](../assets/kit-starter/src/lib.rs) sets that fill on the instance.
3. Inspect each layer on screen. A split action and its arrow can paint separate backgrounds. A wrapper around an input can hide the focus ring or continue reacting after the field is disabled. Preserve the inner control's focus, events and accessibility. Verify the field *and* wrapper when disabled.
4. Check the surrounding panel. A fill that works on the canvas may disappear on a sidebar. Change the panel-specific use first. Kit 1.0.0 caps the alpha of `list.active.background` at 0.2. A sidebar that needs an opaque selected color can use dedicated sidebar roles without changing other lists.
5. Test combined states such as selected plus hovered and disabled plus hovered. Check the active variant and focus indicator with the keyboard. An icon-only item needs an accessible name. If a tooltip already supplies it, check for a duplicate description.

## Verify the output

For a flat rectangular control, render a frame, drive the real hover/click event, scale its observed bounds by the window scale factor, and inspect the matching painted quad. When switching under a stationary pointer, hover once before toggling and check both frames without another mouse event. See [the test](../assets/kit-starter/src/tests.rs). For overlapping layers, gradients, clipping, text or shadows, inspect the composed rendering too. Do not infer final contrast from a translucent token alone.

Compare like-for-like views. Keep dimensions, scroll offset, logical pointer coordinates, theme state and animation timing fixed. A Retina screenshot's physical pixel indices can differ from GPUI event coordinates. Keep visual fixtures in the host's existing demo or test harness.

In **semi.gpui** specifically, these commands show the same page in two themes when run from its root.

```sh
cargo run --example screenshot -- target/one-dark.png --zed --dark --size 1120x820
cargo run --example screenshot -- target/semi-dark.png --dark --size 1120x820
```

Other hosts may have different example names or no screenshot facility. Use available checks and state any rendering gaps.
