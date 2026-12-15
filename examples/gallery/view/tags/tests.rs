use crate::view::test_support::{click_page, with_gallery};
use gpui_kit::test::TestWindowExt as _;
use gpui_kit::{Role, TestAppContext, px};

#[gpui_kit::test]
fn tag_removal_restoration_and_selection_are_independent(cx: &mut TestAppContext) {
    with_gallery(cx, 1280., 820., |window, cx| {
        click_page(window, "Tag", cx);
        let first = ("tag-close", 0usize);
        let other = ("tag-close", 1usize);
        let filter = ("tag-filter", 1usize);
        assert_eq!(window.find(first).label(), Some("移除 Rust"));
        assert_eq!(window.find(filter).role(), Some(Role::CheckBox));
        assert_eq!(window.find(filter).checked(), Some(false));
        assert_eq!(window.find("tag-restore").disabled(), Some(true));
        window.click(filter, cx);
        window.click(first, cx);
        assert!(window.try_find(first).is_none());
        assert!(window.find(other).visible());
        window.click("toggle-mode", cx);
        click_page(window, "Button", cx);
        click_page(window, "Tag", cx);
        assert!(window.try_find(first).is_none());
        assert_eq!(window.find(filter).checked(), Some(true));
        window.click("tag-restore", cx);
        assert!(window.find(first).visible());
        assert_eq!(window.find(filter).checked(), Some(true));
        window.click(filter, cx);
        assert_eq!(window.find(filter).checked(), Some(false));
    });
}

#[gpui_kit::test]
fn tag_overflow_expands_and_collapses_in_a_narrow_window(cx: &mut TestAppContext) {
    with_gallery(cx, 760., 820., |window, cx| {
        click_page(window, "Tag", cx);
        let end = ("tag-close", 5usize);
        assert!(window.try_find(end).is_none());
        window.click("tag-expand", cx);
        assert!(window.find(end).visible());
        assert!(window.find(end).bounds().right() < px(760.));
        window.click("tag-expand", cx);
        assert!(window.try_find(end).is_none());
    });
}

#[gpui_kit::test]
fn removing_all_tags_pulls_in_hidden_items_and_can_be_reset(cx: &mut TestAppContext) {
    with_gallery(cx, 1280., 820., |window, cx| {
        click_page(window, "Tag", cx);
        for index in 0..6usize {
            let id = ("tag-close", index);
            assert!(window.find(id).visible());
            window.click(id, cx);
            assert!(window.try_find(id).is_none());
        }
        assert!(window.try_find("tag-expand").is_none());
        window.click("tag-restore", cx);
        assert!(window.find(("tag-close", 0usize)).visible());
        assert!(window.find("tag-expand").visible());
    });
}
