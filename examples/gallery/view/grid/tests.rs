use crate::view::{
    Page,
    test_support::{open_page, with_page},
};
use gpui_kit::test::TestWindowExt as _;
use gpui_kit::{AppContext, TestAppContext, VisualTestContext, px};

#[gpui_kit::test]
fn grid_search_can_hide_and_restore_the_selected_track(cx: &mut TestAppContext) {
    let handle = open_page(cx, Page::DataGrid, 1280., 820.);
    let mut screen = VisualTestContext::from_window(handle.into(), cx);
    screen.update(|window, cx| {
        window.render_frame(cx);
        window.click(("row", 0usize), cx);
        assert_eq!(window.find(("row", 0usize)).selected(), Some(true));
        window.click("grid-search", cx);
        window.input("无匹配曲目", cx);
    });
    screen.run_until_parked();
    screen.update(|window, cx| {
        window.render_frame(cx);
        assert!(window.find("grid-empty").visible());
        assert!(window.try_find(("row", 0usize)).is_none());
        window.press("escape", cx);
    });
    screen.run_until_parked();
    screen.update(|window, cx| {
        window.render_frame(cx);
        assert_eq!(window.find(("row", 0usize)).selected(), Some(true));
        window.input("港湾", cx);
    });
    screen.run_until_parked();
    screen.update(|window, cx| {
        window.render_frame(cx);
        assert!(
            window
                .find(("row", 0usize))
                .label()
                .unwrap()
                .contains("港湾")
        );
        window.within("grid-search").click("clean", cx);
    });
    screen.run_until_parked();
    screen.update(|window, cx| {
        window.render_frame(cx);
        assert_eq!(window.find(("row", 0usize)).selected(), Some(true));
    });
}

#[gpui_kit::test]
fn grid_sort_uses_duration_and_follows_a_track_across_themes(cx: &mut TestAppContext) {
    let handle = open_page(cx, Page::DataGrid, 1280., 820.);
    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);
        window.click(("row", 0usize), cx);
        window.click(("icon-sort", 4usize), cx);
    })
    .unwrap();
    cx.run_until_parked();
    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);
        assert!(
            window
                .find(("row", 0usize))
                .label()
                .unwrap()
                .contains("长夜列车")
        );
        assert_eq!(window.find(("row", 1usize)).selected(), Some(true));
        window.click("toggle-mode", cx);
    })
    .unwrap();
    for page in ["Tag", "DataGrid"] {
        cx.update_window(handle.into(), |_, window, cx| {
            window.render_frame(cx);
            window.click("menu-search", cx);
            window.press("escape", cx);
            window.input(page, cx);
            window.press("enter", cx);
        })
        .unwrap();
        cx.run_until_parked();
        cx.update_window(handle.into(), |_, window, cx| {
            window.render_frame(cx);
            assert_eq!(window.find(page).selected(), Some(true));
        })
        .unwrap();
    }
    cx.update_window(handle.into(), |_, window, _| {
        assert_eq!(window.find(("row", 1usize)).selected(), Some(true));
        assert!(
            window
                .find(("row", 1usize))
                .label()
                .unwrap()
                .contains("潮汐")
        );
    })
    .unwrap();
}

#[gpui_kit::test]
fn grid_fits_a_short_window_and_responds_to_the_keyboard(cx: &mut TestAppContext) {
    with_page(cx, Page::DataGrid, 760., 520., |window, cx| {
        let bounds = window.find("table").bounds();
        assert!(bounds.right() < px(760.) && bounds.bottom() < px(520.));
        assert!(bounds.size.height >= px(230.));
        window.click("grid-compact", cx);
        assert_eq!(window.find(("row", 0usize)).bounds().size.height, px(32.));
        window.click("grid-stripes", cx);
        assert_eq!(window.find("grid-stripes").checked(), Some(true));
        window.click(("row", 1usize), cx);
        window.press("down", cx);
        assert_eq!(window.find(("row", 2usize)).selected(), Some(true));
    });
}

