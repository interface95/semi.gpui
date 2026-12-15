use crate::view::{
    Page,
    test_support::{open_page, with_page},
};
use gpui_kit::test::{TestQueryExt as _, TestWindowExt as _};
use gpui_kit::{TestAppContext, VisualTestContext, point, px};

#[gpui_kit::test]
fn expander_accepts_keyboard_activation_and_accordion_closes_its_neighbor(cx: &mut TestAppContext) {
    with_page(cx, Page::Expander, 820., 740., |window, cx| {
        assert_eq!(window.find("details").expanded(), Some(true));
        window.click("details", cx);
        assert_eq!(window.find("details").expanded(), Some(false));
        assert!(window.try_find("details-name").is_none());
        window.press("space", cx);
        assert!(window.find("details-name").visible());
        window.click(("chapter", 1usize), cx);
        assert_eq!(window.find(("chapter", 0usize)).expanded(), Some(false));
        assert_eq!(window.find(("chapter", 1usize)).expanded(), Some(true));
        window.press("enter", cx);
        assert_eq!(window.find(("chapter", 1usize)).expanded(), Some(false));
    });
}

#[gpui_kit::test]
fn drag_changes_both_panes_of_the_splitter_and_reset_restores_first_panel(cx: &mut TestAppContext) {
    with_page(cx, Page::GridSplitter, 860., 740., |window, cx| {
        let left = window.find("files-pane").bounds();
        let right = window.find("editor-pane").bounds();
        window.click(("preview-file", 2usize), cx);
        assert_eq!(window.find("editor-pane").label(), Some("设计色板"));
        let start = point(left.right(), left.center().y);
        window.drag(start, point(start.x + px(56.), start.y), cx);
        window.render_frame(cx);
        assert!(window.find("files-pane").bounds().size.width > left.size.width);
        assert!(window.find("editor-pane").bounds().size.width < right.size.width);
        window.click("splitter-reset", cx);
        assert_eq!(
            window.find("files-pane").bounds().size.width,
            left.size.width
        );
        window.click("splitter-axis", cx);
        let item = window.find(("preview-file", 2usize));
        assert_eq!(item.selected(), Some(true));
        assert!(item.bounds().bottom() <= window.find("files-pane").bounds().bottom());
        assert!(
            window.find("editor-pane").bounds().top()
                >= window.find("files-pane").bounds().bottom()
        );
    });
}

#[gpui_kit::test]
fn drawer_page_has_distinct_inline_compact_and_overlay_layouts(cx: &mut TestAppContext) {
    let handle = open_page(cx, Page::DrawerPage, 1000., 730.);
    let mut screen = VisualTestContext::from_window(handle.into(), cx);
    let closed = screen.update(|window, cx| {
        window.render_frame(cx);
        let closed = window.find("drawer-body").bounds();
        window.click("drawer-toggle", cx);
        assert_eq!(window.find("drawer-body").bounds(), closed);
        assert!(window.find("panel-shade").visible());
        closed
    });
    // 聚焦请求延迟到布局后，键盘事件需等待焦点转移。
    screen.run_until_parked();
    screen.update(|window, cx| {
        window.render_frame(cx);
        assert!(gpui_kit::base::active_focus_trap(window, cx).is_some());
        window.press("escape", cx);
        assert!(window.try_find("panel-shade").is_none());
        window.click(("drawer-mode", 1usize), cx);
        window.click("drawer-toggle", cx);
        assert!(window.find("drawer-body").bounds().left() > closed.left());
        assert!(window.try_find("panel-shade").is_none());
        window.click(("drawer-mode", 3usize), cx);
        let opened = window.find("drawer-body").bounds();
        window.click("drawer-toggle", cx);
        let compact = window.find("drawer-body").bounds();
        assert!(compact.left() > closed.left() && compact.left() < opened.left());
        window.click(("drawer-destination", 2usize), cx);
        assert_eq!(window.find("drawer-body").label(), Some("收藏"));
    });
}

