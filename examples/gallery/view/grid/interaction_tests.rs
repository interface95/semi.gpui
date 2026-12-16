use crate::view::{Page, test_support::open_page};
use gpui_kit::test::{TestQueryExt as _, TestWindowExt as _};
use gpui_kit::{App, Role, TestAppContext, VisualTestContext, Window, point, px};

fn grid(cx: &mut TestAppContext) -> VisualTestContext {
    let handle = open_page(cx, Page::DataGrid, 1280., 820.);
    let mut screen = VisualTestContext::from_window(handle.into(), cx);
    screen.update(|window, _| window.activate_window());
    screen.run_until_parked();
    screen
}

// 排序重建和输入框聚焦会在事件回调返回后执行。
fn frame(screen: &mut VisualTestContext, action: impl FnOnce(&mut Window, &mut App)) {
    screen.run_until_parked();
    screen.update(|window, cx| {
        window.render_frame(cx);
        action(window, cx);
    });
}

fn edit(screen: &mut VisualTestContext, key: &'static str, id: usize) {
    frame(screen, |window, cx| window.click((key, id), cx));
    frame(screen, |window, cx| window.press("f2", cx));
}

#[gpui_kit::test]
fn tab_and_reverse_tab_follow_reordered_columns_and_escape_discards_only_the_draft(
    cx: &mut TestAppContext,
) {
    let mut screen = grid(cx);
    frame(&mut screen, |window, cx| {
        let artist = window.find(("col-header", 1usize)).bounds();
        let album = window.find(("col-header", 2usize)).bounds();
        window.drag(
            artist.center(),
            point(album.right() - px(18.), album.center().y),
            cx,
        );
        assert_eq!(window.find(("col-header", 1usize)).label(), Some("专辑"));
    });
    edit(&mut screen, "title", 0);
    frame(&mut screen, |window, cx| {
        assert_eq!(window.find("grid-editor").value(), Some("潮汐"));
        window.input("海岸纪事", cx);
    });
    frame(&mut screen, |window, cx| window.press("tab", cx));
    frame(&mut screen, |window, cx| {
        let editor = window.find("grid-editor");
        assert_eq!(editor.label(), Some("编辑专辑"));
        assert_eq!(editor.value(), Some("岛屿来信"));
        window.input("海边散记", cx);
    });
    frame(&mut screen, |window, cx| window.press("shift-tab", cx));
    frame(&mut screen, |window, cx| {
        let editor = window.find("grid-editor");
        assert_eq!(editor.label(), Some("编辑曲名"));
        assert_eq!(editor.value(), Some("海岸纪事"));
        window.input("未保存的标题", cx);
    });
    frame(&mut screen, |window, cx| window.press("escape", cx));
    frame(&mut screen, |window, _| {
        assert!(window.try_find("grid-editor").is_none());
        assert_eq!(window.find(("title", 0usize)).value(), Some("海岸纪事"));
        assert_eq!(window.find(("album", 0usize)).value(), Some("海边散记"));
        assert_eq!(window.find(("artist", 0usize)).value(), Some("许澄"));
    });
}

#[gpui_kit::test]
fn invalid_year_keeps_the_editor_open_until_a_valid_commit(cx: &mut TestAppContext) {
    let mut screen = grid(cx);
    edit(&mut screen, "year", 0);
    frame(&mut screen, |window, cx| {
        assert_eq!(window.find("grid-editor").value(), Some("2025"));
        window.input("23", cx);
    });
    frame(&mut screen, |window, cx| window.press("enter", cx));
    frame(&mut screen, |window, cx| {
        let editor = window.find("grid-editor");
        assert!(editor.label().unwrap().contains("四位年份"));
        assert_eq!(editor.value(), Some("23"));
        assert_eq!(editor.focused(), Some(true));
        assert_eq!(window.find("grid-status").role(), Some(Role::Alert));
        window.press("secondary-a", cx);
        window.input("1998", cx);
    });
    frame(&mut screen, |window, cx| {
        assert_eq!(window.find("grid-editor").label(), Some("编辑发行年份"));
        assert_eq!(window.find("grid-status").role(), Some(Role::Status));
        window.press("enter", cx);
    });
    frame(&mut screen, |window, _| {
        assert!(window.try_find("grid-editor").is_none());
        assert_eq!(window.find(("year", 0usize)).value(), Some("1998"));
    });
}