#[gpui_kit::test]
fn grid_shift_sort_adds_duration_within_each_year(cx: &mut TestAppContext) {
    use gpui_kit::Modifiers;

    let handle = open_page(cx, Page::DataGrid, 1280., 820.);
    let mut screen = VisualTestContext::from_window(handle.into(), cx);
    for (column, modifiers, expected) in [
        (5usize, Modifiers::default(), "慢半拍"),
        (4usize, Modifiers::shift(), "雨停以前"),
        (4usize, Modifiers::shift(), "流明"),
        (4usize, Modifiers::shift(), "慢半拍"),
    ] {
        let point = screen.update(|window, cx| {
            window.render_frame(cx);
            window.find(("icon-sort", column)).bounds().center()
        });
        screen.simulate_click(point, modifiers);
        screen.run_until_parked();
        screen.update(|window, cx| {
            window.render_frame(cx);
            let first = window.find(("row", 0usize));
            assert!(first.label().unwrap().contains(expected), "{first:?}");
        });
    }
}

#[gpui_kit::test]
fn a_new_selection_supersedes_a_hidden_selection_even_after_escape(cx: &mut TestAppContext) {
    let handle = open_page(cx, Page::DataGrid, 1280., 820.);
    let mut screen = VisualTestContext::from_window(handle.into(), cx);
    screen.update(|window, cx| {
        window.render_frame(cx);
        window.click(("row", 0usize), cx);
        window.click("grid-search", cx);
        window.input("bLuE", cx);
    });
    screen.run_until_parked();
    screen.update(|window, cx| {
        window.render_frame(cx);
        assert!(
            window
                .find(("row", 0usize))
                .label()
                .unwrap()
                .contains("Blue Echo")
        );
        window.click(("row", 1usize), cx);
        assert_eq!(window.find(("row", 1usize)).selected(), Some(true));
        window.press("escape", cx);
        assert_eq!(window.find(("row", 1usize)).selected(), Some(false));
    });
    screen.run_until_parked();
    screen.update(|window, cx| {
        window.within("grid-search").click("clean", cx);
    });
    screen.run_until_parked();
    screen.update(|window, cx| {
        window.render_frame(cx);
        assert_eq!(window.find(("row", 0usize)).selected(), Some(false));
    });
}

#[gpui_kit::test]
fn grid_allows_column_resizing_and_keeps_labels_bound_to_their_values(cx: &mut TestAppContext) {
    use gpui_kit::point;
    with_page(cx, Page::DataGrid, 1280., 820., |window, cx| {
        let artist = ("col-header", 1usize);
        let album = ("col-header", 2usize);
        let before = window.find(artist).bounds();
        let start = point(before.right() - px(1.), before.center().y);
        window.drag(start, point(start.x + px(28.), start.y), cx);
        let after = window.find(artist).bounds();
        assert!(after.size.width > before.size.width);
        let neighbor = window.find(album).bounds();
        window.drag(
            after.center(),
            point(neighbor.right() - px(18.), neighbor.center().y),
            cx,
        );
        assert_eq!(window.find(artist).label(), Some("专辑"));
        assert_eq!(window.find(album).label(), Some("艺人"));
        assert!(
            window
                .find(("row", 0usize))
                .label()
                .unwrap()
                .contains("岛屿来信, 许澄")
        );
    });
}

