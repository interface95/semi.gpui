use super::{SemiAvatar, SemiAvatarGroup};
use crate::SemanticColor;
use gpui_kit::component::{ActiveTheme as _, IconName, Theme, ThemeMode, h_flex};
use gpui_kit::test::TestWindowExt as _;
use gpui_kit::{
    AppContext, Context, IntoElement, ParentElement as _, Render, Role, SharedUri, Styled as _,
    TestAppContext, Window, base, px, size,
};

struct Demo;

impl Render for Demo {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        h_flex()
            .gap_4()
            .p_4()
            .child(SemiAvatar::new("name", "Alice Brown"))
            .child(SemiAvatar::new("blank", "   "))
            .child(
                SemiAvatar::new("guest", "访客")
                    .icon(IconName::User, SemanticColor::Primary)
                    .square(true)
                    .size(px(48.)),
            )
            .child(
                SemiAvatarGroup::new(
                    "people",
                    (0..5usize).map(|i| SemiAvatar::new(("member", i), "林")),
                )
                .limit(2),
            )
            .child(SemiAvatarGroup::new("just-more", [SemiAvatar::new("none", "王")]).limit(0))
            .child(SemiAvatarGroup::new("exact", [SemiAvatar::new("last", "王")]).limit(1))
    }
}

#[gpui_kit::test]
fn pictures_keep_the_frame_size_and_failed_loads_show_the_initials(cx: &mut TestAppContext) {
    struct Pictures;
    impl Render for Pictures {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let source =
                base::test_support::sized_image_source(120, 60)(&SharedUri::from("team.png"));
            h_flex()
                .gap_4()
                .child(SemiAvatar::new("photo", "Lin Su").src(source))
                .child(
                    SemiAvatar::new("missing", "Eva Li").src("https://example.invalid/missing.png"),
                )
        }
    }

    cx.update(|cx| {
        gpui_kit::init(cx);
        crate::init(cx);
    });
    let (_, screen) = cx.add_window_view(|_, _| Pictures);
    // 测试客户端返回 404。第二帧检查实际绘制的头像和替代文字。
    screen.update(|window, cx| window.draw(cx).clear(cx));
    screen.run_until_parked();
    screen.update(|window, cx| {
        window.draw(cx).clear(cx);
        assert_eq!(window.find("photo").bounds().size, size(px(40.), px(40.)));
        assert_eq!(window.find("missing").label(), Some("Eva Li"));
        let texts = base::test_support::texts(window);
        assert!(
            texts
                .iter()
                .any(|text| text.visible() && text.text() == "EL")
        );
        assert!(
            !texts
                .iter()
                .any(|text| text.visible() && text.text() == "LS")
        );
    });
}

#[gpui_kit::test]
fn groups_limit_by_visible_members_and_recompute_icon_colors(cx: &mut TestAppContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        crate::init(cx);
    });
    let handle = cx.open_window(size(px(540.), px(240.)), |window, cx| {
        let demo = cx.new(|_| Demo);
        base::Root::new(demo, window, cx)
    });
    cx.update_window(handle.into(), |_, window, cx| {
        for mode in [ThemeMode::Light, ThemeMode::Dark] {
            Theme::change(mode, None, cx);
            window.render_frame(cx);
            assert_eq!(window.find("name").label(), Some("Alice Brown"));
            assert_eq!(window.find("name").role(), Some(Role::Image));
            assert_eq!(window.find("blank").label(), None);
            assert!(window.find("blank").visible());
            assert_eq!(window.find("name").bounds().size, size(px(40.), px(40.)));
            let guest = window.find("guest").bounds();
            assert_eq!(guest.size, size(px(48.), px(48.)));
            assert!(
                window
                    .painted_quads()
                    .iter()
                    .any(|q| q.bounds == guest.scale(window.scale_factor())
                        && q.background == cx.theme().primary.into())
            );
            assert_eq!(
                window.within("people").find("avatar-more").value(),
                Some("+3")
            );
            assert_eq!(
                window.within("just-more").find("avatar-more").value(),
                Some("+1")
            );
            assert!(window.within("exact").try_find("avatar-more").is_none());
            let first = window.find(("member", 0usize)).bounds();
            let second = window.find(("member", 1usize)).bounds();
            assert!(first.left() < second.left() && second.left() < first.right());
            assert!(window.try_find(("member", 2usize)).is_none());
            assert!(window.try_find("none").is_none());
        }
    })
    .unwrap();
}