fn group_by(screen: &mut VisualTestContext, label: &str) {
    frame(screen, |window, cx| window.click("grid-group", cx));
    frame(screen, |window, cx| {
        let item = window.find_by_label(label);
        window.click(item.path().last().unwrap().clone(), cx);
    });
}

#[gpui_kit::test]
fn editing_a_group_key_moves_the_same_track_and_recounts_both_groups(cx: &mut TestAppContext) {
    let mut screen = grid(cx);
    group_by(&mut screen, "按风格");
    frame(&mut screen, |window, _| {
        let pop = window.find_by_label("流行 (6)");
        let folk = window.find_by_label("民谣 (3)");
        assert_eq!(pop.expanded(), Some(true));
        let track = window.find(("title", 5usize));
        assert!(track.bounds().top() > pop.bounds().top());
        assert!(track.bounds().top() < folk.bounds().top());
    });
    edit(&mut screen, "genre", 5);
    frame(&mut screen, |window, cx| {
        assert_eq!(window.find("grid-editor").value(), Some("流行"));
        window.input("民谣", cx);
    });
    frame(&mut screen, |window, cx| window.press("enter", cx));
    frame(&mut screen, |window, _| {
        assert!(window.try_find("grid-editor").is_none());
        assert!(window.find_by_label("流行 (5)").visible());
        let folk = window.find_by_label("民谣 (4)");
        let track = window.find(("title", 5usize));
        assert_eq!(track.value(), Some("港湾"));
        assert_eq!(window.find(("genre", 5usize)).value(), Some("民谣"));
        assert!(track.bounds().top() > folk.bounds().top());
        assert!(track.bounds().top() < window.find(("title", 7usize)).bounds().top());
        let row = window.find(("row", 8usize));
        assert_eq!(row.selected(), Some(true));
        let text = row.label().unwrap();
        assert!(text.contains("港湾") && text.contains("民谣"), "{text}");
        assert!(
            window
                .find(("row", 0usize))
                .label()
                .unwrap()
                .contains("合计 20:38")
        );
        assert!(
            window
                .find(("row", 6usize))
                .label()
                .unwrap()
                .contains("合计 17:19")
        );
    });
}

#[gpui_kit::test]
fn enter_twice_on_a_header_collapses_and_reopens_the_same_group(cx: &mut TestAppContext) {
    let mut screen = grid(cx);
    group_by(&mut screen, "按风格");
    frame(&mut screen, |window, cx| {
        window.click(("title", 0usize), cx)
    });
    frame(&mut screen, |window, cx| window.press("up", cx));
    for (key, expanded) in [
        ("enter", false),
        ("enter", true),
        ("space", false),
        ("space", true),
        ("left", false),
        ("right", true),
    ] {
        frame(&mut screen, |window, cx| {
            assert_eq!(window.find(("row", 0usize)).selected(), Some(true));
            window.press(key, cx);
        });
        frame(&mut screen, |window, _| {
            assert_eq!(window.find("group-流行").expanded(), Some(expanded));
            assert!(window.try_find("grid-editor").is_none());
        });
    }
}

#[gpui_kit::test]
fn folding_and_filtered_bulk_actions_preserve_the_selected_track(cx: &mut TestAppContext) {
    let mut screen = grid(cx);
    group_by(&mut screen, "按风格");
    frame(&mut screen, |window, cx| {
        assert_eq!(window.find("grid-count").label(), Some("5 组 · 20 首"));
        window.click(("title", 0usize), cx);
    });
    frame(&mut screen, |window, cx| window.click("group-流行", cx));
    frame(&mut screen, |window, cx| {
        assert_eq!(window.find("group-流行").expanded(), Some(false));
        assert!(window.try_find(("title", 0usize)).is_none());
        assert_eq!(window.find(("row", 1usize)).selected(), Some(false));
        window.click("group-流行", cx);
    });
    frame(&mut screen, |window, cx| {
        assert_eq!(window.find(("row", 1usize)).selected(), Some(true));
        window.click("grid-fold-all", cx);
    });
    frame(&mut screen, |window, cx| {
        assert_eq!(window.find("group-爵士").expanded(), Some(false));
        window.click("grid-search", cx);
        window.input("许澄", cx);
    });
    frame(&mut screen, |window, cx| {
        assert_eq!(window.find("grid-count").label(), Some("1 组 · 3 首"));
        assert_eq!(window.find("group-流行").expanded(), Some(false));
        assert!(
            window
                .find(("row", 0usize))
                .label()
                .unwrap()
                .contains("合计 12:11")
        );
        window.click("grid-fold-all", cx);
    });
    frame(&mut screen, |window, cx| {
        assert_eq!(window.find(("row", 1usize)).selected(), Some(true));
        window.within("grid-search").click("clean", cx);
    });
    frame(&mut screen, |window, _| {
        assert_eq!(window.find("group-流行").expanded(), Some(true));
        assert_eq!(window.find("group-民谣").expanded(), Some(false));
        assert_eq!(window.find(("row", 1usize)).selected(), Some(true));
    });
}