#[gpui_kit::test]
fn resizing_reflows_only_the_automatic_grid_column(cx: &mut TestAppContext) {
    use gpui_kit::{point, size};
    let handle = open_page(cx, Page::DataGrid, 1280., 820.);
    let artist = ("col-header", 1usize);
    let width = cx
        .update_window(handle.into(), |_, window, cx| {
            window.render_frame(cx);
            window.click(("title", 1usize), cx);
            let before = window.find(artist).bounds();
            let start = point(before.right() - px(1.), before.center().y);
            window.drag(start, point(start.x + px(28.), start.y), cx);
            let width = window.find(artist).bounds().size.width;
            assert!(width > before.size.width);
            width
        })
        .unwrap();
    for (viewport, title_width) in [(760., 156.), (1280., 216.)] {
        cx.simulate_window_resize(handle.into(), size(px(viewport), px(600.)));
        cx.run_until_parked();
        cx.update_window(handle.into(), |_, window, cx| {
            window.render_frame(cx);
            assert_eq!(
                window.find(("col-header", 0usize)).bounds().size.width,
                px(title_width)
            );
            assert_eq!(window.find(artist).bounds().size.width, width);
            assert_eq!(window.find(("row", 1usize)).selected(), Some(true));
        })
        .unwrap();
    }

    let title = ("col-header", 0usize);
    let manual = cx
        .update_window(handle.into(), |_, window, cx| {
            let before = window.find(title).bounds();
            let start = point(before.right() - px(1.), before.center().y);
            window.drag(start, point(start.x + px(24.), start.y), cx);
            let width = window.find(title).bounds().size.width;
            assert!(width > before.size.width);
            width
        })
        .unwrap();
    cx.simulate_window_resize(handle.into(), size(px(760.), px(520.)));
    cx.run_until_parked();
    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);
        assert_eq!(window.find(title).bounds().size.width, manual);
        assert_eq!(window.find(artist).bounds().size.width, width);
    })
    .unwrap();
}

#[gpui_kit::test]
fn horizontal_scrolling_keeps_the_title_visible(cx: &mut TestAppContext) {
    use gpui_kit::{ScrollDelta, point};
    with_page(cx, Page::DataGrid, 760., 520., |window, cx| {
        let first = ("col-header", 0usize);
        let left = window.find(first).bounds().left();
        window.scroll(
            ("row", 1usize),
            ScrollDelta::Pixels(point(px(-900.), px(0.))),
            cx,
        );
        window.render_frame(cx);
        assert!(window.find(("col-header", 5usize)).visible());
        assert_eq!(window.find(first).bounds().left(), left);
    });
}

#[gpui_kit::test]
fn double_click_edits_the_sorted_record_and_preserves_its_identity(cx: &mut TestAppContext) {
    use gpui_kit::{MouseButton, MouseDownEvent, MouseUpEvent};
    let handle = open_page(cx, Page::DataGrid, 1280., 820.);
    let mut screen = VisualTestContext::from_window(handle.into(), cx);
    screen.update(|window, cx| {
        window.render_frame(cx);
        window.click(("icon-sort", 4usize), cx);
    });
    screen.run_until_parked();
    let position = screen.update(|window, cx| {
        window.render_frame(cx);
        assert!(
            window
                .find(("row", 0usize))
                .label()
                .unwrap()
                .contains("长夜列车")
        );
        window.find(("duration", 7usize)).bounds().center()
    });
    screen.simulate_click(position, Default::default());
    screen.simulate_event(MouseDownEvent {
        button: MouseButton::Left,
        position,
        click_count: 2,
        ..Default::default()
    });
    screen.simulate_event(MouseUpEvent {
        button: MouseButton::Left,
        position,
        click_count: 2,
        ..Default::default()
    });
    screen.run_until_parked();
    screen.update(|window, cx| {
        window.render_frame(cx);
        assert_eq!(window.find("grid-editor").value(), Some("6:36"));
        window.input("4:59", cx);
        window.press("enter", cx);
    });
    screen.run_until_parked();
    screen.update(|window, cx| {
        window.render_frame(cx);
        assert!(window.try_find("grid-editor").is_none());
        let selected = window.find(("row", 1usize));
        assert_eq!(selected.selected(), Some(true));
        assert!(selected.label().unwrap().contains("长夜列车"));
        assert!(selected.label().unwrap().contains("4:59"));
        assert!(
            window
                .find(("row", 0usize))
                .label()
                .unwrap()
                .contains("潮汐")
        );
    });
}
