use crate::view::test_support::{click_page, with_gallery};
use gpui_kit::component::{ActiveTheme as _, Colorize as _};
use gpui_kit::test::TestWindowExt as _;
use gpui_kit::{ScrollDelta, TestAppContext, point, px};

#[gpui_kit::test]
fn palette_tracks_the_selected_key_and_copies_the_current_theme(cx: &mut TestAppContext) {
    with_gallery(cx, 1280., 820., |window, cx| {
        click_page(window, "Palette", cx);
        assert_eq!(window.find("primary.background").checked(), Some(true));
        window.click("success.background", cx);
        window.press("right", cx);
        assert_eq!(
            window.find("success.hover.background").checked(),
            Some(true)
        );
        window.click("copy-key", cx);
        assert_eq!(
            cx.read_from_clipboard().and_then(|v| v.text()).as_deref(),
            Some("success.hover.background")
        );
        window.click("copy-hex", cx);
        assert_eq!(
            cx.read_from_clipboard().and_then(|v| v.text()).as_deref(),
            Some("#30953B")
        );

        window.click("toggle-mode", cx);
        click_page(window, "Button", cx);
        click_page(window, "Palette", cx);
        assert_eq!(
            window.find("success.hover.background").checked(),
            Some(true)
        );
        window.click("copy-hex", cx);
        let hex = cx.read_from_clipboard().and_then(|v| v.text()).unwrap();
        assert_eq!(hex, cx.theme().success_hover.to_hex());
        assert_ne!(hex, "#30953B");
    });
}

#[gpui_kit::test]
fn palette_keeps_details_in_reach_in_the_minimum_window(cx: &mut TestAppContext) {
    with_gallery(cx, 760., 520., |window, cx| {
        click_page(window, "Palette", cx);
        let details = window.find("copy-key").bounds();
        let first = window.find("primary.background").bounds();
        assert!(details.bottom() < first.top());
        assert!(details.right() < px(760.));
        assert!(window.find("primary.foreground").bounds().right() < px(760.));
        window.click("palette-toggle", cx);
        assert!(window.try_find("copy-key").is_none());
        assert_eq!(window.find("palette-toggle").expanded(), Some(false));
        window.click("primary.hover.background", cx);
        assert!(window.find("copy-hex").visible());
        assert_eq!(
            window.find("primary.hover.background").checked(),
            Some(true)
        );
        window.click("copy-rgb", cx);
        assert_eq!(
            cx.read_from_clipboard().and_then(|v| v.text()).as_deref(),
            Some("rgb(0, 98, 214)")
        );
    });
}

#[gpui_kit::test]
fn palette_details_stay_visible_while_browsing_translucent_colors(cx: &mut TestAppContext) {
    with_gallery(cx, 760., 520., |window, cx| {
        click_page(window, "Palette", cx);
        let top = window.find("copy-hex").bounds().top();
        window.scroll(
            "primary.background",
            ScrollDelta::Pixels(point(px(0.), px(-1800.))),
            cx,
        );
        assert!(window.find("border").visible());
        window.click("border", cx);
        assert_eq!(window.find("copy-hex").bounds().top(), top);
        assert!(window.find("copy-hex").visible());
        window.click("copy-hex", cx);
        assert_eq!(
            cx.read_from_clipboard().and_then(|v| v.text()).as_deref(),
            Some("#1C1F2314")
        );
        window.click("foreground", cx);
        window.click("copy-hex", cx);
        assert_eq!(
            cx.read_from_clipboard().and_then(|v| v.text()).as_deref(),
            Some("#1C1F23")
        );
    });
}
