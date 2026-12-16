use crate::view::Page;
use crate::view::test_support::{open_page, with_page};
use gpui_kit::test::{TestAppContextExt as _, TestQueryExt as _, TestWindowExt as _};
use gpui_kit::{AppContext as _, TestAppContext, VisualTestContext, px};
use std::time::Duration;

#[gpui_kit::test]
fn popover_confirmation_is_cancellable_then_can_be_undone(cx: &mut TestAppContext) {
    with_page(cx, Page::Popover, 1080., 780., |window, cx| {
        window.click("pop-remove", cx);
        assert!(window.find("pop-confirm").visible());
        window.press("escape", cx);
        assert!(window.try_find("pop-confirm").is_none());
        window.click("pop-remove", cx);
        window.click("pop-cancel", cx);
        assert!(window.try_find("pop-confirm").is_none());
        window.click("pop-remove", cx);
        window.click("pop-confirm", cx);
        assert!(window.try_find("pop-confirm").is_none());
        window.click("toggle-mode", cx);
        window.click("pop-undo", cx);
        assert!(window.find("pop-remove").visible());
    });
}

#[gpui_kit::test]
fn popover_alignment_and_arrow_controls_work_in_a_narrow_window(cx: &mut TestAppContext) {
    with_page(cx, Page::Popover, 760., 520., |window, cx| {
        window.click("pop-arrow", cx);
        assert_eq!(window.find("pop-arrow").checked(), Some(false));
        for index in 0..8usize {
            let key = ("pop-place", index);
            assert!(window.find(key).visible(), "{index}");
            window.click(key, cx);
            let bubble = window.find("pop-dismiss");
            assert!(bubble.visible());
            if index == 4 {
                let trigger = window.find(key).bounds();
                // 右侧余量不足时改在左侧打开，整个气泡包括关闭按钮都应让开触发器。
                assert!(bubble.bounds().right() < trigger.left());
            }
            assert!(bubble.bounds().left() >= px(0.) && bubble.bounds().right() <= px(760.));
            assert!(bubble.bounds().bottom() <= px(520.));
            window.click("pop-dismiss", cx);
        }
    });
}

#[gpui_kit::test]
async fn menu_selection_changes_and_disablement_are_real(cx: &mut TestAppContext) {
    let handle = open_page(cx, Page::DropdownMenu, 760., 520.);
    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);
        window.click("dropdown-sort", cx);
        assert_eq!(window.find_by_label("文件大小").disabled(), Some(true));
        let name = window.find_by_label("文件名称");
        window.click(name.path().last().unwrap().clone(), cx);
    })
    .unwrap();
    cx.wait_for(handle.into(), Duration::from_secs(1), |window, _| {
        window.try_find_by_label("文件大小").is_none()
    })
    .await;
    cx.update_window(handle.into(), |_, window, cx| {
        window.click("toggle-mode", cx);
        assert_eq!(window.find("dropdown-sort").label(), Some("按文件名称排序"));
        window.click("dropdown-sort", cx);
        assert!(window.find_by_label("文件名称").visible());
        window.press("escape", cx);
    })
    .unwrap();
}

#[gpui_kit::test]
fn tooltip_follows_hover_and_leaves_with_the_pointer(cx: &mut TestAppContext) {
    let handle = open_page(cx, Page::Tooltip, 1080., 820.);
    let mut screen = VisualTestContext::from_window(handle.into(), cx);
    screen.simulate_accessibility_activation();
    let position = screen.update(|window, cx| {
        window.render_frame(cx);
        window.find("tip-star").bounds().center()
    });
    screen.simulate_mouse_move(position, None, Default::default());
    screen.run_until_parked();
    screen.executor().advance_clock(Duration::from_millis(400));
    screen.run_until_parked();
    screen.update(|window, cx| {
        window.render_frame(cx);
        let tree = window.debug_a11y_tree_json().unwrap();
        assert!(tree.contains(r#""role": "Tooltip""#));
        window.click("tip-star", cx);
        window.hover("menu-search", cx);
    });
    screen.run_until_parked();
    screen.update(|window, cx| {
        window.render_frame(cx);
        assert_eq!(window.find("tip-star").label(), Some("取消收藏"));
        assert!(
            !window
                .debug_a11y_tree_json()
                .unwrap()
                .contains(r#""role": "Tooltip""#)
        );
    });
}

#[gpui_kit::test]
async fn nested_menu_selects_an_item_without_losing_the_page(cx: &mut TestAppContext) {
    let handle = open_page(cx, Page::DropdownMenu, 1080., 780.);
    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);
        window.click("dropdown-folder", cx);
        let folder = window.find_by_label("设计资源");
        window.hover(folder.path().last().unwrap().clone(), cx);
    })
    .unwrap();
    cx.wait_for(handle.into(), Duration::from_secs(1), |window, _| {
        window
            .try_find_by_label("品牌配色")
            .is_some_and(|item| item.visible())
    })
    .await;
    cx.update_window(handle.into(), |_, window, cx| {
        let palette = window.find_by_label("品牌配色");
        window
            .within("submenu")
            .click(palette.path().last().unwrap().clone(), cx);
    })
    .unwrap();
    cx.wait_for(handle.into(), Duration::from_secs(1), |window, _| {
        window.try_find_by_label("品牌配色").is_none()
    })
    .await;
    cx.update_window(handle.into(), |_, window, _| {
        assert_eq!(
            window.find("dropdown-folder").label(),
            Some("选择目录 · 品牌配色")
        );
        assert_eq!(window.find("DropdownMenu").selected(), Some(true));
    })
    .unwrap();
}
