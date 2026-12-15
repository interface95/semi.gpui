use crate::view::{Page, test_support::open_page};
use gpui_kit::test::{TestQueryExt as _, TestWindowExt as _};
use gpui_kit::{App, ScrollDelta, TestAppContext, VisualTestContext, Window, point, px};
use std::time::Duration;

fn screen(cx: &mut TestAppContext, page: Page, w: f32) -> VisualTestContext {
    let handle = open_page(cx, page, w, 740.);
    let mut screen = VisualTestContext::from_window(handle.into(), cx);
    screen.update(|window, _| window.activate_window());
    screen.run_until_parked();
    screen
}

fn frame(screen: &mut VisualTestContext, action: impl FnOnce(&mut Window, &mut App)) {
    screen.run_until_parked();
    screen.update(|window, cx| {
        window.render_frame(cx);
        action(window, cx);
    });
}

fn choose(screen: &mut VisualTestContext, label: &str) {
    screen.run_until_parked();
    let position = screen.update(|window, cx| {
        window.render_frame(cx);
        window.find_by_label(label).bounds().center()
    });
    screen.simulate_click(position, Default::default());
}

#[gpui_kit::test]
fn tree_keyboard_selection_and_row_context_menu(cx: &mut TestAppContext) {
    let mut screen = screen(cx, Page::TreeView, 960.);
    frame(&mut screen, |window, cx| {
        window.click("tree-collapse", cx);
        assert!(window.try_find("tree-tokens").is_none());
        window.click("tree-expand", cx);
        window.click("tree-colors", cx);
        window.press("down", cx);
    });
    frame(&mut screen, |window, cx| {
        assert!(
            window
                .find("tree-info")
                .label()
                .unwrap()
                .contains("间距规范")
        );
        window.right_click("tree-colors", cx);
    });
    choose(&mut screen, "标记为常用");
    frame(&mut screen, |window, _| {
        assert!(
            window
                .find("tree-pinned")
                .label()
                .unwrap()
                .contains("语义色")
        );
    });
}

#[gpui_kit::test]
fn list_filters_current_items_and_preserves_confirmed_ids(cx: &mut TestAppContext) {
    let mut screen = screen(cx, Page::ListBox, 760.);
    frame(&mut screen, |window, cx| window.click("choice-sky", cx));
    frame(&mut screen, |window, cx| {
        assert_eq!(window.find("choice-count").label(), Some("已选择 1 项"));
        window.click("choice-filter", cx);
        window.input("晚霞", cx);
    });
    frame(&mut screen, |window, cx| {
        assert!(window.try_find("choice-sky").is_none());
        window.click("choice-sunset", cx);
    });
    frame(&mut screen, |window, cx| {
        assert_eq!(window.find("choice-count").label(), Some("已选择 2 项"));
        window.click("choice-clear", cx);
        assert_eq!(window.find("choice-count").label(), Some("已选择 0 项"));
    });
}

#[gpui_kit::test]
fn context_and_window_menus_share_state(cx: &mut TestAppContext) {
    let mut screen = screen(cx, Page::Menu, 760.);
    frame(&mut screen, |window, cx| {
        window.right_click("menu-surface", cx)
    });
    choose(&mut screen, "显示网格");
    frame(&mut screen, |window, cx| {
        assert_eq!(window.find("menu-state").label(), Some("网格已开启"));
        window.click("menu-view", cx);
    });
    choose(&mut screen, "显示网格");
    frame(&mut screen, |window, _| {
        assert_eq!(window.find("menu-state").label(), Some("网格已关闭"));
    });
}

#[gpui_kit::test]
fn commands_move_to_overflow_without_losing_handlers(cx: &mut TestAppContext) {
    let mut screen = screen(cx, Page::CommandBar, 760.);
    frame(&mut screen, |window, cx| {
        assert!(window.find("command-new").visible());
        assert!(window.try_find("command-export").is_none());
        window.click("command-overflow", cx);
    });
    choose(&mut screen, "导出");
    frame(&mut screen, |window, _| {
        assert!(
            window
                .find("command-state")
                .label()
                .unwrap()
                .contains("导出")
        );
    });
}

