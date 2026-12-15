use super::{PopupPlacement, SemiOverlay as _};
use gpui_kit::component::{
    ActiveTheme as _, Placement, button::Button, h_flex, menu::PopupMenuItem,
};
use gpui_kit::test::{TestQueryExt as _, TestWindowExt as _};
use gpui_kit::{
    AppContext as _, Context, IntoElement, ParentElement as _, Render, Styled as _, TestAppContext,
    Window, base, px, size,
};

struct Demo;

impl Render for Demo {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        h_flex()
            .size_full()
            .justify_center()
            .gap_4()
            .child(
                Button::new("trigger")
                    .label("详情")
                    .semi_tooltip("打开详情", Placement::Top)
                    .semi_popover("popup", PopupPlacement::BelowStart, cx)
                    .child(Button::new("inside").label("详情内容")),
            )
            .child(Button::new("catalog").label("目录").semi_dropdown(
                PopupPlacement::BelowStart,
                |mut menu, _, _| {
                    for item in 1..=18 {
                        menu = menu.item(PopupMenuItem::new(format!("项目 {item}")));
                    }
                    menu
                },
            ))
            .child(
                Button::new("actions")
                    .label("操作")
                    .semi_dropdown(PopupPlacement::BelowEnd, |menu, _, _| {
                        menu.item(PopupMenuItem::new("查看记录"))
                    }),
            )
    }
}

#[gpui_kit::test]
fn button_overlays_use_the_active_surface_and_dismiss_on_escape(cx: &mut TestAppContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        crate::init(cx);
        cx.set_reduce_motion(true);
    });
    let handle = cx.open_window(size(px(600.), px(400.)), |window, cx| {
        let demo = cx.new(|_| Demo);
        base::Root::new(demo, window, cx)
    });
    cx.update_window(handle.into(), |_, window, cx| {
        for _ in 0..2 {
            window.render_frame(cx);
            window.click("trigger", cx);
            let child = window.find("inside").bounds();
            assert!(child.top() > window.find("trigger").bounds().bottom());
            assert!(window.painted_quads().iter().any(|q| {
                q.background == cx.theme().popover.into()
                    && q.bounds
                        .contains(&child.center().scale(window.scale_factor()))
            }));
            window.press("escape", cx);
            assert!(window.try_find("inside").is_none());
            crate::toggle_mode(cx);
        }
        window.click("actions", cx);
        assert!(window.find_by_label("查看记录").visible());
    })
    .unwrap();
}

#[test]
fn popup_positions_map_to_the_facing_edge() {
    use PopupPlacement::*;
    use gpui_kit::Anchor;
    assert_eq!(
        [
            AboveStart, Above, AboveEnd, Before, After, BelowStart, Below, BelowEnd
        ]
        .map(PopupPlacement::anchor),
        [
            Anchor::BottomLeft,
            Anchor::BottomCenter,
            Anchor::BottomRight,
            Anchor::RightCenter,
            Anchor::LeftCenter,
            Anchor::TopLeft,
            Anchor::TopCenter,
            Anchor::TopRight
        ]
    );
}

#[gpui_kit::test]
fn medium_menus_constrain_their_height_and_scroll_to_the_last_item(cx: &mut TestAppContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        crate::init(cx);
        cx.set_reduce_motion(true);
    });
    let handle = cx.open_window(size(px(760.), px(520.)), |window, cx| {
        let demo = cx.new(|_| Demo);
        base::Root::new(demo, window, cx)
    });
    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);
        window.click("catalog", cx);
        let frame = window.find("popup-menu").bounds();
        assert!(frame.size.height <= px(330.), "menu frame {frame:?}");
        assert!(frame.bottom() <= px(520.));
        let first = window.find_by_label("项目 1");
        assert!(first.visible());
        window.scroll(
            first.path().last().unwrap().clone(),
            gpui_kit::ScrollDelta::Pixels(gpui_kit::point(px(0.), px(-900.))),
            cx,
        );
        assert!(window.find_by_label("项目 18").visible());
        assert!(!window.find_by_label("项目 1").visible());
    })
    .unwrap();
}
