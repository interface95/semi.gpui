use crate::view::test_support::{click_page, with_gallery};
use gpui_kit::test::TestWindowExt as _;
use gpui_kit::{Role, TestAppContext, px, size};

#[gpui_kit::test]
fn badge_counter_can_cross_the_limit_and_reset(cx: &mut TestAppContext) {
    with_gallery(cx, 1280., 820., |window, cx| {
        click_page(window, "Badge", cx);
        assert_eq!(window.find("badge-live").value(), Some("99"));
        window.click("badge-add", cx);
        assert_eq!(window.find("badge-live").value(), Some("99+"));
        assert_eq!(window.find("badge-live").label(), Some("100 条未读消息"));
        window.click("toggle-mode", cx);
        assert_eq!(window.find("badge-live").value(), Some("99+"));
        window.click("badge-remove", cx);
        assert_eq!(window.find("badge-live").value(), Some("99"));
        window.click("badge-clear", cx);
        assert!(window.try_find("badge-live").is_none());
        assert_eq!(window.find("badge-remove").disabled(), Some(true));
        assert_eq!(window.find("badge-zero").value(), Some("0"));
        window.click("badge-add", cx);
        assert_eq!(window.find("badge-live").value(), Some("1"));
        window.click("badge-reset", cx);
        assert_eq!(window.find("badge-live").value(), Some("99"));
    });
}

#[gpui_kit::test]
fn status_dots_touch_the_avatar_and_expansion_is_keyboard_accessible(cx: &mut TestAppContext) {
    with_gallery(cx, 1280., 820., |window, cx| {
        click_page(window, "Avatar", cx);
        for i in 0..8usize {
            let avatar = window.find(("status", i)).bounds();
            let dot = window.find(("presence", i)).bounds();
            let inset = if i.is_multiple_of(2) { px(6.) } else { px(2.) };
            assert_eq!(dot.center().x, avatar.right() - inset);
            assert_eq!(dot.center().y, avatar.bottom() - inset);
        }
        for _ in 0..60 {
            if window.find("avatar-expand").focused() == Some(true) {
                break;
            }
            window.press("tab", cx);
        }
        assert_eq!(window.find("avatar-expand").focused(), Some(true));
        window.press("space", cx);
        assert_eq!(window.find("avatar-expand").expanded(), Some(true));
        assert!(window.find(("member", 5usize)).visible());
    });
}

#[gpui_kit::test]
fn avatars_keep_dimensions_and_group_expansion_across_pages(cx: &mut TestAppContext) {
    with_gallery(cx, 1280., 820., |window, cx| {
        click_page(window, "Avatar", cx);
        for width in [20usize, 24, 32, 40, 48, 72, 128] {
            let avatar = window.find(("avatar-size", width));
            let value = px(width as f32);
            assert_eq!(avatar.role(), Some(Role::Image));
            assert_eq!(avatar.bounds().size, size(value, value));
        }
        assert_eq!(window.find("avatar-icon").label(), Some("访客"));
        assert_eq!(
            window.within("avatar-team").find("avatar-more").value(),
            Some("+3")
        );
        window.click("avatar-expand", cx);
        assert!(window.try_find("avatar-more").is_none());
        assert!(window.find(("member", 5usize)).visible());
        click_page(window, "Badge", cx);
        click_page(window, "Avatar", cx);
        assert!(window.find(("member", 5usize)).visible());
        window.click("avatar-expand", cx);
        assert!(window.try_find(("member", 5usize)).is_none());
    });
}

#[gpui_kit::test]
fn identity_controls_fit_the_minimum_window(cx: &mut TestAppContext) {
    with_gallery(cx, 760., 520., |window, cx| {
        window.click("menu-search", cx);
        window.input("GPUI 扩展", cx);
        window.click("Badge", cx);
        for id in ["badge-live", "badge-clear", "badge-zero"] {
            assert!(window.find(id).bounds().right() < px(760.));
        }
        click_page(window, "Avatar", cx);
        for width in [20usize, 24, 32, 40, 48, 72, 128] {
            let avatar = window.find(("avatar-size", width));
            assert!(avatar.bounds().right() < px(760.));
        }
    });
}