#[gpui_kit::test]
fn proportional_table_resizes_neighbors_and_resets(cx: &mut TestAppContext) {
    let mut screen = screen(cx, Page::TableView, 960.);
    frame(&mut screen, |window, cx| {
        let first = ("table-head", 0usize);
        let second = ("table-head", 1usize);
        let original = window.find(first).bounds();
        assert!(original.size.width > window.find(second).bounds().size.width);
        let handle = window.find(("table-grip", 0usize)).bounds().center();
        window.drag(handle, point(handle.x + px(40.), handle.y), cx);
        assert!(window.find(first).bounds().size.width > original.size.width + px(10.));
        window.click("table-even", cx);
        let w = window.find(first).bounds().size.width;
        assert!((w - window.find(second).bounds().size.width).abs() < px(2.));
        window.click("table-resize", cx);
        assert!(window.try_find(("table-grip", 0usize)).is_none());
    });
}

#[gpui_kit::test]
fn top_pull_and_explicit_refresh_are_gated_while_busy(cx: &mut TestAppContext) {
    let mut screen = screen(cx, Page::RefreshContainer, 760.);
    frame(&mut screen, |window, cx| {
        let scroll = |delta| ScrollDelta::Pixels(point(px(0.), px(delta)));
        window.scroll("refresh-body", scroll(-100.), cx);
        window.scroll("refresh-body", scroll(120.), cx);
        assert_eq!(window.find("refresh-status").label(), Some("已刷新 0 次"));
        window.scroll("refresh-body", scroll(90.), cx);
    });
    frame(&mut screen, |window, cx| {
        assert_eq!(window.find("refresh-now").disabled(), Some(true));
        window.scroll(
            "refresh-body",
            ScrollDelta::Pixels(point(px(0.), px(120.))),
            cx,
        );
    });
    screen.executor().advance_clock(Duration::from_secs(2));
    frame(&mut screen, |window, cx| {
        assert_eq!(window.find("refresh-status").label(), Some("已刷新 1 次"));
        window.click("refresh-now", cx);
    });
    screen.executor().advance_clock(Duration::from_secs(2));
    frame(&mut screen, |window, _| {
        assert_eq!(window.find("refresh-status").label(), Some("已刷新 2 次"));
    });
}

#[gpui_kit::test]
fn wide_commands_keep_keyboard_and_menu_state(cx: &mut TestAppContext) {
    let mut screen = screen(cx, Page::CommandBar, 1280.);
    frame(&mut screen, |window, cx| {
        assert!(window.try_find("command-overflow").is_none());
        window.click("command-new", cx);
        assert!(
            window
                .find("command-state")
                .label()
                .unwrap()
                .contains("新建 1")
        );
        // Kit 按钮的鼠标点击保留原焦点。先通过 Tab 进入工具栏再用方向键移动。
        for _ in 0..12 {
            window.press("shift-tab", cx);
            if window.find("command-new").focused() == Some(true) {
                break;
            }
        }
        assert_eq!(window.find("command-new").focused(), Some(true));
        window.press("right", cx);
        assert_eq!(window.find("command-duplicate").focused(), Some(true));
        window.press("space", cx);
    });
    frame(&mut screen, |window, cx| {
        assert!(
            window
                .find("command-state")
                .label()
                .unwrap()
                .contains("副本 1")
        );
        window.click("command-star", cx);
        window.click("command-compact", cx);
        window.click("command-export", cx);
        assert!(
            window
                .find("command-state")
                .label()
                .unwrap()
                .contains("1 份收藏")
        );
        window.click("command-reset", cx);
        assert!(
            window
                .find("command-state")
                .label()
                .unwrap()
                .contains("共 1 份")
        );
    });
}

#[gpui_kit::test]
fn keyboard_context_trigger_works_without_a_pointer_menu(cx: &mut TestAppContext) {
    let mut screen = screen(cx, Page::Menu, 960.);
    frame(&mut screen, |window, cx| {
        window.click("menu-surface", cx);
        window.press("shift-f10", cx);
    });
    choose(&mut screen, "显示网格");
    frame(&mut screen, |window, _| {
        assert_eq!(window.find("menu-state").label(), Some("网格已开启"))
    });
}
