use crate::view::test_support::{open_gallery, with_gallery};
use gpui_kit::test::TestWindowExt as _;
use gpui_kit::{Role, TestAppContext, VisualTestContext, px};

#[gpui_kit::test]
fn radio_hover_highlights_only_the_target_indicator(cx: &mut TestAppContext) {
    use gpui_kit::component::ActiveTheme as _;
    with_gallery(cx, 1280., 820., |w, cx| {
        w.click("RadioButton", cx);
        for target in ["小", "中"] {
            w.hover(target, cx);
            let row = w.find(target).bounds().scale(w.scale_factor());
            let mark = px(16.).scale(w.scale_factor());
            assert!(
                w.painted_quads().iter().any(|q| {
                    q.bounds.left() == row.left()
                        && q.bounds.size.width == mark
                        && q.bounds.center().y == row.center().y
                        && q.border_color == cx.theme().primary_hover
                }),
                "{target} 悬停时应改变标记描边"
            );
        }
    });
}

#[gpui_kit::test]
fn selecting_every_platform_excludes_disabled_cards_and_tracks_mixed_state(
    cx: &mut TestAppContext,
) {
    with_gallery(cx, 1280., 820., |window, cx| {
        window.click("CheckBox", cx);
        for state in [Some(false), Some(true), None] {
            window.click("choice-three-state", cx);
            let tri = window.find("choice-three-state");
            assert_eq!(tri.indeterminate(), Some(state.is_none()));
            if let Some(checked) = state {
                assert_eq!(tri.checked(), Some(checked));
            }
        }
        assert_eq!(window.find("all-platforms").indeterminate(), Some(true));
        assert_eq!(window.find(("platform", 1usize)).disabled(), Some(true));
        assert_eq!(window.find(("platform", 1usize)).checked(), Some(false));

        window.click("all-platforms", cx);
        assert_eq!(window.find("all-platforms").checked(), Some(true));
        for index in 0..6usize {
            let item = window.find(("platform", index));
            assert_eq!(item.role(), Some(Role::CheckBox));
            assert_eq!(item.checked(), Some(index != 1));
        }
        window.click(("platform", 0usize), cx);
        assert_eq!(window.find("all-platforms").indeterminate(), Some(true));
        window.click("all-platforms", cx);
        window.click("all-platforms", cx);
        assert_eq!(window.find("all-platforms").checked(), Some(false));
        assert_eq!(window.find(("platform", 2usize)).checked(), Some(false));

        let pure = ("format", 1usize);
        assert_eq!(window.find(pure).checked(), Some(false));
        window.click(pure, cx);
        window.click("toggle-mode", cx);
        assert_eq!(window.find(pure).checked(), Some(true));
        assert_eq!(window.find("all-platforms").checked(), Some(false));
    });
}

#[gpui_kit::test]
fn screen_readers_can_distinguish_the_radio_groups(cx: &mut TestAppContext) {
    let handle = open_gallery(cx, 1280., 820.);
    let mut screen = VisualTestContext::from_window(handle.into(), cx);
    screen.simulate_accessibility_activation();
    screen.update(|window, cx| {
        window.render_frame(cx);
        window.click("RadioButton", cx);
        window.render_frame(cx);
        let tree = window.debug_a11y_tree_json().unwrap();
        for label in [
            "界面框架",
            "版本",
            "统计周期 · 默认",
            "统计周期 · 默认（禁用）",
        ] {
            assert!(tree.contains(&format!("\"{label}\"")), "{label}");
        }
    });
}

#[gpui_kit::test]
fn radio_groups_are_independent_and_keep_keyboard_navigation(cx: &mut TestAppContext) {
    with_gallery(cx, 1280., 820., |window, cx| {
        window.click("RadioButton", cx);
        window.click("小", cx);
        assert_eq!(window.find("小").checked(), Some(true));
        assert_eq!(window.find("中").checked(), Some(false));
        let first = ("period", 0usize);
        let middle = ("period", 1usize);
        assert_eq!(window.find(first).role(), Some(Role::RadioButton));
        window.click(first, cx);
        assert_eq!(window.find(first).selected(), Some(true));
        assert_eq!(
            window.find(("period-disabled", 1usize)).selected(),
            Some(true)
        );
        window.press("right", cx);
        assert_eq!(window.find(middle).selected(), Some(true));
        assert_eq!(window.find(first).selected(), Some(false));
        assert_eq!(
            window.find(("period-disabled", 0usize)).disabled(),
            Some(true)
        );
        window.click(("framework", 1usize), cx);
        assert_eq!(window.find(("framework", 0usize)).checked(), Some(false));
        assert_eq!(window.find(("framework", 1usize)).checked(), Some(true));
        window.click(("edition", 1usize), cx);
        assert_eq!(window.find(("edition", 1usize)).checked(), Some(true));
        window.click("toggle-mode", cx);
        assert_eq!(window.find(("framework", 1usize)).checked(), Some(true));
        assert_eq!(window.find(middle).selected(), Some(true));
    });
}

#[gpui_kit::test]
fn choice_rows_wrap_in_the_smallest_window(cx: &mut TestAppContext) {
    with_gallery(cx, 760., 520., |window, cx| {
        window.click("RadioButton", cx);
        for id in ["period-small", "period", "period-large"] {
            let last = window.find((id, 2usize));
            assert!(last.bounds().right() < px(760.));
        }

        window.click("CheckBox", cx);
        let first = window.find(("platform", 0usize)).bounds();
        let last = window.find(("platform", 5usize)).bounds();
        assert!(last.top() > first.top());
        assert!(last.right() < px(760.));
    });
}
