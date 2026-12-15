use super::*;
use gpui_kit::base::TestSupportExt as _;
use gpui_kit::component::{
    Placement, Theme, ThemeMode,
    button::Button,
    resizable::{ResizableState, resizable_panel},
    tab::{Tab, TabVariant},
    v_flex,
};
use gpui_kit::test::TestWindowExt as _;
use gpui_kit::{
    AppContext, Axis, Context, Entity, InteractiveElement as _, IntoElement, ParentElement as _,
    Pixels, Render, Role, StatefulInteractiveElement as _, Styled as _, TestAppContext, Window,
    div, point, px,
};

fn init(cx: &mut TestAppContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        crate::init(cx);
        cx.set_reduce_motion(true);
    });
}

fn named(id: &'static str) -> impl IntoElement {
    div()
        .id(id)
        .test_support()
        .size_full()
        .role(Role::Group)
        .aria_label(id)
}

struct ContentDemo {
    expanded: bool,
    selected: usize,
}

impl Render for ContentDemo {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let toggle = SemiExpander::new("toggle", "文档")
            .expanded(self.expanded)
            .action(Button::new("pin").label("固定"))
            .on_click(cx.listener(|this, _, _, cx| {
                this.expanded = !this.expanded;
                cx.notify();
            }))
            .child(
                SemiTabStrip::new("docs-tabs", self.selected)
                    .variant(TabVariant::Underline)
                    .overflow_menu(true)
                    .tabs(["简介", "用法"].map(|name| Tab::new().label(name)))
                    .on_change(cx.listener(|this, index: &usize, _, cx| {
                        this.selected = *index;
                        cx.notify();
                    })),
            );
        let unavailable = SemiExpander::new("hidden", "不可用")
            .disabled(true)
            .card(false)
            .on_click(|_, _, _| panic!("禁用面板不能响应点击"));
        div().w(px(380.)).child(
            SemiHeaderedContent::new("帮助中心")
                .action("分类")
                .child(toggle)
                .child(unavailable)
                .footer("本地资源"),
        )
    }
}

#[gpui_kit::test]
fn header_actions_do_not_toggle_content_and_tab_state_survives_a_theme_change(
    cx: &mut TestAppContext,
) {
    init(cx);
    let (demo, screen) = cx.add_window_view(|_, _| ContentDemo {
        expanded: false,
        selected: 0,
    });
    screen.update(|window, cx| {
        window.render_frame(cx);
        assert_eq!(window.find("toggle").expanded(), Some(false));
        assert_eq!(window.find("hidden").disabled(), Some(true));
        window.click("hidden", cx);
        window.click("pin", cx);
        assert!(!demo.read(cx).expanded);
        window.click("toggle", cx);
        window.within("docs-tabs").click(1usize, cx);
        assert_eq!(demo.read(cx).selected, 1);
        Theme::change(ThemeMode::Dark, None, cx);
        window.render_frame(cx);
        assert_eq!(window.find("toggle").expanded(), Some(true));
        assert_eq!(
            window.within("docs-tabs").find(1usize).selected(),
            Some(true)
        );
        window.click("toggle", cx);
        assert!(window.try_find("docs-tabs").is_none());
    });
}

struct PaneDemo {
    placement: Placement,
    mode: SplitViewMode,
    open: bool,
    width: Pixels,
}

impl Render for PaneDemo {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let host = cx.entity();
        div().w(self.width).h(px(260.)).child(
            SemiSplitView::new("pane", named("navigation"), named("body"))
                .mode(self.mode)
                .open(self.open)
                .placement(self.placement)
                .pane_size(px(106.))
                .compact_pane(px(40.), named("rail"))
                .breakpoint(px(350.))
                .on_dismiss(move |_, cx| {
                    host.update(cx, |demo, cx| {
                        demo.open = false;
                        cx.notify();
                    })
                }),
        )
    }
}

