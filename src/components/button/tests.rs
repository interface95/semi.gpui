use super::{ButtonAppearance, ButtonKind, SemiButton as _};
use gpui_kit::component::button::{Button, DropdownButton};
use gpui_kit::component::{ActiveTheme as _, Theme, ThemeMode};
use gpui_kit::{FontWeight, Styled as _, TestAppContext, px};

#[gpui_kit::test]
fn appearances_follow_the_active_palette(cx: &mut TestAppContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        crate::init(cx);

        for mode in [ThemeMode::Light, ThemeMode::Dark] {
            Theme::change(mode, None, cx);
            let theme = cx.theme();
            let mut light =
                ButtonAppearance::Light.apply(Button::new("light"), ButtonKind::Primary, cx);
            assert_eq!(light.style().background, Some(theme.secondary.into()));

            for (kind, border) in [
                (ButtonKind::Primary, theme.border),
                (ButtonKind::Secondary, theme.border),
                (ButtonKind::Tertiary, theme.border),
                (ButtonKind::Success, theme.success),
                (ButtonKind::Warning, theme.warning),
                (ButtonKind::Danger, theme.danger),
            ] {
                let mut outline = ButtonAppearance::Outline.apply(Button::new("outline"), kind, cx);
                assert_eq!(outline.style().border_color, Some(border));
                assert_eq!(outline.style().background, Some(theme.transparent.into()));
                assert_eq!(outline.style().padding.left, Some(px(11.).into()));

                for appearance in [
                    ButtonAppearance::Light,
                    ButtonAppearance::Solid,
                    ButtonAppearance::Borderless,
                ] {
                    let mut button = appearance.apply(Button::new("action"), kind, cx);
                    assert_eq!(button.style().text.font_weight, Some(FontWeight::SEMIBOLD));
                    assert_eq!(button.style().padding.left, Some(px(12.).into()));
                }
            }

            let mut legacy = Button::new("legacy").outlined(ButtonKind::Danger, cx);
            assert_eq!(legacy.style().border_color, None);
            assert_eq!(legacy.style().border_widths.left, Some(px(1.).into()));
        }
    });
}

#[gpui_kit::test]
fn split_and_disabled_fills_follow_custom_colors(cx: &mut TestAppContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        crate::init(cx);
        Theme::update(cx, |theme| theme.secondary = theme.warning);
        let theme = cx.theme();

        let mut disabled = ButtonAppearance::Solid.apply_disabled(
            Button::new("disabled"),
            ButtonKind::Primary,
            cx,
        );
        assert_eq!(disabled.style().background, Some(theme.warning.into()));

        for (appearance, kind, expected) in [
            (ButtonAppearance::Light, ButtonKind::Danger, theme.warning),
            (
                ButtonAppearance::Solid,
                ButtonKind::Tertiary,
                theme.muted_foreground,
            ),
            (
                ButtonAppearance::Solid,
                ButtonKind::Primary,
                theme.transparent,
            ),
            (
                ButtonAppearance::Outline,
                ButtonKind::Success,
                theme.transparent,
            ),
            (
                ButtonAppearance::Borderless,
                ButtonKind::Warning,
                theme.transparent,
            ),
        ] {
            let mut split = appearance.apply_split(DropdownButton::new("split"), kind, cx);
            assert_eq!(split.style().background, Some(expected.into()));
            assert_eq!(
                split.style().corner_radii.top_left,
                Some(theme.radius.into())
            );
        }
    });
}