#[gpui_kit::test]
fn changing_the_group_column_resets_folds_and_keeps_the_selected_item(cx: &mut TestAppContext) {
    let mut screen = grid(cx);
    frame(&mut screen, |window, cx| {
        window.click(("title", 0usize), cx)
    });
    for (label, count, group) in [
        ("按艺人", "7 组 · 20 首", "许澄"),
        ("按专辑", "7 组 · 20 首", "岛屿来信"),
        ("按发行年份", "5 组 · 20 首", "2025"),
        ("不分组", "共 20 首", ""),
    ] {
        group_by(&mut screen, label);
        frame(&mut screen, |window, cx| {
            assert_eq!(window.find("grid-count").label(), Some(count));
            let row = usize::from(!group.is_empty());
            assert_eq!(window.find(("row", row)).selected(), Some(true));
            assert!(window.find(("row", row)).label().unwrap().contains("潮汐"));
            if group.is_empty() {
                assert!(window.try_find("grid-fold-all").is_none());
                return;
            }
            assert_eq!(window.find(format!("group-{group}")).expanded(), Some(true));
            window.click("grid-fold-all", cx);
        });
    }
}

#[gpui_kit::test]
fn tab_skips_headers_and_folded_groups_after_sorting(cx: &mut TestAppContext) {
    let mut screen = grid(cx);
    group_by(&mut screen, "按风格");
    frame(&mut screen, |window, cx| {
        window.click(("icon-sort", 4usize), cx)
    });
    frame(&mut screen, |window, cx| {
        assert_eq!(window.find(("title", 7usize)).value(), Some("长夜列车"));
        window.click("group-流行", cx);
    });
    edit(&mut screen, "year", 15);
    frame(&mut screen, |window, cx| window.press("tab", cx));
    frame(&mut screen, |window, cx| {
        assert_eq!(window.find("grid-editor").value(), Some("雨停以前"));
        window.press("shift-tab", cx);
    });
    frame(&mut screen, |window, _| {
        assert_eq!(window.find("grid-editor").value(), Some("2024"));
        assert_eq!(window.find(("row", 3usize)).selected(), Some(true));
    });
}

#[gpui_kit::test]
fn equally_named_groups_in_different_columns_have_separate_selection(cx: &mut TestAppContext) {
    let mut screen = grid(cx);
    edit(&mut screen, "album", 0);
    frame(&mut screen, |window, cx| window.input("许澄", cx));
    frame(&mut screen, |window, cx| window.press("enter", cx));
    group_by(&mut screen, "按艺人");
    frame(&mut screen, |window, cx| {
        window.click(("title", 0usize), cx)
    });
    frame(&mut screen, |window, cx| window.press("up", cx));
    frame(&mut screen, |window, _| {
        assert_eq!(window.find(("row", 0usize)).selected(), Some(true));
        assert!(window.find_by_label("许澄 (3)").visible());
    });
    group_by(&mut screen, "按专辑");
    frame(&mut screen, |window, _| {
        assert!(window.find_by_label("许澄 (1)").visible());
        assert_eq!(window.find(("row", 0usize)).selected(), Some(false));
    });
}

