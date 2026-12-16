use super::SemiDataGrid;
use gpui_kit::component::table::{Column, TableDelegate, TableState};
use gpui_kit::test::TestWindowExt as _;
use gpui_kit::{
    App, AppContext, Context, Entity, IntoElement, Render, Role, TestAppContext, Window, px,
};

struct Cities;

impl TableDelegate for Cities {
    fn rows_count(&self, _: &App) -> usize {
        3
    }
    fn columns_count(&self, _: &App) -> usize {
        1
    }
    fn column(&self, _: usize, _: &App) -> Column {
        Column::new("city", "城市")
    }
    fn render_td(
        &mut self,
        row: usize,
        _: usize,
        _: &mut Window,
        _: &mut Context<TableState<Self>>,
    ) -> impl IntoElement {
        ["苏州", "南京", "无锡"][row]
    }
}

struct Demo {
    state: Entity<TableState<Cities>>,
    compact: bool,
}

impl Render for Demo {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        SemiDataGrid::new(&self.state)
            .accessibility_label("城市列表")
            .striped(true)
            .compact(self.compact)
            .bordered(!self.compact)
    }
}

#[gpui_kit::test]
fn grid_accepts_a_host_delegate_and_preserves_selection_when_resized(cx: &mut TestAppContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        crate::init(cx);
    });
    let (demo, screen) = cx.add_window_view(|window, cx| Demo {
        state: cx.new(|cx| TableState::new(Cities, window, cx)),
        compact: false,
    });
    screen.update(|window, cx| {
        window.render_frame(cx);
        assert_eq!(window.find("table").role(), Some(Role::Grid));
        assert_eq!(window.find("table").label(), Some("城市列表"));
        assert_eq!(window.find(("row", 0usize)).bounds().size.height, px(44.));
        window.click(("row", 1usize), cx);
        assert_eq!(window.find(("row", 1usize)).selected(), Some(true));
        demo.update(cx, |view, cx| {
            view.compact = true;
            cx.notify();
        });
        window.render_frame(cx);
        assert_eq!(window.find(("row", 1usize)).selected(), Some(true));
        assert_eq!(window.find(("row", 1usize)).bounds().size.height, px(32.));
    });
}

struct Marks([Option<bool>; 2]);

impl Render for Marks {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        use super::{GridCheckBox, GridGroupHeader};
        use gpui_kit::{
            InteractiveElement as _, ParentElement as _, Styled as _, component::v_flex, div,
        };
        v_flex()
            .id("marks")
            .tab_group()
            .child(
                GridCheckBox::select_all("marks-all", self.0)
                    .accessibility_label("全选")
                    .on_change(cx.listener(|this, mark: &Option<bool>, _, cx| {
                        this.0.fill(*mark);
                        cx.notify();
                    })),
            )
            .child(
                div().h_8().child(
                    GridGroupHeader::new("inline-group", "城市", 2)
                        .tab_stop(false)
                        .on_click(|_, _, _| {}),
                ),
            )
            .child(
                GridCheckBox::new("inline-mark", self.0[1])
                    .tab_stop(false)
                    .on_change(cx.listener(|this, mark: &Option<bool>, _, cx| {
                        this.0[1] = *mark;
                        cx.notify();
                    })),
            )
            .child(
                GridCheckBox::new("mark", self.0[0])
                    .three_state(true)
                    .accessibility_label("标记")
                    .on_change(cx.listener(|this, mark: &Option<bool>, _, cx| {
                        this.0[0] = *mark;
                        cx.notify();
                    })),
            )
            .child(GridCheckBox::select_all("marks-empty", []).on_change(|_, _, _| unreachable!()))
            .child(GridCheckBox::new("mark-readonly", Some(true)))
    }
}

#[gpui_kit::test]
fn grid_inline_controls_skip_tab_but_keep_pointer_interaction(cx: &mut TestAppContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        crate::init(cx);
    });
    let (host, screen) = cx.add_window_view(|_, _| Marks([Some(false); 2]));
    screen.update(|window, cx| {
        window.render_frame(cx);
        for id in ["marks-all", "mark"] {
            window.focus_next(cx);
            window.render_frame(cx);
            assert_eq!(window.find(id).focused(), Some(true), "{id}");
        }
        window.click("inline-mark", cx);
        assert_eq!(host.read(cx).0, [Some(false), Some(true)]);
    });
}

#[gpui_kit::test]
fn grid_checkbox_cycles_and_aggregates_only_the_provided_values(cx: &mut TestAppContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        crate::init(cx);
    });
    let (host, screen) = cx.add_window_view(|_, _| Marks([Some(false); 2]));
    screen.update(|window, cx| {
        window.render_frame(cx);
        assert_eq!(window.find("marks-empty").disabled(), Some(true));
        assert_eq!(window.find("mark-readonly").disabled(), Some(true));
        for value in [Some(true), None, Some(false), Some(true)] {
            window.click("mark", cx);
            assert_eq!(host.read(cx).0[0], value);
            assert_eq!(
                window.find("marks-all").indeterminate(),
                Some(value != Some(false))
            );
        }
        window.click("marks-all", cx);
        assert_eq!(host.read(cx).0, [Some(true); 2]);
        window.focus_next(cx);
        window.render_frame(cx);
        assert_eq!(window.find("marks-all").focused(), Some(true));
    });
    let keystroke = gpui_kit::Keystroke::parse("space").unwrap();
    screen.simulate_event(gpui_kit::KeyDownEvent {
        keystroke: keystroke.clone(),
        is_held: false,
        prefer_character_input: false,
    });
    screen.simulate_event(gpui_kit::KeyUpEvent { keystroke });
    screen.update(|_, cx| {
        assert_eq!(host.read(cx).0, [Some(false); 2]);
    });
}
