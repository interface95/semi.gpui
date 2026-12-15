use crate::view::{
    Page,
    test_support::{open_page, with_page},
};
use gpui_kit::component::WindowExt as _;
use gpui_kit::test::TestWindowExt as _;
use gpui_kit::{AppContext as _, TestAppContext, px};

#[gpui_kit::test]
fn dialog_editing_commits_only_an_explicit_valid_name(cx: &mut TestAppContext) {
    let handle = open_page(cx, Page::Dialog, 760., 520.);
    let edit = |cx: &mut TestAppContext, draft: &str, save: bool| {
        cx.update_window(handle.into(), |_, window, cx| {
            window.render_frame(cx);
            window.click("dialog-edit", cx);
            window.render_frame(cx);
        })
        .unwrap();
        cx.run_until_parked();
        cx.update_window(handle.into(), |_, window, cx| {
            window.render_frame(cx);
            assert_eq!(window.find("dialog-name").focused(), Some(true));
            assert_eq!(window.find("dialog-name").value(), Some("Semi Design"));
            window.input(draft, cx);
            if save {
                window.click("modal-confirm", cx);
            } else {
                window.click("modal-cancel", cx);
            }
        })
        .unwrap();
        cx.run_until_parked();
    };
    edit(cx, "不保存", false);
    edit(cx, "   ", true);
    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);
        assert!(window.has_active_dialog(cx));
        window.press("escape", cx);
    })
    .unwrap();
    cx.run_until_parked();
    edit(cx, "  新项目  ", true);
    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);
        assert!(!window.has_active_dialog(cx));
        window.click("toggle-mode", cx);
        window.click("dialog-edit", cx);
        assert_eq!(window.find("dialog-name").value(), Some("新项目"));
    })
    .unwrap();
}

#[gpui_kit::test]
fn drawer_edits_are_discarded_on_escape_and_retained_on_save(cx: &mut TestAppContext) {
    with_page(cx, Page::Drawer, 760., 520., |window, cx| {
        for id in ["drawer-left", "drawer-right", "drawer-top", "drawer-bottom"] {
            assert!(window.find(id).bounds().right() < px(760.));
        }
        window.click("drawer-right", cx);
        assert_eq!(window.find("drawer-sync").checked(), Some(true));
        window.click("drawer-sync", cx);
        assert_eq!(window.find("drawer-sync").checked(), Some(false));
        window.press("escape", cx);
        assert!(!window.has_active_sheet(cx));
        window.click("drawer-left", cx);
        assert_eq!(window.find("drawer-sync").checked(), Some(true));
        window.click("drawer-sync", cx);
        window.click("drawer-apply", cx);
        assert!(!window.has_active_sheet(cx));
        window.click("toggle-mode", cx);
        window.click("drawer-bottom", cx);
        assert_eq!(window.find("drawer-sync").checked(), Some(false));
        window.click("drawer-cancel", cx);
        assert!(!window.has_active_sheet(cx));
    });
}

#[gpui_kit::test]
fn dialog_sizes_copy_current_name_and_obey_mask_setting(cx: &mut TestAppContext) {
    use gpui_kit::point;
    with_page(cx, Page::Dialog, 1280., 820., |window, cx| {
        for (index, width) in [448., 684., 920.].into_iter().enumerate() {
            window.click(("open-dialog", index), cx);
            assert_eq!(window.find("surface").bounds().size.width, px(width));
            window.click_at("dialog", point(px(32.), px(160.)), cx);
            assert!(!window.has_active_dialog(cx));
        }
        window.click("dialog-backdrop", cx);
        window.click(("open-dialog", 0usize), cx);
        window.click_at("dialog", point(px(32.), px(160.)), cx);
        assert!(window.has_active_dialog(cx));
        window.click("modal-confirm", cx);
        assert_eq!(
            cx.read_from_clipboard()
                .and_then(|item| item.text())
                .as_deref(),
            Some("Semi Design")
        );
    });
}

#[gpui_kit::test]
fn danger_dialog_cancel_and_confirmation(cx: &mut TestAppContext) {
    let handle = open_page(cx, Page::Dialog, 760., 520.);
    for button in ["modal-cancel", "modal-confirm"] {
        cx.update_window(handle.into(), |_, window, cx| {
            window.render_frame(cx);
            window.click("dialog-remove", cx);
            assert_eq!(window.find("modal-confirm").label(), Some("移除"));
            window.click(button, cx);
        })
        .unwrap();
        cx.run_until_parked();
    }
    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);
        window.click("dialog-restore", cx);
        assert!(window.find("dialog-remove").visible());
    })
    .unwrap();
}

#[gpui_kit::test]
fn dialog_saving_on_enter_keeps_name_after_reopening(cx: &mut TestAppContext) {
    let handle = open_page(cx, Page::Dialog, 760., 520.);
    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);
        window.click("dialog-edit", cx);
    })
    .unwrap();
    cx.run_until_parked();
    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);
        window.input("测试项目", cx);
        window.press("enter", cx);
    })
    .unwrap();
    cx.run_until_parked();
    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);
        assert!(!window.has_active_dialog(cx));
        window.click("dialog-edit", cx);
        assert_eq!(window.find("dialog-name").value(), Some("测试项目"));
    })
    .unwrap();
}

#[gpui_kit::test]
fn drawer_overlay_and_compact_sizes(cx: &mut TestAppContext) {
    with_page(cx, Page::Drawer, 760., 520., |window, cx| {
        window.click("drawer-backdrop", cx);
        assert_eq!(window.find("drawer-backdrop").checked(), Some(false));
        window.click("drawer-overlay", cx);
        assert_eq!(window.find("drawer-backdrop").disabled(), Some(true));
        window.click(("drawer-size", 2usize), cx);
        assert_eq!(window.find("sheet-content").bounds().size.width, px(736.));
        window.click("close", cx);
        assert!(!window.has_active_sheet(cx));
        window.click("drawer-top", cx);
        assert_eq!(window.find("sheet-content").bounds().size.height, px(300.));
    });
}

#[gpui_kit::test]
fn global_search_does_not_steal_focus_from_dialogs_or_drawers(cx: &mut TestAppContext) {
    for (page, trigger) in [
        (Page::Dialog, "dialog-edit"),
        (Page::Drawer, "drawer-right"),
    ] {
        let handle = open_page(cx, page, 1080., 780.);
        cx.update_window(handle.into(), |_, window, cx| {
            window.render_frame(cx);
            window.click(trigger, cx);
        })
        .unwrap();
        cx.run_until_parked();
        cx.update_window(handle.into(), |_, window, cx| {
            window.render_frame(cx);
            assert!(window.has_active_dialog(cx) || window.has_active_sheet(cx));
            window.press("secondary-k", cx);
            assert_ne!(
                window.find("menu-search").focused(),
                Some(true),
                "{trigger}"
            );
            if page == Page::Dialog {
                assert_eq!(window.find("dialog-name").focused(), Some(true));
            }
            window.press("escape", cx);
            assert!(!window.has_active_dialog(cx) && !window.has_active_sheet(cx));
            window.press("secondary-k", cx);
            assert_eq!(window.find("menu-search").focused(), Some(true));
        })
        .unwrap();
    }
}