#[gpui_kit::test]
fn clicking_another_row_saves_valid_drafts_and_reports_discarded_invalid_drafts(
    cx: &mut TestAppContext,
) {
    let mut screen = grid(cx);
    for (draft, expected, role) in [("23", "2025", Role::Alert), ("1999", "1999", Role::Status)] {
        edit(&mut screen, "year", 0);
        frame(&mut screen, |window, cx| window.input(draft, cx));
        frame(&mut screen, |window, cx| {
            window.click(("artist", 1usize), cx)
        });
        frame(&mut screen, |window, _| {
            assert!(window.try_find("grid-editor").is_none());
            assert_eq!(window.find(("year", 0usize)).value(), Some(expected));
            assert_eq!(window.find(("row", 1usize)).selected(), Some(true));
            let status = window.find("grid-status");
            assert_eq!(status.role(), Some(role));
            if role == Role::Alert {
                assert!(status.label().unwrap().contains("未保存"));
            }
        });
    }
}

#[gpui_kit::test]
fn tab_reveals_the_next_editor_across_rows_in_a_short_window(cx: &mut TestAppContext) {
    use gpui_kit::ScrollDelta;
    let handle = open_page(cx, Page::DataGrid, 760., 520.);
    let mut screen = VisualTestContext::from_window(handle.into(), cx);
    screen.update(|window, _| window.activate_window());
    frame(&mut screen, |window, cx| {
        window.scroll(
            ("row", 1usize),
            ScrollDelta::Pixels(point(px(-900.), px(0.))),
            cx,
        );
    });
    edit(&mut screen, "year", 5);
    frame(&mut screen, |window, cx| {
        assert_eq!(window.find("grid-editor").label(), Some("编辑发行年份"));
        window.press("tab", cx);
    });
    frame(&mut screen, |window, _| {
        let editor = window.find("grid-editor");
        assert_eq!(editor.value(), Some("流明"));
        assert!(editor.bounds().bottom() <= window.find("table").bounds().bottom());
    });
}

#[gpui_kit::test]
fn arrow_keys_change_the_active_field_but_leave_text_navigation_to_the_input(
    cx: &mut TestAppContext,
) {
    let mut screen = grid(cx);
    frame(&mut screen, |window, cx| {
        window.click(("title", 0usize), cx)
    });
    frame(&mut screen, |window, cx| window.press("right", cx));
    frame(&mut screen, |window, cx| window.press("enter", cx));
    frame(&mut screen, |window, cx| {
        assert_eq!(window.find("grid-editor").label(), Some("编辑艺人"));
        window.press("right", cx);
        window.input("乐队", cx);
    });
    frame(&mut screen, |window, cx| window.press("enter", cx));
    frame(&mut screen, |window, cx| {
        assert_eq!(window.find(("artist", 0usize)).value(), Some("许澄乐队"));
        window.press("left", cx);
    });
    frame(&mut screen, |window, cx| window.click("grid-edit", cx));
    frame(&mut screen, |window, _| {
        assert_eq!(window.find("grid-editor").label(), Some("编辑曲名"));
    });
}

#[gpui_kit::test]
fn grid_steps_year_by_keyboard_and_pointer_without_ending_the_session(cx: &mut TestAppContext) {
    let mut screen = grid(cx);
    edit(&mut screen, "year", 0);
    frame(&mut screen, |window, cx| window.press("up", cx));
    frame(&mut screen, |window, cx| {
        assert_eq!(window.find("grid-editor").value(), Some("2026"));
        window.click("decrement", cx);
    });
    frame(&mut screen, |window, cx| {
        assert_eq!(window.find("grid-editor").value(), Some("2025"));
        window.press("down", cx);
        window.press("enter", cx);
    });
    frame(&mut screen, |window, _| {
        assert_eq!(window.find(("year", 0usize)).value(), Some("2024"));
        assert_eq!(window.find(("row", 0usize)).selected(), Some(true));
    });
}

