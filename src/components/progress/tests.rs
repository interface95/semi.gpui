use super::{ProgressKind, ProgressLabel, SemiProgress, SemiSlider};
use gpui_kit::component::{ActiveTheme as _, Theme, ThemeMode, slider::SliderState, v_flex};
use gpui_kit::test::{TestQueryExt as _, TestWindowExt as _};
use gpui_kit::{
    AppContext as _, Context, Entity, IntoElement, ParentElement as _, Render, Styled as _,
    TestAppContext, Window, base, point, px, size,
};

struct Sample {
    level: Entity<SliderState>,
    locked: Entity<SliderState>,
}

impl Render for Sample {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        v_flex()
            .w_full()
            .gap_4()
            .p_4()
            .child(
                SemiProgress::new("bar")
                    .kind(ProgressKind::Warning)
                    .accessibility_label("下载")
                    .value(50.)
                    .label(ProgressLabel::Left),
            )
            .child(
                SemiProgress::new("busy")
                    .loading(true)
                    .label(ProgressLabel::Right),
            )
            .child(SemiProgress::new("hidden").value(115.))
            .child(
                SemiProgress::new("right")
                    .value(36.)
                    .label(ProgressLabel::Right),
            )
            .child(
                SemiSlider::new(&self.level)
                    .ticks(10)
                    .accessibility_label("音量"),
            )
            .child(
                gpui_kit::div().h(px(120.)).child(
                    SemiSlider::new(&self.locked)
                        .vertical()
                        .ticks(4)
                        .reverse()
                        .disabled(true)
                        .accessibility_label("只读"),
                ),
            )
    }
}

#[gpui_kit::test]
fn bar_and_slider_use_current_colors_and_accessibility_values(cx: &mut TestAppContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        crate::init(cx);
        cx.set_reduce_motion(true);
    });
    let handle = cx.open_window(size(px(480.), px(360.)), |window, cx| {
        let level = cx.new(|_| SliderState::new().default_value(65.));
        let locked = cx.new(|_| SliderState::new().default_value(30.));
        let view = cx.new(|_| Sample { level, locked });
        base::Root::new(view, window, cx)
    });
    cx.update_window(handle.into(), |_, window, cx| {
        for mode in [ThemeMode::Light, ThemeMode::Dark] {
            Theme::change(mode, None, cx);
            window.render_frame(cx);
            let bar = window.find("bar");
            assert_eq!(bar.numeric_value(), Some(50.));
            assert_eq!(bar.label(), Some("下载"));
            let locked = window.find_by_label("只读");
            assert_eq!(locked.disabled(), Some(true));
            assert_eq!(locked.bounds().size.height, px(120.));
            let right = window.find("right").bounds();
            assert!(right.right() < window.find("hidden").bounds().right());
            assert_eq!(right.size.width, bar.bounds().size.width);
            assert_eq!(
                window.find("busy").bounds().size.width,
                window.find("hidden").bounds().size.width
            );
            let theme = cx.theme();
            for (kind, expected) in [
                (ProgressKind::Primary, theme.primary),
                (ProgressKind::Secondary, theme.info),
                (ProgressKind::Tertiary, theme.muted_foreground),
                (ProgressKind::Success, theme.success),
                (ProgressKind::Warning, theme.warning),
                (ProgressKind::Danger, theme.danger),
            ] {
                assert_eq!(kind.color(theme), expected);
            }
            assert_eq!(window.find("busy").numeric_value(), None);
            assert_eq!(window.find("hidden").numeric_value(), Some(100.));
            assert_eq!(window.find_by_label("音量").numeric_value(), Some(65.));
            assert_eq!(bar.bounds().size.height, px(4.));
            assert!(bar.bounds().left() > window.find("hidden").bounds().left());
            let mut bounds = bar.bounds().scale(window.scale_factor());
            bounds.size.width *= 0.5;
            assert!(
                window
                    .painted_quads()
                    .iter()
                    .any(|q| q.bounds == bounds && q.background == cx.theme().warning.into())
            );
        }
        window.focus_next(cx);
        window.press("right", cx);
        assert_eq!(window.find_by_label("音量").numeric_value(), Some(66.));
    })
    .unwrap();
}

#[test]
fn percentages_are_always_bounded() {
    for (input, expected) in [
        (f32::NAN, 0.),
        (-60., 0.),
        (53., 53.),
        (f32::INFINITY, 100.),
    ] {
        assert_eq!(SemiProgress::new("bounded").value(input).value, expected);
    }
}

#[gpui_kit::test]
fn range_allows_pointer_and_keyboard_adjustment_of_both_ends(cx: &mut TestAppContext) {
    let level = cx.update(|cx| {
        gpui_kit::init(cx);
        crate::init(cx);
        cx.set_reduce_motion(true);
        cx.new(|_| SliderState::new().step(5.).default_value((20., 75.)))
    });
    let handle = cx.open_window(size(px(480.), px(360.)), |window, cx| {
        let locked = cx.new(|_| SliderState::new());
        let view = cx.new(|_| Sample {
            level: level.clone(),
            locked,
        });
        base::Root::new(view, window, cx)
    });
    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);
        let slider = window.find_by_label("音量");
        let id = slider.path().last().unwrap().clone();
        let width = slider.bounds().size.width;
        window.focus_next(cx);
        window.press("shift-right", cx);
        assert_eq!(level.read(cx).value().start(), 25.);
        assert_eq!(level.read(cx).value().end(), 75.);
        window.press("shift-left", cx);
        window.press("right", cx);
        assert_eq!(level.read(cx).value().start(), 20.);
        assert_eq!(level.read(cx).value().end(), 80.);
        window.click_at(id.clone(), point(width * 0.1, px(12.)), cx);
        assert_eq!(level.read(cx).value().start(), 10.);
        window.click_at(id, point(width * 0.9, px(12.)), cx);
        assert_eq!(level.read(cx).value().end(), 90.);
    })
    .unwrap();
}
