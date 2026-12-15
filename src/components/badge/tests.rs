use super::{BadgeAppearance, BadgePosition, SemiBadge};
use crate::SemanticColor;
use gpui_kit::base::TestSupportExt as _;
use gpui_kit::component::{ActiveTheme as _, Theme, ThemeMode, h_flex};
use gpui_kit::test::TestWindowExt as _;
use gpui_kit::{
    AppContext, Context, InteractiveElement as _, IntoElement, ParentElement as _, Render,
    Styled as _, TestAppContext, Window, base, div, px, size,
};

struct Demo;

impl Render for Demo {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        h_flex()
            .gap_6()
            .p_6()
            .items_center()
            .child(SemiBadge::count("zero", 0))
            .child(SemiBadge::count("visible-zero", 0).show_zero(true))
            .child(SemiBadge::count("max", 9).max(9))
            .child(SemiBadge::count("extra", usize::MAX).max(9))
            .child(SemiBadge::text("text", "NEW").appearance(BadgeAppearance::Light))
            .child(SemiBadge::count("inverse", 16).appearance(BadgeAppearance::Inverted))
            .child(SemiBadge::count("neutral", 3).color(SemanticColor::Neutral))
            .child(SemiBadge::dot("offline", "离线").color(SemanticColor::Neutral))
            .children(
                [
                    BadgePosition::TopLeft,
                    BadgePosition::TopRight,
                    BadgePosition::BottomRight,
                    BadgePosition::BottomLeft,
                ]
                .into_iter()
                .enumerate()
                .map(|(i, position)| {
                    SemiBadge::dot(("dot", i), "在线")
                        .color(SemanticColor::Success)
                        .position(position)
                        .child(div().id(("base", i)).test_support().size(px(32.)))
                }),
            )
    }
}

#[gpui_kit::test]
fn counts_and_corner_dots_use_the_current_theme(cx: &mut TestAppContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        crate::init(cx);
    });
    let handle = cx.open_window(size(px(680.), px(200.)), |window, cx| {
        let demo = cx.new(|_| Demo);
        base::Root::new(demo, window, cx)
    });
    cx.update_window(handle.into(), |_, window, cx| {
        for mode in [ThemeMode::Light, ThemeMode::Dark] {
            Theme::change(mode, None, cx);
            window.render_frame(cx);
            assert!(window.try_find("zero").is_none());
            assert_eq!(window.find("visible-zero").value(), Some("0"));
            assert_eq!(window.find("max").value(), Some("9"));
            assert_eq!(window.find("extra").value(), Some("9+"));
            assert_eq!(
                window.find("extra").label(),
                Some(usize::MAX.to_string().as_str())
            );
            assert_eq!(window.find("text").value(), Some("NEW"));
            assert_eq!(window.find("inverse").bounds().size.height, px(18.));
            for id in ["neutral", "offline"] {
                let bounds = window.find(id).bounds().scale(window.scale_factor());
                assert!(
                    window.painted_quads().iter().any(|q| q.bounds == bounds
                        && q.background == cx.theme().muted_foreground.into())
                );
            }
            for i in 0..4usize {
                let dot = window.find(("dot", i));
                let dot_bounds = dot.bounds();
                let host = window.find(("base", i)).bounds();
                assert_eq!(dot.label(), Some("在线"));
                assert_eq!(dot_bounds.size, size(px(8.), px(8.)));
                assert_eq!(
                    dot_bounds.center().x,
                    if i == 0 || i == 3 {
                        host.left()
                    } else {
                        host.right()
                    }
                );
                assert_eq!(
                    dot_bounds.center().y,
                    if i < 2 { host.top() } else { host.bottom() }
                );
                assert!(
                    window
                        .painted_quads()
                        .iter()
                        .any(|q| q.bounds == dot_bounds.scale(window.scale_factor())
                            && q.background == cx.theme().success.into())
                );
            }
        }
    })
    .unwrap();
}