#[gpui_kit::test]
fn row_checkbox_click_keeps_the_grid_keyboard_target(cx: &mut TestAppContext) {
    let mut screen = grid(cx);
    frame(&mut screen, |w, cx| w.click(("grid-mark", 3usize), cx));
    frame(&mut screen, |w, _| {
        assert_eq!(w.find("table").focused(), Some(true));
        assert_eq!(w.find(("grid-mark", 3usize)).checked(), Some(true));
    });
    frame(&mut screen, |w, cx| w.click(("title", 0usize), cx));
    frame(&mut screen, |w, cx| w.click(("grid-mark", 2usize), cx));
    frame(&mut screen, |w, cx| {
        assert_eq!(w.find("table").focused(), Some(true));
        assert_eq!(w.find(("row", 0usize)).selected(), Some(true));
        w.press("down", cx);
    });
    frame(&mut screen, |w, cx| {
        assert_eq!(w.find(("row", 1usize)).selected(), Some(true));
        w.press("space", cx);
    });
    frame(&mut screen, |w, cx| {
        assert_eq!(w.find(("grid-mark", 1usize)).checked(), Some(true));
        assert_eq!(w.find(("grid-mark", 2usize)).checked(), Some(true));
        w.press("right", cx);
        w.press("f2", cx);
    });
    frame(&mut screen, |w, _| {
        assert_eq!(w.find("grid-editor").label(), Some("编辑艺人"));
    });
}

#[gpui_kit::test]
fn group_header_click_returns_navigation_to_the_grid(cx: &mut TestAppContext) {
    let mut screen = grid(cx);
    group_by(&mut screen, "按风格");
    frame(&mut screen, |w, cx| w.click(("title", 0usize), cx));
    frame(&mut screen, |w, cx| w.press("up", cx));
    frame(&mut screen, |w, cx| w.click("group-流行", cx));
    frame(&mut screen, |w, cx| {
        assert_eq!(w.find("group-流行").expanded(), Some(false));
        assert_eq!(w.find("table").focused(), Some(true));
        w.press("right", cx);
    });
    frame(&mut screen, |w, _| {
        assert_eq!(w.find("group-流行").expanded(), Some(true))
    });
}

#[gpui_kit::test]
fn first_keyboard_mark_reveals_the_track_after_scrolling(cx: &mut TestAppContext) {
    use gpui_kit::ScrollDelta;
    let mut screen = grid(cx);
    frame(&mut screen, |w, cx| {
        w.scroll(
            ("row", 2usize),
            ScrollDelta::Pixels(point(px(0.), px(-480.))),
            cx,
        );
        for _ in 0..48 {
            if w.find("table").focused() == Some(true) {
                break;
            }
            w.focus_next(cx);
            w.render_frame(cx);
        }
        assert_eq!(w.find("table").focused(), Some(true));
        assert!(!w.try_find(("row", 0usize)).is_some_and(|r| r.visible()));
        w.press("space", cx);
    });
    frame(&mut screen, |w, _| {
        assert!(w.find(("row", 0usize)).visible());
        assert_eq!(w.find(("grid-mark", 0usize)).checked(), Some(true));
    });
}

#[gpui_kit::test]
fn grid_space_cycles_the_selected_track_without_opening_an_editor(cx: &mut TestAppContext) {
    let mut screen = grid(cx);
    frame(&mut screen, |w, cx| {
        w.click("grid-tristate", cx);
        w.click(("title", 1usize), cx);
    });
    for (checked, mixed) in [(true, false), (false, true), (false, false)] {
        frame(&mut screen, |w, cx| w.press("space", cx));
        frame(&mut screen, |w, _| {
            let mark = w.find(("grid-mark", 1usize));
            assert_eq!(mark.checked(), Some(checked));
            assert_eq!(mark.indeterminate(), Some(mixed));
            assert_eq!(w.find(("row", 1usize)).selected(), Some(true));
            assert_eq!(w.find(("grid-mark", 0usize)).checked(), Some(false));
        });
    }
}

#[gpui_kit::test]
fn grid_fixed_columns_leave_room_for_the_album_at_minimum_width(cx: &mut TestAppContext) {
    let handle = open_page(cx, Page::DataGrid, 760., 520.);
    let mut screen = VisualTestContext::from_window(handle.into(), cx);
    frame(&mut screen, |w, _| {
        let album = w.find(("album", 0usize)).bounds();
        let mark = w.find(("grid-mark", 0usize)).bounds();
        assert!(mark.left() - album.left() >= px(128.));
        assert!(w.find(("row", 5usize)).bounds().bottom() <= w.find("table").bounds().bottom());
    });
}

