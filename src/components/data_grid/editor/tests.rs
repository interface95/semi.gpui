use super::{GridCellEditor, GridEditEvent};
use crate::SemiDataGrid;
use gpui_kit::component::{
    ActiveTheme as _, Theme, ThemeMode,
    input::{Input, InputState},
    table::{Column, TableDelegate, TableState},
    v_flex,
};
use gpui_kit::test::TestWindowExt as _;
use gpui_kit::{
    App, AppContext, Context, Entity, Focusable as _, IntoElement, ParentElement, Render, Styled,
    Subscription, TestAppContext, VisualTestContext, Window, div, px,
};

struct Cell(Entity<GridCellEditor>);

impl TableDelegate for Cell {
    fn rows_count(&self, _: &App) -> usize {
        2
    }
    fn columns_count(&self, _: &App) -> usize {
        1
    }
    fn column(&self, _: usize, _: &App) -> Column {
        Column::new("title", "曲名").width(px(168.))
    }
    fn render_td(
        &mut self,
        row: usize,
        _: usize,
        _: &mut Window,
        _: &mut Context<TableState<Self>>,
    ) -> impl IntoElement {
        if row == 0 {
            return self.0.clone().into_any_element();
        }
        div().child("另一首歌").into_any_element()
    }
}

struct Host {
    destination: Entity<InputState>,
    table: Entity<TableState<Cell>>,
    editor: Entity<GridCellEditor>,
    compact: bool,
    events: Vec<GridEditEvent>,
    _sub: Subscription,
}

impl Render for Host {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        v_flex()
            .size_full()
            .items_start()
            .child(
                div()
                    .w(px(260.))
                    .h(px(152.))
                    .child(SemiDataGrid::new(&self.table).compact(self.compact)),
            )
            .child(Input::new(&self.destination).id("other").aria_label("搜索"))
    }
}

fn focused_host(cx: &mut TestAppContext, numeric: bool) -> (Entity<Host>, &mut VisualTestContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        crate::init(cx);
        cx.set_reduce_motion(true);
    });
    let (host, screen) = cx.add_window_view(|window, cx| {
        let editor = cx.new(|cx| {
            if numeric {
                let field = cx.new(|cx| InputState::new(window, cx).default_value("32").step(2.));
                return GridCellEditor::number("cell-input", field, cx)
                    .accessibility_label("编辑数量");
            }
            GridCellEditor::new("cell-input", "原名", window, cx).accessibility_label("编辑曲名")
        });
        let sub = cx.subscribe(&editor, |host: &mut Host, _, event: &GridEditEvent, _| {
            host.events.push(*event)
        });
        let table = cx.new(|cx| TableState::new(Cell(editor.clone()), window, cx));
        Host {
            destination: cx.new(|cx| InputState::new(window, cx)),
            table,
            editor,
            compact: true,
            events: Vec::new(),
            _sub: sub,
        }
    });
    // GPUI 对未激活的窗口不分发焦点事件，必须先等平台完成激活。
    screen.update(|window, _| window.activate_window());
    screen.run_until_parked();
    screen.update(|window, cx| {
        assert!(window.is_window_active());
        window.render_frame(cx);
        let editor = host.read(cx).editor.clone();
        editor.update(cx, |editor, cx| editor.focus(window, cx));
        window.render_frame(cx);
        assert_eq!(window.find("cell-input").focused(), Some(true));
    });
    (host, screen)
}

