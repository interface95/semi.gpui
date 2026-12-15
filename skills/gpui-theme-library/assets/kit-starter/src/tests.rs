use super::{DARK, LIGHT, activate, quiet_action, register};
use gpui_kit::component::{ActiveTheme as _, Theme, ThemeMode, ThemeRegistry, button::Button};
use gpui_kit::test::TestWindowExt as _;
use gpui_kit::{
    AppContext, Context, IntoElement, ParentElement as _, Render, Styled as _, TestAppContext,
    Window, base, div, px, rgb, size,
};

#[gpui_kit::test]
fn register_keeps_the_host_and_switching_keeps_the_pair(cx: &mut TestAppContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        Theme::change(ThemeMode::Dark, None, cx);
        let original = cx.theme().theme_name().clone();
        register(cx).unwrap();
        register(cx).unwrap();
        assert_eq!(cx.theme().theme_name(), &original);

        activate(cx.theme().mode, cx).unwrap();
        assert_eq!(cx.theme().theme_name().as_ref(), DARK);
        assert_eq!(cx.theme().primary, rgb(0x70dec9).into());
        Theme::change(ThemeMode::Light, None, cx);
        assert_eq!(cx.theme().theme_name().as_ref(), LIGHT);
        assert_eq!(cx.theme().primary, rgb(0x006b60).into());
        Theme::change(ThemeMode::Dark, None, cx);
        assert_eq!(cx.theme().primary, rgb(0x70dec9).into());
    });
}

#[gpui_kit::test]
fn a_name_collision_with_the_wrong_mode_cannot_partially_apply_the_pair(cx: &mut TestAppContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        ThemeRegistry::global_mut(cx)
            .load_themes_from_str(r#"{"themes":[{"name":"Harbor Dark","mode":"light"}]}"#)
            .unwrap();
        register(cx).unwrap();
        let before = cx.theme().clone();
        let error = activate(ThemeMode::Dark, cx).unwrap_err();
        assert_eq!(error.0, DARK);
        assert!(error.to_string().contains(DARK));
        assert_eq!(cx.theme().mode, before.mode);
        assert_eq!(cx.theme().light_theme.name, before.light_theme.name);
        assert_eq!(cx.theme().dark_theme.name, before.dark_theme.name);
    });
}

struct Example;

impl Render for Example {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .p_4()
            .child(quiet_action(Button::new("save").label("Save"), cx))
    }
}

#[gpui_kit::test]
fn hover_repaints_from_the_new_theme(cx: &mut TestAppContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        register(cx).unwrap();
        activate(ThemeMode::Light, cx).unwrap();
        cx.set_reduce_motion(true);
    });
    let window = cx.open_window(size(px(240.), px(160.)), |window, cx| {
        let view = cx.new(|_| Example);
        base::Root::new(view, window, cx)
    });

    cx.update_window(window.into(), |_, window, cx| {
        let assert_fill = |window: &Window, color| {
            let bounds = window.find("save").bounds().scale(window.scale_factor());
            let expected = gpui_kit::Hsla::from(rgb(color));
            assert!(
                window
                    .painted_quads()
                    .iter()
                    .any(|quad| quad.bounds == bounds && quad.background == expected.into()),
                "expected Save background #{color:06x}"
            );
        };

        window.render_frame(cx);
        assert_fill(window, 0xe3f5f1);
        window.hover("save", cx);
        assert_fill(window, 0xc8ede5);

        // Keep the pointer stationary so a new mouse event cannot mask stale paint.
        for (mode, hover) in [(ThemeMode::Dark, 0x24594e), (ThemeMode::Light, 0xc8ede5)] {
            Theme::change(mode, None, cx);
            window.render_frame(cx);
            assert_fill(window, hover);
        }
    })
    .unwrap();
}