#[gpui_kit::test]
fn grid_checked_tracks_follow_sort_filter_and_bulk_selection(cx: &mut TestAppContext) {
    let mut screen = grid(cx);
    frame(&mut screen, |window, cx| {
        window.click(("grid-mark", 0usize), cx);
    });
    frame(&mut screen, |window, cx| {
        assert_eq!(window.find("grid-mark-all").indeterminate(), Some(true));
        assert_eq!(window.find(("row", 0usize)).selected(), Some(false));
        window.click(("icon-sort", 4usize), cx);
    });
    frame(&mut screen, |window, cx| {
        assert_eq!(window.find(("grid-mark", 0usize)).checked(), Some(true));
        window.click("grid-tristate", cx);
        window.click(("grid-mark", 0usize), cx);
    });
    frame(&mut screen, |window, cx| {
        assert_eq!(
            window.find(("grid-mark", 0usize)).indeterminate(),
            Some(true)
        );
        window.click("grid-search", cx);
        window.input("港湾", cx);
    });
    frame(&mut screen, |window, cx| {
        assert_eq!(window.find("grid-mark-all").indeterminate(), Some(false));
        window.click("grid-mark-all", cx);
    });
    frame(&mut screen, |window, cx| {
        assert_eq!(window.find(("grid-mark", 5usize)).checked(), Some(true));
        window.within("grid-search").click("clean", cx);
    });
    frame(&mut screen, |window, cx| {
        assert_eq!(
            window.find(("grid-mark", 0usize)).indeterminate(),
            Some(true)
        );
        window.click("grid-tristate", cx);
    });
    frame(&mut screen, |window, _| {
        assert_eq!(window.find(("grid-mark", 0usize)).checked(), Some(false));
        assert_eq!(
            window.find(("grid-mark", 0usize)).indeterminate(),
            Some(false)
        );
        assert_eq!(window.find("grid-mark-all").indeterminate(), Some(true));
    });
}

#[gpui_kit::test]
fn grid_adds_and_edits_a_track_with_groups_and_no_search_results(cx: &mut TestAppContext) {
    let mut screen = grid(cx);
    group_by(&mut screen, "按风格");
    frame(&mut screen, |window, cx| window.click("grid-fold-all", cx));
    frame(&mut screen, |window, cx| {
        window.click("grid-search", cx);
        window.input("没有这样的歌曲", cx);
    });
    frame(&mut screen, |window, cx| {
        assert!(window.find("grid-empty").visible());
        window.click("grid-add", cx);
    });
    frame(&mut screen, |window, cx| {
        assert_eq!(window.find("grid-search").value(), Some(""));
        assert_eq!(window.find("grid-count").label(), Some("5 组 · 21 首"));
        assert_eq!(window.find("grid-editor").value(), Some("新曲目 21"));
        window.input("蓝色港口", cx);
    });
    frame(&mut screen, |window, cx| window.press("enter", cx));
    frame(&mut screen, |window, _| {
        assert_eq!(window.find(("title", 20usize)).value(), Some("蓝色港口"));
        assert_eq!(window.find("group-流行").expanded(), Some(true));
        assert_eq!(window.find("group-民谣").expanded(), Some(false));
    });
}

#[gpui_kit::test]
fn add_while_editing_opens_the_new_title_without_losing_the_previous_draft(
    cx: &mut TestAppContext,
) {
    let mut screen = grid(cx);
    edit(&mut screen, "title", 0);
    frame(&mut screen, |window, cx| window.input("黄昏", cx));
    frame(&mut screen, |window, cx| window.click("grid-add", cx));
    frame(&mut screen, |window, cx| {
        assert_eq!(window.find("grid-editor").value(), Some("新曲目 21"));
        window.press("enter", cx);
    });
    frame(&mut screen, |window, cx| {
        window.click("grid-search", cx);
        window.input("黄昏", cx);
    });
    frame(&mut screen, |window, _| {
        assert_eq!(window.find(("title", 0usize)).value(), Some("黄昏"));
    });
}

