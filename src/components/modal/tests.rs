use super::{ModalSize, SemiDialog as _, SemiDrawer as _};
use crate::ButtonKind;
use gpui_kit::component::{ActiveTheme as _, Placement, WindowExt as _};
use gpui_kit::test::TestWindowExt as _;
use gpui_kit::{AppContext as _, Empty, ParentElement as _, Role, TestAppContext, base, px, size};
use std::{cell::Cell, rc::Rc};

#[gpui_kit::test]
fn dialog_actions_respect_validation_and_theme(cx: &mut TestAppContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        crate::init(cx);
        cx.set_reduce_motion(true);
    });
    let window = cx.open_window(size(px(760.), px(520.)), |window, cx| {
        let host = cx.new(|_| Empty);
        base::Root::new(host, window, cx)
    });
    let clicks = Rc::new(Cell::new(0));
    cx.update_window(window.into(), |_, window, cx| {
        let count = clicks.clone();
        window.open_dialog(cx, move |dialog, _, cx| {
            let count = count.clone();
            dialog
                .semi_dialog(ModalSize::Large, cx)
                .title("保存设置")
                .child("再次点击保存")
                .semi_actions("取消", "保存", ButtonKind::Primary)
                .on_ok(move |_, _, _| {
                    count.set(count.get() + 1);
                    count.get() == 2
                })
        });
        window.render_frame(cx);
        let surface = window.find("surface");
        assert!(surface.bounds().left() > px(0.));
        assert!(surface.bounds().right() < px(760.));
        assert_eq!(window.find("modal-confirm").label(), Some("保存"));
        let frame = surface.bounds().scale(window.scale_factor());
        assert!(
            window
                .painted_quads()
                .iter()
                .any(|q| q.bounds == frame && q.background == cx.theme().popover.into())
        );
        window.click("modal-confirm", cx);
        assert_eq!(clicks.get(), 1);
        assert!(window.has_active_dialog(cx));
        window.click("modal-confirm", cx);
    })
    .unwrap();
    cx.run_until_parked();
    cx.update_window(window.into(), |_, window, cx| {
        assert_eq!(clicks.get(), 2);
        assert!(!window.has_active_dialog(cx));
    })
    .unwrap();
}

#[gpui_kit::test]
fn drawer_uses_the_chosen_axis_and_caps_oversized_panels(cx: &mut TestAppContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        crate::init(cx);
        crate::toggle_mode(cx);
        cx.set_reduce_motion(true);
    });
    let handle = cx.open_window(size(px(760.), px(520.)), |window, cx| {
        let host = cx.new(|_| Empty);
        base::Root::new(host, window, cx)
    });
    for (edge, preset, expected) in [
        (Placement::Left, ModalSize::Small, 448.),
        (Placement::Right, ModalSize::Medium, 684.),
        (Placement::Right, ModalSize::Large, 736.),
        (Placement::Bottom, ModalSize::Large, 462.),
        (Placement::Top, ModalSize::Small, 448.),
    ] {
        cx.update_window(handle.into(), |_, window, cx| {
            window.open_drawer(edge, preset, cx, |sheet, _, _| {
                sheet.title("偏好设置").child("内容")
            });
            window.render_frame(cx);
            let panel = window.find("sheet-content");
            assert_eq!(panel.role(), Some(Role::Dialog));
            assert_eq!(panel.label(), Some("偏好设置"));
            let size = panel.bounds().size;
            assert_eq!(
                if edge.is_horizontal() {
                    size.width
                } else {
                    size.height
                },
                px(expected)
            );
            assert!(
                window
                    .painted_quads()
                    .iter()
                    .any(|q| q.background == cx.theme().popover.into())
            );
            window.press("escape", cx);
            assert!(!window.has_active_sheet(cx));
        })
        .unwrap();
        cx.run_until_parked();
    }
}

#[gpui_kit::test]
fn keyboard_dismissal_restores_the_trigger_focus(cx: &mut TestAppContext) {
    use gpui_kit::component::button::Button;
    use gpui_kit::{Context, FocusHandle, IntoElement, Render, Window};

    struct Host(FocusHandle);
    impl Render for Host {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            Button::new("launch").label("打开").track_focus(&self.0)
        }
    }

    let trigger = cx.update(|cx| {
        gpui_kit::init(cx);
        crate::init(cx);
        cx.set_reduce_motion(true);
        cx.focus_handle()
    });
    let handle = cx.open_window(size(px(760.), px(520.)), |window, cx| {
        let host = cx.new(|_| Host(trigger.clone()));
        base::Root::new(host, window, cx)
    });
    for drawer in [false, true] {
        cx.update_window(handle.into(), |_, window, cx| {
            window.render_frame(cx);
            trigger.focus(window, cx);
            if drawer {
                window.open_drawer(Placement::Right, ModalSize::Small, cx, |panel, _, _| {
                    panel.title("抽屉")
                });
            } else {
                window.open_dialog(cx, |dialog, _, cx| {
                    dialog
                        .semi_dialog(ModalSize::Small, cx)
                        .title("对话框")
                        .semi_actions("取消", "确认", ButtonKind::Primary)
                });
            }
            window.render_frame(cx);
            assert!(!trigger.is_focused(window));
            window.press("escape", cx);
        })
        .unwrap();
        cx.run_until_parked();
        cx.update_window(handle.into(), |_, window, cx| {
            window.render_frame(cx);
            assert!(!window.has_active_dialog(cx) && !window.has_active_sheet(cx));
            assert!(trigger.is_focused(window));
        })
        .unwrap();
    }
}
