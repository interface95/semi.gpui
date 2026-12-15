use crate::view::{Page, test_support::open_page};
use gpui_kit::test::{TestQueryExt as _, TestWindowExt as _};
use gpui_kit::{AppContext as _, TestAppContext};
use std::path::Path;

#[gpui_kit::test]
fn chooser_browses_subdirs_and_removes_selected_files_across_folders(cx: &mut TestAppContext) {
    let handle = open_page(cx, Page::ManagedFileChooser, 760., 520.);
    cx.run_until_parked();
    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);
        assert_eq!(window.find("folder-back").disabled(), Some(true));
        let file = window
            .find_by_label("semi.json")
            .path()
            .last()
            .unwrap()
            .clone();
        window.click(file, cx);
        let folder = window.find_by_label("one").path().last().unwrap().clone();
        window.click(folder, cx);
    })
    .unwrap();
    cx.run_until_parked();
    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);
        assert_ne!(window.find("folder-back").disabled(), Some(true));
        let file = window.find_by_label("one.json");
        assert!(file.visible());
        window.click(file.path().last().unwrap().clone(), cx);
        assert!(window.find("file-result").label().unwrap().contains("2 项"));
        window.click(("remove-file", 0usize), cx);
        window.click("folder-back", cx);
    })
    .unwrap();
    cx.run_until_parked();
    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);
        window.click("choose-files", cx);
        assert!(
            window
                .find("file-result")
                .label()
                .unwrap()
                .contains("one.json")
        );
        assert!(
            !window
                .find("file-result")
                .label()
                .unwrap()
                .contains("semi.json")
        );
    })
    .unwrap();
}

#[gpui_kit::test]
fn chooser_handles_cancel_failure_and_success_without_reading_contents(cx: &mut TestAppContext) {
    let handle = open_page(cx, Page::ManagedFileChooser, 1000., 780.);
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("themes");
    cx.run_until_parked();
    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);
        let file = window
            .find_by_label("semi.json")
            .path()
            .last()
            .unwrap()
            .clone();
        window.click(file, cx);
        window.click("choose-folder", cx);
    })
    .unwrap();
    assert!(cx.did_prompt_for_paths());
    cx.simulate_path_prompt_response(|options| {
        assert!(options.directories && !options.files && !options.multiple);
        None
    });
    cx.run_until_parked();
    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);
        assert_ne!(window.find("choose-files").disabled(), Some(true));
        window.click("choose-folder", cx);
    })
    .unwrap();
    cx.simulate_path_prompt_response(|_| Some(vec![root.join("not-a-folder")]));
    cx.run_until_parked();
    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);
        assert!(window.find("chooser-error").visible());
        assert!(
            window
                .find("file-result")
                .label()
                .unwrap()
                .contains("semi.json")
        );
        window.click("choose-folder", cx);
    })
    .unwrap();
    cx.simulate_path_prompt_response(|_| Some(vec![root.join("one")]));
    cx.run_until_parked();
    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);
        assert!(window.try_find("chooser-error").is_none());
        assert_eq!(window.find("folder-back").disabled(), Some(true));
        assert!(window.find_by_label("one.json").visible());
        assert_eq!(window.find("choose-files").disabled(), Some(true));
    })
    .unwrap();
}

#[test]
fn gallery_only_preloads_themes_from_the_checkout_root() {
    let checkout = Path::new(env!("CARGO_MANIFEST_DIR"));
    assert_eq!(super::demo_folder(checkout), Some(checkout.join("themes")));
    assert!(super::demo_folder(&checkout.join("examples")).is_none());
    assert!(super::demo_folder(&checkout.join("not-the-checkout")).is_none());
}