#[gpui_kit::test]
fn adding_with_an_invalid_draft_keeps_the_draft_for_correction(cx: &mut TestAppContext) {
    let mut screen = grid(cx);
    edit(&mut screen, "year", 0);
    frame(&mut screen, |window, cx| window.input("42", cx));
    frame(&mut screen, |window, cx| window.click("grid-add", cx));
    frame(&mut screen, |window, _| {
        assert_eq!(window.find("grid-count").label(), Some("共 20 首"));
        assert_eq!(window.find("grid-status").role(), Some(Role::Alert));
        assert_eq!(window.find("grid-editor").value(), Some("42"));
    });
}

#[gpui_kit::test]
fn folding_finishes_the_draft_and_does_not_reopen_a_hidden_record(cx: &mut TestAppContext) {
    let mut screen = grid(cx);
    group_by(&mut screen, "按风格");
    for (trigger, column, draft, display, status) in [
        ("grid-fold-all", "title", "向海", "向海", Role::Status),
        ("group-流行", "title", "风笛", "风笛", Role::Status),
        ("grid-fold-all", "year", "24", "2025", Role::Alert),
        ("group-流行", "year", "9", "2025", Role::Alert),
    ] {
        edit(&mut screen, column, 0);
        frame(&mut screen, |window, cx| window.input(draft, cx));
        frame(&mut screen, |window, cx| window.click(trigger, cx));
        frame(&mut screen, |window, _| {
            assert!(window.try_find("grid-editor").is_none());
            assert_eq!(window.find("group-流行").expanded(), Some(false));
            assert_eq!(
                window.find("group-民谣").expanded(),
                Some(trigger != "grid-fold-all")
            );
            assert!(window.try_find(("title", 0usize)).is_none());
            assert_eq!(window.find("grid-status").role(), Some(status));
            assert!(
                !window
                    .find("grid-status")
                    .label()
                    .unwrap()
                    .contains("Enter 保存")
            );
        });
        frame(&mut screen, |window, cx| window.click(trigger, cx));
        frame(&mut screen, |window, _| {
            assert_eq!(window.find((column, 0usize)).value(), Some(display));
            assert_eq!(window.find(("row", 1usize)).selected(), Some(true));
        });
    }
}

#[gpui_kit::test]
fn bulk_fold_applies_to_new_group_keys_and_explicit_commit_reveals_the_destination(
    cx: &mut TestAppContext,
) {
    let mut screen = grid(cx);
    group_by(&mut screen, "按风格");
    edit(&mut screen, "genre", 0);
    frame(&mut screen, |window, cx| window.input("室内乐", cx));
    frame(&mut screen, |window, cx| window.click("grid-fold-all", cx));
    frame(&mut screen, |window, cx| {
        assert_eq!(window.find("grid-count").label(), Some("6 组 · 20 首"));
        assert_eq!(window.find("group-室内乐").expanded(), Some(false));
        assert_eq!(window.find("group-流行").expanded(), Some(false));
        assert!(window.try_find("grid-editor").is_none());
        window.click("group-室内乐", cx);
    });
    edit(&mut screen, "genre", 0);
    frame(&mut screen, |window, cx| window.input("流行", cx));
    frame(&mut screen, |window, cx| window.press("enter", cx));
    frame(&mut screen, |window, _| {
        assert_eq!(window.find("group-流行").expanded(), Some(true));
        assert_eq!(window.find("group-民谣").expanded(), Some(false));
        assert_eq!(window.find(("genre", 0usize)).value(), Some("流行"));
    });
}

#[gpui_kit::test]
fn switching_group_columns_finishes_valid_or_invalid_edits(cx: &mut TestAppContext) {
    let mut screen = grid(cx);
    group_by(&mut screen, "按风格");
    edit(&mut screen, "title", 0);
    frame(&mut screen, |window, cx| window.input("云间", cx));
    group_by(&mut screen, "按艺人");
    frame(&mut screen, |window, _| {
        assert!(window.try_find("grid-editor").is_none());
        assert_eq!(window.find(("title", 0usize)).value(), Some("云间"));
    });
    edit(&mut screen, "year", 0);
    frame(&mut screen, |window, cx| window.input("33", cx));
    group_by(&mut screen, "按专辑");
    frame(&mut screen, |window, _| {
        assert!(window.try_find("grid-editor").is_none());
        assert_eq!(window.find(("year", 0usize)).value(), Some("2025"));
        assert_eq!(window.find("grid-status").role(), Some(Role::Alert));
    });
}