#[gpui_kit::test]
fn split_view_adapts_to_its_actual_content_width(cx: &mut TestAppContext) {
    for (width, overlay) in [(760., true), (1200., false)] {
        with_page(cx, Page::SplitView, width, 640., |window, cx| {
            window.render_frame(cx);
            let collapsed = window.find("split-body").bounds();
            window.click("split-toggle", cx);
            window.render_frame(cx);
            let expanded = window.find("split-body").bounds();
            assert_eq!(expanded == collapsed, overlay);
            assert_eq!(window.try_find("panel-shade").is_some(), overlay);
            window.click(("split-destination", 1usize), cx);
            assert_eq!(window.find("split-body").label(), Some("稍后读"));
            assert!(window.try_find("panel-shade").is_none());
            assert_eq!(window.find("split-toggle").expanded(), Some(!overlay));
        });
    }
}

#[gpui_kit::test]
fn navigation_back_forward_and_branching_preserve_position(cx: &mut TestAppContext) {
    with_page(cx, Page::NavigationPage, 760., 520., |window, cx| {
        assert_eq!(window.find("history-back").disabled(), Some(true));
        window.click(("history-go", 1usize), cx);
        assert_eq!(window.find("history-current").label(), Some("设计稿"));
        window.click("history-back", cx);
        assert_eq!(window.find("history-current").label(), Some("工作区"));
        window.click("history-forward", cx);
        assert_eq!(window.find("history-current").label(), Some("设计稿"));
        window.click("history-back", cx);
        window.click(("history-go", 2usize), cx);
        assert_eq!(window.find("history-forward").disabled(), Some(true));
    });
}

#[gpui_kit::test]
fn page_tabs_keep_independent_drafts_across_theme_changes(cx: &mut TestAppContext) {
    with_page(cx, Page::TabbedPage, 760., 520., |window, cx| {
        window.click("tabbed-note", cx);
        window.input("稍后整理", cx);
        let tab = window.find_by_label("讨论");
        window.click(tab.path().last().unwrap().clone(), cx);
        assert_eq!(window.find("tabbed-note").value(), Some(""));
        window.click("toggle-mode", cx);
        let tab = window.find_by_label("概览");
        window.click(tab.path().last().unwrap().clone(), cx);
        assert_eq!(window.find("tabbed-note").value(), Some("稍后整理"));
    });
}

#[gpui_kit::test]
fn scroll_viewer_buttons_scroll_only_the_inner_list(cx: &mut TestAppContext) {
    with_page(cx, Page::ScrollViewer, 760., 520., |window, cx| {
        let top = window.find(("log-row", 0usize)).bounds().top();
        window.click("scroll-bottom", cx);
        window.render_frame(cx);
        assert!(window.find(("log-row", 29usize)).visible());
        assert!(window.find(("log-row", 0usize)).bounds().top() < top);
        window.click("scroll-top", cx);
        window.render_frame(cx);
        assert_eq!(window.find(("log-row", 0usize)).bounds().top(), top);
    });
}

#[gpui_kit::test]
fn tab_strips_keep_the_same_selection_and_ignore_disabled_items(cx: &mut TestAppContext) {
    with_page(cx, Page::TabStrip, 1080., 700., |window, cx| {
        window.within("strip-line").click(1usize, cx);
        assert_eq!(
            window.find("strip-status").label(),
            Some("当前目录  /  设计稿")
        );
        assert_eq!(
            window.within("strip-folder").find(1usize).selected(),
            Some(true)
        );
        window.within("strip-folder").click(7usize, cx);
        assert_eq!(
            window.find("strip-status").label(),
            Some("当前目录  /  设计稿")
        );
    });
}

#[gpui_kit::test]
fn header_and_content_actions_remain_available_in_a_small_window(cx: &mut TestAppContext) {
    with_page(
        cx,
        Page::HeaderedContentControl,
        760.,
        520.,
        |window, cx| {
            assert_eq!(window.find("notifications-enabled").checked(), Some(true));
            window.click("notifications-enabled", cx);
            assert_eq!(window.find("notifications-enabled").checked(), Some(false));
        },
    );
    with_page(cx, Page::ContentPage, 760., 520., |window, cx| {
        window.click("content-save", cx);
        assert_eq!(window.find("content-save").label(), Some("已收藏"));
    });
}
