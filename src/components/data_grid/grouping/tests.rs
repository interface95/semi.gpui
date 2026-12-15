use super::{GridGroupHeader, GridGroups, GridRow};
use crate::SemiDataGrid;
use gpui_kit::component::{
    ActiveTheme as _, Theme, ThemeMode,
    table::{Column, TableDelegate, TableSelection, TableState},
};
use gpui_kit::test::TestWindowExt as _;
use gpui_kit::{
    App, AppContext as _, Context, Entity, IntoElement, Render, Role, SharedString, TestAppContext,
    Window, div, px,
};

#[test]
fn noncontiguous_rows_group_in_display_order_without_cloning_records() {
    #[derive(Debug, PartialEq, Eq)]
    struct Row(usize, &'static str);

    let groups = GridGroups::<SharedString>::default();
    let rows = groups.rows(
        [
            Row(4, "爵士"),
            Row(2, "古典"),
            Row(1, "爵士"),
            Row(3, "古典"),
        ],
        |item| item.1.into(),
    );
    assert_eq!(
        rows,
        [
            GridRow::Header {
                key: "爵士".into(),
                count: 2,
                collapsed: false
            },
            GridRow::Item(Row(4, "爵士")),
            GridRow::Item(Row(1, "爵士")),
            GridRow::Header {
                key: "古典".into(),
                count: 2,
                collapsed: false
            },
            GridRow::Item(Row(2, "古典")),
            GridRow::Item(Row(3, "古典")),
        ]
    );
}

#[test]
fn collapse_is_keyed_by_group_and_recomputes_counts_after_filter_and_edit() {
    let mut groups = GridGroups::default();
    assert!(groups.toggle("B"));
    assert!(groups.rows(Vec::<usize>::new(), |_| "B").is_empty());
    assert_eq!(
        groups.rows([2, 1], |id| if *id == 2 { "B" } else { "A" }),
        [
            GridRow::Header {
                key: "B",
                count: 1,
                collapsed: true
            },
            GridRow::Header {
                key: "A",
                count: 1,
                collapsed: false
            },
            GridRow::Item(1),
        ]
    );
    assert_eq!(
        groups.rows([1, 2], |_| "B"),
        [GridRow::Header {
            key: "B",
            count: 2,
            collapsed: true
        }]
    );
    groups.set_all(["A", "B", "C"], true);
    groups.set_all(["B", "C"], false);
    assert!(groups.is_collapsed(&"A"));
    assert!(!groups.is_collapsed(&"B"));
    assert!(!groups.is_collapsed(&"C"));
    groups.set_collapsed("A", true);
    assert!(!groups.toggle("A"));
}

struct Sections {
    collapsed: bool,
}

impl TableDelegate for Sections {
    fn rows_count(&self, _: &App) -> usize {
        if self.collapsed { 1 } else { 27 }
    }

    fn columns_count(&self, _: &App) -> usize {
        2
    }

    fn column(&self, col: usize, _: &App) -> Column {
        if col == 0 {
            Column::new("city", "城市").width(px(124.)).fixed_left()
        } else {
            Column::new("population", "人口")
        }
    }

    fn render_td(
        &mut self,
        row: usize,
        col: usize,
        _: &mut Window,
        cx: &mut Context<TableState<Self>>,
    ) -> impl IntoElement {
        if row != 0 || col != 0 {
            return div().into_any_element();
        }
        GridGroupHeader::new("section", "演示超长分组名称不遮挡计数", 26)
            .collapsed(self.collapsed)
            .on_click(cx.listener(|table, _, _, cx| {
                let section = table.delegate_mut();
                section.collapsed = !section.collapsed;
                cx.notify();
            }))
            .into_any_element()
    }
}

struct HeaderHost {
    state: Entity<TableState<Sections>>,
    compact: bool,
}

impl Render for HeaderHost {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        SemiDataGrid::new(&self.state).compact(self.compact)
    }
}

#[gpui_kit::test]
fn fixed_group_button_handles_pointer_and_keyboard_without_selecting_the_cell(
    cx: &mut TestAppContext,
) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        crate::init(cx);
    });
    let (host, screen) = cx.add_window_view(|window, cx| HeaderHost {
        state: cx.new(|cx| {
            TableState::new(Sections { collapsed: false }, window, cx)
                .cell_selectable(true)
                .row_header(false)
        }),
        compact: true,
    });
    screen.update(|window, cx| {
        for (mode, compact, height) in
            [(ThemeMode::Light, true, 32.), (ThemeMode::Dark, false, 44.)]
        {
            Theme::change(mode, None, cx);
            host.update(cx, |state, cx| {
                state.compact = compact;
                cx.notify();
            });
            window.render_frame(cx);
            let header = window.find("section");
            assert_eq!(header.role(), Some(Role::Button));
            let name = header.label().unwrap();
            assert!(name.contains("演示超长分组名称不遮挡计数") && name.contains("26"));
            let bounds = header.bounds();
            assert!(
                bounds.size.width <= px(124.) && bounds.size.width >= px(80.),
                "{bounds:?}"
            );
            assert!(
                bounds.size.height <= px(height) && bounds.size.height >= px(20.),
                "{bounds:?}"
            );
            let frame = bounds.scale(window.scale_factor());
            let fill = cx.theme().foreground.opacity(0.07);
            assert!(
                window.painted_quads().iter().any(|quad| {
                    quad.background == fill.into()
                        && quad.bounds.left() >= frame.left()
                        && quad.bounds.right() <= frame.right()
                        && quad.bounds.top() >= frame.top()
                        && quad.bounds.bottom() <= frame.bottom()
                }),
                "长标题不能将计数挤出单元格"
            );
            assert_eq!(header.expanded(), Some(true));
            window.click("section", cx);
            assert_eq!(window.find("section").expanded(), Some(false));
            assert!(window.try_find(("row", 1usize)).is_none());
            window.press("space", cx);
            assert_eq!(window.find("section").expanded(), Some(true));
            assert!(window.find(("row", 1usize)).visible());
            window.press("enter", cx);
            assert_eq!(window.find("section").expanded(), Some(false));
            window.click("section", cx);
            assert_eq!(
                host.read(cx).state.read(cx).selection(),
                TableSelection::None
            );
        }
    });
}