#[gpui_kit::test]
fn cell_editor_preserves_the_draft_and_reports_keyboard_intent(cx: &mut TestAppContext) {
    let (host, screen) = focused_host(cx, false);
    screen.update(|window, cx| {
        assert_eq!(window.find("cell-input").label(), Some("编辑曲名"));
        assert!(window.find("cell-input").bounds().size.height <= px(32.));
        window.input("新歌", cx);
        assert_eq!(host.read(cx).editor.read(cx).value(cx).as_ref(), "新歌");
    });
    for (key, expected) in [
        ("enter", GridEditEvent::Commit),
        ("tab", GridEditEvent::Next),
        ("shift-tab", GridEditEvent::Previous),
        ("escape", GridEditEvent::Cancel),
    ] {
        let count = screen.update(|window, cx| {
            let count = host.read(cx).events.len();
            window.press(key, cx);
            count
        });
        screen.update(|_, cx| {
            assert_eq!(host.read(cx).events.len(), count + 1, "{key}");
            assert_eq!(host.read(cx).events.last(), Some(&expected), "{key}");
        });
    }
    screen.update(|window, cx| {
        let editor = host.read(cx).editor.clone();
        editor.update(cx, |editor, cx| editor.set_error("名称重复", cx));
        window.render_frame(cx);
        assert!(
            window
                .find("cell-input")
                .label()
                .unwrap()
                .contains("名称重复")
        );
        assert_eq!(
            editor.read(cx).error().map(|s| s.as_ref()),
            Some("名称重复")
        );
        assert!(
            window
                .painted_quads()
                .iter()
                .any(|q| q.border_color == cx.theme().danger)
        );
        window.input("名", cx);
    });
    screen.update(|window, cx| {
        window.render_frame(cx);
        assert_eq!(window.find("cell-input").label(), Some("编辑曲名"));
        assert_eq!(
            host.read(cx).events.last(),
            Some(&GridEditEvent::ErrorCleared)
        );
        window.focus(&host.read(cx).destination.focus_handle(cx), cx);
        window.render_frame(cx);
    });
    screen.run_until_parked();
    screen.update(|window, cx| {
        window.render_frame(cx);
        assert_eq!(
            host.read(cx).events,
            [
                GridEditEvent::Commit,
                GridEditEvent::Next,
                GridEditEvent::Previous,
                GridEditEvent::Cancel,
                GridEditEvent::ErrorCleared,
                GridEditEvent::Blur
            ]
        );
    });
}

#[gpui_kit::test]
fn cell_editor_stays_inside_the_row_and_clicking_away_blurs_once(cx: &mut TestAppContext) {
    let (host, screen) = focused_host(cx, false);
    for (compact, height, mode) in [(true, 32., ThemeMode::Light), (false, 44., ThemeMode::Dark)] {
        screen.update(|window, cx| {
            Theme::change(mode, None, cx);
            host.update(cx, |host, cx| {
                host.compact = compact;
                host.editor
                    .update(cx, |editor, cx| editor.focus(window, cx));
                cx.notify();
            });
            window.render_frame(cx);
            let row = window.find(("row", 0usize)).bounds();
            let field = window.find("cell-input").bounds();
            assert_eq!(row.size.height, px(height));
            assert!(
                field.top() > row.top() && field.bottom() < row.bottom(),
                "row={row:?}, field={field:?}"
            );
            assert_eq!(window.find("cell-input").focused(), Some(true));
            window.input("草稿", cx);
            window.click("other", cx);
        });
        screen.run_until_parked();
        screen.update(|window, cx| {
            window.render_frame(cx);
            assert_eq!(window.find("other").focused(), Some(true));
            assert_eq!(host.read(cx).events, [GridEditEvent::Blur]);
            assert_eq!(host.read(cx).editor.read(cx).value(cx).as_ref(), "草稿");
            host.update(cx, |host, _| host.events.clear());
        });
    }
}

#[gpui_kit::test]
fn cell_editor_allows_clicking_within_the_cell_and_blurs_when_selecting_another_row(
    cx: &mut TestAppContext,
) {
    let (host, screen) = focused_host(cx, false);
    screen.update(|window, cx| {
        window.click("cell-input", cx);
        assert_eq!(window.find("cell-input").focused(), Some(true));
    });
    screen.run_until_parked();
    screen.update(|window, cx| {
        assert!(host.read(cx).events.is_empty());
        window.click(("row", 1usize), cx);
    });
    screen.run_until_parked();
    screen.update(|window, cx| {
        window.render_frame(cx);
        assert_eq!(host.read(cx).events, [GridEditEvent::Blur]);
        assert_eq!(window.find(("row", 1usize)).selected(), Some(true));
    });
}

#[gpui_kit::test]
fn numeric_cell_steps_without_changing_the_table_selection(cx: &mut TestAppContext) {
    let (host, screen) = focused_host(cx, true);
    screen.update(|window, cx| {
        window.press("up", cx);
        window.click("increment", cx);
    });
    screen.run_until_parked();
    screen.update(|window, cx| {
        window.render_frame(cx);
        assert_eq!(window.find("cell-input").label(), Some("编辑数量"));
        assert_eq!(window.find("cell-input").value(), Some("36"));
        assert!(host.read(cx).events.is_empty());
        assert_eq!(window.find("cell-input").focused(), Some(true));
        window.press("tab", cx);
    });
    screen.run_until_parked();
    screen.update(|_, cx| {
        assert_eq!(host.read(cx).events, [GridEditEvent::Next]);
    });
}
