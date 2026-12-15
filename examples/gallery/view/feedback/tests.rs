use crate::view::test_support::{click_page, open_gallery, with_gallery};
use gpui_kit::component::{ActiveTheme as _, WindowExt as _};
use gpui_kit::test::{TestAppContextExt as _, TestWindowExt as _};
use gpui_kit::{Role, TestAppContext, VisualTestContext, px};
use std::time::Duration;

#[gpui_kit::test]
fn alert_close_restore_and_undo_are_independent(cx: &mut TestAppContext) {
    with_gallery(cx, 1280., 820., |window, cx| {
        click_page(window, "Alert", cx);
        window.click("close", cx);
        assert!(window.try_find("close").is_none());
        window.click("alert-undo", cx);
        assert!(window.try_find("alert-undo").is_none());
        window.click("toggle-mode", cx);
        click_page(window, "Button", cx);
        click_page(window, "Alert", cx);
        window.click("alert-restore", cx);
        assert!(window.find("close").visible());
        window.click("alert-remove", cx);
        assert!(window.find("alert-undo").visible());
    });
}

#[gpui_kit::test]
fn placement_grid_wraps_and_supports_keyboard_navigation(cx: &mut TestAppContext) {
    with_gallery(cx, 760., 520., |window, cx| {
        window.click("menu-search", cx);
        window.input("Notification", cx);
        window.click("Notification", cx);
        let last = window.find(("notify-position", 5usize));
        assert_eq!(last.role(), Some(Role::RadioButton));
        assert!(last.bounds().right() < px(760.));
        let top = window.find(("notify-position", 2usize));
        assert_eq!(top.checked(), Some(true));
        assert!(last.bounds().top() > top.bounds().top());
        window.click(("notify-position", 3usize), cx);
        window.press("right", cx);
        assert_eq!(
            window.find(("notify-position", 4usize)).checked(),
            Some(true)
        );
        window.click("toggle-mode", cx);
        assert_eq!(
            window.find(("notify-position", 4usize)).checked(),
            Some(true)
        );
    });
}

#[gpui_kit::test]
async fn notifications_use_the_selected_corner_and_can_be_cleared(cx: &mut TestAppContext) {
    let handle = open_gallery(cx, 1280., 820.);
    let mut screen = VisualTestContext::from_window(handle.into(), cx);
    screen.simulate_accessibility_activation();
    screen.update(|window, cx| {
        window.render_frame(cx);
        click_page(window, "Notification", cx);
        window.click(("notify-position", 3usize), cx);
        window.click("notify-autohide", cx);
        window.click("notify-light-warning", cx);
    });
    cx.wait_for(handle.into(), Duration::from_secs(1), |window, _| {
        window.try_find("notification").is_some()
    })
    .await;
    screen.update(|window, cx| {
        let card = window.find("notification");
        assert_eq!(card.role(), Some(Role::Alert));
        assert!(card.bounds().left() < px(100.));
        assert!(card.bounds().top() > px(410.));
        assert!(window.debug_a11y_tree_json().unwrap().contains("空间不足"));
        for dark in [false, true] {
            if dark {
                gpui_semi::toggle_mode(cx);
                window.render_frame(cx);
            }
            let theme = cx.theme();
            assert_eq!(theme.is_dark(), dark);
            let fill = theme.background.blend(theme.warning.opacity(0.1));
            let width = window
                .find("notification")
                .bounds()
                .scale(window.scale_factor())
                .size
                .width;
            let quads = window.painted_quads();
            assert!(
                quads
                    .iter()
                    .any(|q| q.bounds.size.width == width && q.background == fill.into())
            );
            assert!(
                quads
                    .iter()
                    .any(|q| q.bounds.size.width == width && q.border_color == theme.warning)
            );
        }
        window.click("notify-clear", cx);
    });
    cx.wait_for(handle.into(), Duration::from_secs(1), |window, cx| {
        window.notifications(cx).is_empty()
    })
    .await;
}

#[gpui_kit::test]
async fn sample_notifications_expire_and_do_not_clear_unrelated_messages(cx: &mut TestAppContext) {
    let handle = open_gallery(cx, 1280., 820.);
    let mut screen = VisualTestContext::from_window(handle.into(), cx);
    screen.update(|window, cx| {
        window.render_frame(cx);
        click_page(window, "Notification", cx);
        window.click("notify-info", cx);
        assert_eq!(window.notifications(cx).len(), 1);
        window.hover("notify-clear", cx);
    });
    cx.run_until_parked();
    cx.background_executor.advance_clock(Duration::from_secs(6));
    cx.run_until_parked();
    cx.wait_for(handle.into(), Duration::from_secs(1), |window, cx| {
        window.notifications(cx).is_empty()
    })
    .await;
    let other = screen.update(|window, cx| {
        window.click("notify-autohide", cx);
        window.push_notification(
            gpui_kit::component::notification::Notification::new()
                .message("另一条消息")
                .autohide(false),
            cx,
        );
        let other = window.notifications(cx)[0].clone();
        for id in [
            "notify-success",
            "notify-error",
            "notify-warning",
            "notify-info",
        ] {
            window.click(id, cx);
        }
        assert_eq!(window.notifications(cx).len(), 4);
        other
    });
    cx.run_until_parked();
    cx.background_executor.advance_clock(Duration::from_secs(6));
    cx.run_until_parked();
    screen.update(|window, cx| {
        assert_eq!(window.notifications(cx).len(), 4);
        window.click("notify-clear", cx);
    });
    cx.wait_for(handle.into(), Duration::from_secs(1), |window, cx| {
        window.notifications(cx).as_slice() == std::slice::from_ref(&other)
    })
    .await;
}
