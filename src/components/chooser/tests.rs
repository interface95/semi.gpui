use super::{display_name, scan};
use std::path::Path;

#[test]
fn listings_keep_directories_first_and_clean_control_characters() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("themes");
    let entries = scan(&root).unwrap();
    assert!(entries[0].directory);
    assert!(
        entries
            .iter()
            .take_while(|entry| entry.directory)
            .any(|entry| display_name(&entry.path) == "one")
    );
    assert!(
        entries
            .iter()
            .any(|entry| !entry.directory && display_name(&entry.path) == "semi.json")
    );
    assert_eq!(display_name(Path::new("ok\nfile")), "ok file");
}

use super::{FileChooserEvent, ManagedFileChooser};
use gpui_kit::test::{TestQueryExt as _, TestWindowExt as _};
use gpui_kit::{AppContext as _, TestAppContext, base, px, size};
use std::{cell::RefCell, rc::Rc};

#[gpui_kit::test]
fn public_chooser_reports_current_paths_and_preserves_them_after_a_failed_prompt(
    cx: &mut TestAppContext,
) {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("themes");
    let events = Rc::new(RefCell::new(Vec::new()));
    let chooser = cx.update(|cx| {
        gpui_kit::init(cx);
        crate::init(cx);
        cx.set_reduce_motion(true);
        cx.new(|_| ManagedFileChooser::default())
    });
    let _events = cx.update(|cx| {
        let events = events.clone();
        cx.subscribe(&chooser, move |_, event: &FileChooserEvent, _| {
            events.borrow_mut().push(event.clone())
        })
    });
    let handle = cx.open_window(size(px(600.), px(500.)), |window, cx| {
        base::Root::new(chooser.clone(), window, cx)
    });
    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);
        assert!(chooser.read(cx).directory().is_none());
        window.click("choose-folder", cx);
    })
    .unwrap();
    cx.simulate_path_prompt_response(|_| Some(vec![dir.clone()]));
    cx.run_until_parked();
    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);
        assert_eq!(chooser.read(cx).directory(), Some(dir.as_path()));
        let file = window
            .find_by_label("semi.json")
            .path()
            .last()
            .unwrap()
            .clone();
        window.click(file.clone(), cx);
        window.click(file.clone(), cx);
        assert!(chooser.read(cx).selected().is_empty());
        window.click(file, cx);
        window.click("choose-files", cx);
        window.click("choose-folder", cx);
    })
    .unwrap();
    cx.simulate_path_prompt_response(|_| Some(vec![dir.join("absent")]));
    cx.run_until_parked();
    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);
        assert!(window.find("chooser-error").visible());
        assert_eq!(chooser.read(cx).selected(), &[dir.join("semi.json")]);
        let folder = window.find_by_label("one").path().last().unwrap().clone();
        window.click(folder, cx);
    })
    .unwrap();
    cx.run_until_parked();
    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);
        assert!(window.find_by_label("one.json").visible());
        window.click(("remove-file", 0usize), cx);
        window.click("folder-back", cx);
    })
    .unwrap();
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
        window.click("clear-files", cx);
        window.click("choose-folder", cx);
    })
    .unwrap();
    cx.simulate_path_prompt_response(|_| None);
    cx.run_until_parked();
    assert_eq!(
        events.borrow().as_slice(),
        &[
            FileChooserEvent::Confirmed(vec![dir.join("semi.json")]),
            FileChooserEvent::Cleared
        ]
    );
}

#[test]
fn a_long_unicode_filename_leaves_the_remove_action_reachable() {
    let long = Path::new("设计系统与通用控件/目录以及更多非常长的主题文件名字以及完整说明.json");
    let label = super::short_label(long);
    assert!(label.contains('…'));
    assert!(label.ends_with(".json"));
    assert!(label.chars().count() <= 22);
}

#[cfg(unix)]
#[gpui_kit::test]
fn replaced_child_cannot_redirect_the_next_directory_listing(cx: &mut TestAppContext) {
    use std::{fs, os::unix::fs::symlink};
    let sandbox = std::env::temp_dir().join(format!(
        "gpui-semi-chooser-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir(&sandbox).unwrap();
    let root = sandbox.join("root");
    let child = root.join("child");
    let other = sandbox.join("sibling");
    fs::create_dir_all(&child).unwrap();
    fs::create_dir(&other).unwrap();
    fs::create_dir(other.join("unrelated")).unwrap();
    let chooser = cx.update(|cx| {
        gpui_kit::init(cx);
        crate::init(cx);
        cx.new(|cx| ManagedFileChooser::new(root.clone(), cx))
    });
    cx.run_until_parked();
    let listed = cx.update(|cx| chooser.read(cx).entries[0].path.clone());
    fs::remove_dir(&child).unwrap();
    symlink(&other, &child).unwrap();
    chooser.update(cx, |chooser, cx| chooser.load(listed, false, cx));
    cx.run_until_parked();
    let denied = cx.update(|cx| {
        let state = chooser.read(cx);
        state.error.is_some()
            && state.current == root.canonicalize().unwrap()
            && display_name(&state.entries[0].path) == "child"
    });
    fs::remove_dir_all(&sandbox).unwrap();
    assert!(denied, "发现子目录被替换后，应停留在原目录并显示错误");
}
