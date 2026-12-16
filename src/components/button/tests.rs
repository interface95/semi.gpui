use super::{ButtonAppearance, ButtonKind, SemiButton as _};
use gpui_kit::component::button::{Button, DropdownButton};
use gpui_kit::component::{ActiveTheme as _, Theme, ThemeMode};
use gpui_kit::{FontWeight, Styled as _, TestAppContext, px};

#[gpui_kit::test]
fn split_outline_keeps_a_clear_arrow_and_equal_heights(cx: &mut TestAppContext) {
    use gpui_kit::component::{Size, v_flex};
    use gpui_kit::test::TestWindowExt as _;
    use gpui_kit::{
        AppContext as _, Context, IntoElement, ParentElement as _, Render, Window, base, size,
    };

    struct Splits;
    impl Render for Splits {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let outline = ButtonAppearance::Outline;
            v_flex().items_start().gap_2().children(
                [Size::Medium, Size::Small, Size::Large]
                    .into_iter()
                    .enumerate()
                    .map(|(i, size)| {
                        let kind = if i == 1 {
                            ButtonKind::Primary
                        } else {
                            ButtonKind::Danger
                        };
                        let action = outline.apply_sized(
                            Button::new(("action", i)).label("删除"),
                            kind,
                            size,
                            cx,
                        );
                        let pair = DropdownButton::new(("pair", i))
                            .button(action)
                            .dropdown_menu(|menu, _, _| menu);
                        outline.apply_split(pair, kind, cx)
                    }),
            )
        }
    }
    cx.update(|cx| {
        gpui_kit::init(cx);
        crate::init(cx);
        cx.set_reduce_motion(true);
    });
    let handle = cx.open_window(size(px(320.), px(200.)), |window, cx| {
        let splits = cx.new(|_| Splits);
        base::Root::new(splits, window, cx)
    });
    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);
        for (i, height) in [32., 24., 40.].into_iter().enumerate() {
            let action = window.find(("action", i)).bounds();
            let arrow = window.within(("pair", i)).find("popup").bounds();
            assert_eq!(action.size.height, px(height));
            assert_eq!(arrow.size.height, action.size.height);
            assert_eq!(arrow.top(), action.top());
            assert_eq!(arrow.left(), action.right());
            if i == 1 {
                let stroke = cx.theme().background.blend(cx.theme().border);
                assert!(window.painted_quads().iter().any(|q| {
                    q.bounds == action.scale(window.scale_factor()) && q.border_color == stroke
                }));
            }
            assert!(
                window
                    .painted_quads()
                    .iter()
                    .filter(|q| q.bounds == arrow.scale(window.scale_factor()))
                    .all(|q| q.background.as_solid().is_some_and(|color| color.a == 0.))
            );
        }
    })
    .unwrap();
}

#[gpui_kit::test]
fn sized_actions_keep_outline_insets_and_square_icons(cx: &mut TestAppContext) {
    use gpui_kit::component::Size;
    cx.update(|cx| {
        gpui_kit::init(cx);
        crate::init(cx);
        let kind = ButtonKind::Primary;
        let outline = ButtonAppearance::Outline;
        for (size, height, padding) in [
            (Size::XSmall, 20., 3.),
            (Size::Small, 24., 5.),
            (Size::Medium, 32., 11.),
            (Size::Large, 40., 15.),
            (Size::Size(px(36.)), 36., 11.),
        ] {
            let mut button = outline.apply_sized(Button::new("action"), kind, size, cx);
            assert_eq!(button.style().size.height, Some(px(height).into()));
            assert_eq!(button.style().padding.left, Some(px(padding).into()));
            let mut icon = outline.apply_icon(Button::new("icon"), kind, size, cx);
            assert_eq!(icon.style().size.width, Some(px(height).into()));
            assert_eq!(icon.style().size.height, Some(px(height).into()));
        }
        let mut original = outline.apply(Button::new("custom").h(px(38.)), kind, cx);
        assert_eq!(original.style().size.height, Some(px(38.).into()));
    });
}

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
                assert_eq!(
                    outline.style().border_color,
                    Some(theme.background.blend(border))
                );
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

            let mut outline = Button::new("outline-direct").outlined(ButtonKind::Danger, cx);
            assert_eq!(outline.style().border_color, Some(theme.danger));
            assert_eq!(outline.style().background, Some(theme.transparent.into()));
            assert_eq!(outline.style().border_widths.left, Some(px(1.).into()));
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
        for kind in [ButtonKind::Success, ButtonKind::Warning, ButtonKind::Danger] {
            let mut button =
                ButtonAppearance::Outline.apply_disabled(Button::new("disabled-outline"), kind, cx);
            assert_eq!(button.style().border_color, Some(theme.border));
        }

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
            if appearance == ButtonAppearance::Outline {
                let stroke = &split.style().box_shadow.as_ref().unwrap()[0];
                assert!(stroke.inset);
                assert_eq!(stroke.color, theme.success);
                assert_eq!(stroke.spread_radius, px(1.));
            }
            assert_eq!(
                split.style().corner_radii.top_left,
                Some(theme.radius.into())
            );
        }
    });
}