#[gpui_kit::test]
fn all_panel_edges_reserve_space_only_for_inline_content(cx: &mut TestAppContext) {
    init(cx);
    let (demo, screen) = cx.add_window_view(|_, _| PaneDemo {
        placement: Placement::Left,
        mode: SplitViewMode::Inline,
        open: true,
        width: px(420.),
    });
    for edge in [
        Placement::Left,
        Placement::Right,
        Placement::Top,
        Placement::Bottom,
    ] {
        screen.update(|window, cx| {
            demo.update(cx, |demo, cx| {
                demo.placement = edge;
                demo.mode = SplitViewMode::Inline;
                demo.open = true;
                cx.notify();
            });
            window.render_frame(cx);
            let body = window.find("body").bounds();
            let panel = window.find("navigation").bounds();
            match edge {
                Placement::Left => assert!(panel.right() <= body.left()),
                Placement::Right => assert!(panel.left() >= body.right()),
                Placement::Top => assert!(panel.bottom() <= body.top()),
                Placement::Bottom => assert!(panel.top() >= body.bottom()),
            }
            demo.update(cx, |demo, cx| {
                demo.mode = SplitViewMode::Overlay;
                cx.notify();
            });
            window.render_frame(cx);
            assert_eq!(window.find("navigation").bounds(), panel);
            assert!(window.find("body").bounds().contains(&panel.center()));
            window.click("panel-shade", cx);
            assert!(!demo.read(cx).open);
            assert!(window.try_find("navigation").is_none());
        });
    }
}

#[gpui_kit::test]
fn an_adaptive_panel_tracks_its_own_bounds_and_keeps_a_rail_on_dismissal(cx: &mut TestAppContext) {
    init(cx);
    let (demo, screen) = cx.add_window_view(|_, _| PaneDemo {
        placement: Placement::Left,
        mode: SplitViewMode::Adaptive,
        open: true,
        width: px(420.),
    });
    screen.update(|window, cx| {
        window.render_frame(cx);
        assert!(window.try_find("panel-shade").is_none());
        demo.update(cx, |demo, cx| {
            demo.width = px(310.);
            cx.notify();
        });
        window.render_frame(cx);
        window.render_frame(cx);
        let open = window.find("body").bounds();
        window.click("panel-shade", cx);
        assert_eq!(window.find("body").bounds(), open);
        assert!(window.find("rail").visible());
        assert!(window.try_find("panel-shade").is_none());
    });
}

struct SplitterDemo {
    horizontal: Entity<ResizableState>,
    vertical: Entity<ResizableState>,
}

impl Render for SplitterDemo {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let split = |id, axis, state: &Entity<ResizableState>, first, last| {
            div().w(px(410.)).h(px(248.)).child(
                SemiGridSplitter::new(id, axis)
                    .with_state(state)
                    .panel(resizable_panel().size(px(134.)).fixed().child(named(first)))
                    .panel(resizable_panel().child(named(last))),
            )
        };
        v_flex()
            .child(split(
                "horizontal",
                Axis::Horizontal,
                &self.horizontal,
                "left",
                "right",
            ))
            .child(split(
                "vertical",
                Axis::Vertical,
                &self.vertical,
                "top",
                "bottom",
            ))
    }
}

#[gpui_kit::test]
fn splitters_support_direct_drag_and_honor_minimum_sizes(cx: &mut TestAppContext) {
    init(cx);
    let (_, screen) = cx.add_window_view(|_, cx| SplitterDemo {
        horizontal: cx.new(|_| ResizableState::default()),
        vertical: cx.new(|_| ResizableState::default()),
    });
    screen.update(|window, cx| {
        window.render_frame(cx);
        let left = window.find("left").bounds();
        let handle = point(left.right(), left.center().y);
        window.drag(handle, point(handle.x + px(65.), handle.y), cx);
        assert!(window.find("left").bounds().size.width > left.size.width);
        let top = window.find("top").bounds();
        let handle = point(top.center().x, top.bottom());
        window.drag(handle, point(handle.x, handle.y - px(80.)), cx);
        assert_eq!(window.find("top").bounds().size.height, px(100.));
        assert!(window.find("bottom").bounds().size.height >= px(100.));
    });
}
