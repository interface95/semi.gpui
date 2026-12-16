//! 延续 Semi.Avalonia 音乐列表示例，用原生表格处理滚动、列宽和键盘导航。

use super::Gallery;
use gpui_kit::base::{
    TestSupportExt as _,
    actions::{SelectNextColumn, SelectPrevColumn},
};
use gpui_kit::component::{
    ActiveTheme as _, Disableable as _, Icon, IconName, Sizable as _,
    button::Button,
    checkbox::Checkbox,
    h_flex,
    input::{Input, InputEvent, InputState},
    menu::PopupMenuItem,
    table::{Column, ColumnSort, TableDelegate, TableEvent, TableState},
    v_flex,
};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use gpui_semi::{
    ButtonKind, Filled, GridCheckBox, GridGroupHeader, GridGroups, GridRow, PopupPlacement,
    SemanticColor, SemiButton as _, SemiDataGrid, SemiOverlay as _, SemiTag,
};
use std::{cmp::Ordering, collections::HashMap};

#[path = "grid/editing.rs"]
mod editing;
#[path = "grid/tracks.rs"]
mod tracks;

#[cfg(test)]
#[path = "grid/interaction_tests.rs"]
mod interaction_tests;

#[cfg(test)]
#[path = "grid/tests.rs"]
mod tests;

use editing::Editing;
use tracks::Track;

type Row = GridRow<SharedString, usize>;

const GROUPS: [(Option<&str>, &str); 5] = [
    (None, "不分组"),
    (Some("genre"), "按风格"),
    (Some("artist"), "按艺人"),
    (Some("album"), "按专辑"),
    (Some("year"), "按发行年份"),
];

// 可见行存放稳定的曲目索引或分组标题，记录本身从不随排序挪动。
struct Playlist {
    columns: Vec<Column>,
    tracks: Vec<Track>,
    visible: Vec<Row>,
    matches: usize,
    query: String,
    sort: Vec<(SharedString, ColumnSort)>,
    // 选中的原始曲目。过滤或折叠暂时隐藏该行时也保留它。
    selected_track: Option<usize>,
    group_by: Option<&'static str>,
    groups: GridGroups<SharedString>,
    group_seconds: HashMap<SharedString, u32>,
    active_key: SharedString,
    three_state: bool,
    edit: Option<Editing>,
    message: Option<SharedString>,
}

impl Playlist {
    fn new(title_width: Pixels) -> Self {
        let column = |key: &'static str, label: &'static str, width, min| {
            Column::new(key, label)
                .width(px(width))
                .min_width(px(min))
                .sortable()
        };
        let tracks = tracks::tracks();
        Self {
            columns: vec![
                column("title", "曲名", f32::from(title_width), 136.)
                    .fixed_left()
                    .max_width(px(288.))
                    .movable(false),
                column("artist", "艺人", 148., 100.),
                column("album", "专辑", 176., 100.),
                column("genre", "风格", 116., 92.),
                column("duration", "时长", 112., 96.),
                column("year", "发行年份", 132., 120.),
                Column::new("marked", "勾选")
                    .fixed_right()
                    .width(px(52.))
                    .min_width(px(52.))
                    .resizable(false)
                    .movable(false)
                    .selectable(false),
            ],
            visible: (0..tracks.len()).map(Row::Item).collect(),
            matches: tracks.len(),
            tracks,
            group_by: None,
            groups: GridGroups::default(),
            group_seconds: HashMap::new(),
            active_key: "title".into(),
            three_state: false,
            edit: None,
            message: None,
            query: String::new(),
            sort: Vec::new(),
            selected_track: None,
        }
    }

    fn item_id(row: &Row) -> Option<usize> {
        match row {
            Row::Item(id) => Some(*id),
            Row::Header { .. } => None,
        }
    }

    fn item_at(&self, index: usize) -> Option<usize> {
        self.visible.get(index).and_then(Self::item_id)
    }

    fn index_of(&self, id: usize) -> Option<usize> {
        self.visible
            .iter()
            .position(|row| matches!(row, Row::Item(item) if *item == id))
    }

    fn fold(
        table: &mut TableState<Self>,
        key: SharedString,
        window: &mut Window,
        cx: &mut Context<TableState<Self>>,
    ) {
        let collapse = !table.delegate().groups.is_collapsed(&key);
        Self::finish_before_grouping(table, window, cx);
        table.delegate_mut().groups.set_collapsed(key, collapse);
        Self::rebuild(table, cx);
        table.focus_handle(cx).focus(window, cx);
    }

    fn change_group(
        table: &mut TableState<Self>,
        key: Option<&'static str>,
        window: &mut Window,
        cx: &mut Context<TableState<Self>>,
    ) {
        if table.delegate().group_by == key {
            return;
        }
        Self::finish_before_grouping(table, window, cx);
        // 不同列下的同名标题属于不同的组，只有曲目选择可以跨列保留。
        if table
            .selected_row()
            .is_some_and(|row| table.delegate().item_at(row).is_none())
        {
            table.clear_selection(cx);
        }
        let source = table.delegate_mut();
        source.group_by = key;
        source.groups = GridGroups::default();
        Self::rebuild(table, cx);
        if table.selected_row().is_none() {
            table.scroll_to_row(0, cx);
        }
    }

    fn headers(&self) -> impl Iterator<Item = (&SharedString, bool)> {
        self.visible.iter().filter_map(|row| match row {
            Row::Header { key, collapsed, .. } => Some((key, *collapsed)),
            Row::Item(_) => None,
        })
    }

    fn group_duration(&self, key: &SharedString) -> SharedString {
        let seconds = self.group_seconds[key];
        format!("合计 {}:{:02}", seconds / 60, seconds % 60).into()
    }

    fn mark_all(&self, cx: &Context<TableState<Self>>) -> GridCheckBox {
        let marks = self
            .visible
            .iter()
            .filter_map(Self::item_id)
            .map(|id| self.tracks[id].marked);
        GridCheckBox::select_all("grid-mark-all", marks)
            .accessibility_label("勾选所有展开的曲目")
            .on_change(cx.listener(|table, checked: &Option<bool>, _, cx| {
                let source = table.delegate_mut();
                for id in source.visible.iter().filter_map(Self::item_id) {
                    source.tracks[id].marked = *checked;
                }
                cx.notify();
            }))
    }

    fn mark(&self, id: usize, cx: &Context<TableState<Self>>) -> GridCheckBox {
        let track = &self.tracks[id];
        GridCheckBox::new(("grid-mark", id), track.marked)
            .accessibility_label(format!("勾选《{}》", track.title))
            .three_state(self.three_state)
            .tab_stop(false)
            .on_change(
                cx.listener(move |table, checked: &Option<bool>, window, cx| {
                    table.delegate_mut().tracks[id].marked = *checked;
                    table.focus_handle(cx).focus(window, cx);
                    cx.notify();
                }),
            )
    }

    fn rebuild(table: &mut TableState<Self>, cx: &mut Context<TableState<Self>>) {
        let selected = table.selected_row();
        let source = table.delegate_mut();
        let selected_header = match selected.and_then(|row| source.visible.get(row)) {
            Some(Row::Header { key, .. }) => Some(key.clone()),
            _ => None,
        };
        let mut items: Vec<_> = (0..source.tracks.len())
            .filter(|i| source.tracks[*i].matches(&source.query))
            .collect();
        source.matches = items.len();
        items.sort_by(|&a, &b| {
            for (column, order) in &source.sort {
                let result = source.tracks[a].compare(&source.tracks[b], column);
                if result != Ordering::Equal {
                    return if *order == ColumnSort::Descending {
                        result.reverse()
                    } else {
                        result
                    };
                }
            }
            Ordering::Equal
        });

        // 与分组共用一次遍历，收起的组也按当前搜索结果统计时长。
        source.group_seconds.clear();
        source.visible = match source.group_by {
            Some(key) => source.groups.rows(items, |id| {
                let track = &source.tracks[*id];
                let group = track.text(key);
                *source.group_seconds.entry(group.clone()).or_default() += u32::from(track.seconds);
                group
            }),
            None => items.into_iter().map(Row::Item).collect(),
        };
        let index = match selected_header {
            Some(header) => source
                .visible
                .iter()
                .position(|row| matches!(row, Row::Header { key, .. } if *key == header)),
            None => source.selected_track.and_then(|id| source.index_of(id)),
        };
        if let Some(index) = index {
            table.set_selected_row(index, cx);
            table.scroll_to_row(index, cx);
        } else if selected.is_some() {
            table.clear_selection(cx);
        }
        cx.notify();
    }
}

impl TableDelegate for Playlist {
    fn rows_count(&self, _: &App) -> usize {
        self.visible.len()
    }

    fn columns_count(&self, _: &App) -> usize {
        self.columns.len()
    }

    fn column(&self, col: usize, _: &App) -> Column {
        self.columns[col].clone()
    }

    fn render_th(
        &mut self,
        col: usize,
        _: &mut Window,
        cx: &mut Context<TableState<Self>>,
    ) -> impl IntoElement {
        let column = &self.columns[col];
        if column.key == "marked" {
            return h_flex().w_full().justify_center().child(self.mark_all(cx));
        }
        h_flex().w_full().child(column.name.clone())
    }

    fn move_column(
        &mut self,
        from: usize,
        to: usize,
        _: &mut Window,
        _: &mut Context<TableState<Self>>,
    ) {
        let column = self.columns.remove(from);
        self.columns.insert(to, column);
    }

    fn perform_multi_sort(
        &mut self,
        columns: &[(SharedString, ColumnSort)],
        window: &mut Window,
        cx: &mut Context<TableState<Self>>,
    ) {
        self.sort = columns.to_vec();
        // 在 Kit 完成本次更新后，按曲目身份重新映射选中行，不重复借用 TableState。
        cx.defer_in(window, |table, _, cx| Self::rebuild(table, cx));
    }

    fn render_tr(
        &mut self,
        row: usize,
        _: &mut Window,
        cx: &mut Context<TableState<Self>>,
    ) -> Stateful<Div> {
        div().id(("row", row)).when(
            matches!(self.visible.get(row), Some(Row::Header { .. })),
            |line| line.bg(cx.theme().secondary),
        )
    }

    fn render_td(
        &mut self,
        row: usize,
        col: usize,
        _: &mut Window,
        cx: &mut Context<TableState<Self>>,
    ) -> impl IntoElement {
        let key = self.columns[col].key.clone();
        let cell = h_flex().size_full().items_center().min_w_0();
        let id = match &self.visible[row] {
            Row::Header {
                key: group,
                count,
                collapsed,
            } => {
                return match key.as_ref() {
                    "title" => {
                        let group = group.clone();
                        cell.child(
                            GridGroupHeader::new(format!("group-{group}"), group.clone(), *count)
                                .collapsed(*collapsed)
                                .tab_stop(false)
                                .on_click(cx.listener(move |table, _, window, cx| {
                                    Self::fold(table, group.clone(), window, cx)
                                })),
                        )
                    }
                    "duration" => cell
                        .text_xs()
                        .text_color(cx.theme().muted_foreground)
                        .child(self.group_duration(group)),
                    _ => cell,
                }
                .into_any_element();
            }
            Row::Item(id) => *id,
        };
        if key == "marked" {
            return cell
                .justify_center()
                .child(self.mark(id, cx))
                .into_any_element();
        }
        if let Some(edit) = self
            .edit
            .as_ref()
            .filter(|edit| edit.id == id && edit.key == key)
        {
            return cell.child(edit.editor.clone()).into_any_element();
        }
        let track = &self.tracks[id];
        let value = track.text(&key);
        let text = div()
            .min_w_0()
            .text_sm()
            .text_ellipsis()
            .child(value.clone());
        let content = match key.as_ref() {
            "title" => cell
                .when(self.group_by.is_some(), |cell| cell.pl(px(20.)))
                .when(self.group_by.is_none(), |cell| {
                    cell.gap_3().child(
                        div()
                            .text_xs()
                            .w(px(20.))
                            .text_color(cx.theme().muted_foreground)
                            .child(format!("{:02}", row + 1)),
                    )
                })
                .child(text.font_weight(gpui_semi::styles::EMPHASIS)),
            "genre" => {
                let color = match track.genre.as_ref() {
                    "爵士" => SemanticColor::Warning,
                    "古典" => SemanticColor::Neutral,
                    "电子" => SemanticColor::Info,
                    "民谣" => SemanticColor::Success,
                    _ => SemanticColor::Primary,
                };
                cell.overflow_hidden()
                    .child(SemiTag::new(track.genre.clone()).color(color))
            }
            _ => cell.child(text),
        };
        content
            .id((key.clone(), id))
            .test_support()
            .aria_value(value)
            .when(
                self.selected_track == Some(id) && self.active_key == key,
                |cell| cell.border_b_2().border_color(cx.theme().primary),
            )
            .cursor_text()
            .on_click(cx.listener(move |table, event: &ClickEvent, window, cx| {
                table.delegate_mut().active_key = key.clone();
                if event.click_count() == 2 {
                    cx.stop_propagation();
                    Self::begin_edit(table, id, key.clone(), window, cx);
                }
                cx.notify();
            }))
            .into_any_element()
    }

    fn cell_label(&self, row: usize, col: usize, _: &App) -> Option<SharedString> {
        match self.visible.get(row)? {
            Row::Item(id) => Some(self.tracks[*id].text(&self.columns[col].key)),
            Row::Header { key, count, .. } if col == 0 => {
                Some(format!("分组 {key}，共 {count} 首").into())
            }
            Row::Header { key, .. } if self.columns[col].key == "duration" => {
                Some(self.group_duration(key))
            }
            Row::Header { .. } => None,
        }
    }

    fn cell_text(&self, row: usize, col: usize, cx: &App) -> String {
        self.cell_label(row, col, cx)
            .unwrap_or_default()
            .to_string()
    }

    fn render_empty(
        &mut self,
        _: &mut Window,
        cx: &mut Context<TableState<Self>>,
    ) -> impl IntoElement {
        v_flex()
            .id("grid-empty")
            .test_support()
            .role(Role::Status)
            .aria_label("没有找到匹配的曲目")
            .size_full()
            .items_center()
            .justify_center()
            .gap_2()
            .text_color(cx.theme().muted_foreground)
            .child(Icon::new(gpui_kit::assets::IconName::SearchX).large())
            .child("没有找到匹配的曲目")
            .child(div().text_xs().child("清空搜索条件以查看全部曲目"))
    }
}

pub(super) struct Grid {
    table: Entity<TableState<Playlist>>,
    filter: Entity<InputState>,
    stripes: bool,
    compact: bool,
    _subscriptions: [Subscription; 4],
}

impl Grid {
    fn title_width(window: &Window) -> Pixels {
        if window.viewport_size().width < px(860.) {
            px(156.)
        } else {
            px(216.)
        }
    }

    pub(super) fn new(window: &mut Window, cx: &mut Context<Gallery>) -> Self {
        let filter = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder("搜索曲名、艺人、专辑或风格")
                .clean_on_escape()
        });
        let table = cx.new(|cx| {
            TableState::new(Playlist::new(Self::title_width(window)), window, cx)
                .col_selectable(false)
                .multi_sort(true)
                .loop_selection(false)
        });
        let search = cx.subscribe(&filter, |gallery, field, event: &InputEvent, cx| {
            if let InputEvent::Change = event {
                let query = field.read(cx).value().trim().to_lowercase();
                gallery.grid.table.update(cx, |table, cx| {
                    table.delegate_mut().query = query;
                    Playlist::rebuild(table, cx);
                });
                cx.notify();
            }
        });
        let selection = cx.subscribe(&table, |_, table, event: &TableEvent, cx| match event {
            TableEvent::SelectRow(row) => table.update(cx, |state, cx| {
                let source = state.delegate_mut();
                source.selected_track = source.item_at(*row);
                cx.notify();
            }),
            TableEvent::ClearSelection => table.update(cx, |state, cx| {
                let source = state.delegate_mut();
                // 只有可见行被主动取消选择时才清空记录；隐藏的行可在重新显示时恢复。
                if source
                    .selected_track
                    .and_then(|id| source.index_of(id))
                    .is_some()
                {
                    source.selected_track = None;
                    cx.notify();
                }
            }),
            _ => {}
        });
        let status = cx.observe(&table, |_, _, cx| cx.notify());
        let resize = cx.observe_window_bounds(window, |this, window, cx| {
            let width = Self::title_width(window);
            let table = &this.grid.table;
            let current = table.read(cx);
            let initial = current.delegate().columns[0].width;
            if width == initial || current.col_width(0) != Some(initial) {
                return;
            }
            table.update(cx, |table, cx| {
                // Kit 刷新列布局时会重建所有宽度，保留其余列的手动调整。
                for i in 1..table.delegate().columns.len() {
                    if let Some(width) = table.col_width(i) {
                        table.delegate_mut().columns[i].width = width;
                    }
                }
                table.delegate_mut().columns[0].width = width;
                table.refresh(cx);
                cx.notify();
            });
        });
        Self {
            table,
            filter,
            stripes: false,
            compact: false,
            _subscriptions: [search, selection, status, resize],
        }
    }
}

impl Grid {
    fn grouping_controls(&self, cx: &App) -> Div {
        let playlist = self.table.read(cx).delegate();
        let group = playlist.group_by;
        let name = GROUPS.iter().find(|(key, _)| *key == group).unwrap().1;
        let table = self.table.clone();
        let picker = Button::new("grid-group")
            .light(
                if group.is_some() {
                    ButtonKind::Primary
                } else {
                    ButtonKind::Tertiary
                },
                cx,
            )
            .icon(gpui_kit::assets::IconName::Layers)
            .label(name)
            .semi_dropdown(PopupPlacement::BelowStart, move |mut menu, _, _| {
                for (key, label) in GROUPS {
                    let table = table.clone();
                    menu = menu.item(PopupMenuItem::new(label).checked(key == group).on_click(
                        move |_, window, cx| {
                            table.update(cx, |table, cx| {
                                Playlist::change_group(table, key, window, cx)
                            });
                        },
                    ));
                }
                menu
            });
        h_flex()
            .gap_2()
            .child(picker)
            .when(group.is_some(), |tools| {
                let collapse = playlist.headers().any(|(_, collapsed)| !collapsed);
                let table = self.table.clone();
                tools.child(
                    Button::new("grid-fold-all")
                        .light(ButtonKind::Tertiary, cx)
                        .label(if collapse {
                            "全部收起"
                        } else {
                            "全部展开"
                        })
                        .disabled(playlist.matches == 0)
                        .on_click(move |_, window, cx| {
                            table.update(cx, |table, cx| {
                                Playlist::finish_before_grouping(table, window, cx);
                                let source = table.delegate_mut();
                                if let Some(group) = source.group_by {
                                    // 刚提交的分组字段可能创建新组，不能沿用上一次渲染的标题。
                                    let keys = source
                                        .tracks
                                        .iter()
                                        .filter(|track| track.matches(&source.query))
                                        .map(|track| track.text(group));
                                    source.groups.set_all(keys, collapse);
                                }
                                Playlist::rebuild(table, cx);
                            });
                        }),
                )
            })
    }

    fn status(&self, cx: &App) -> Div {
        let state = self.table.read(cx);
        let source = state.delegate();
        let count = if source.group_by.is_some() {
            format!("{} 组 · {} 首", source.headers().count(), source.matches)
        } else {
            format!("共 {} 首", source.matches)
        };
        let error = source
            .edit
            .as_ref()
            .and_then(|edit| edit.editor.read(cx).error())
            .or(source.message.as_ref());
        let selected = state.selected_row().and_then(|row| source.item_at(row));
        let text = if let Some(error) = error {
            error.clone()
        } else if source.edit.is_some() {
            "Enter 保存 · Esc 取消 · Tab 切换单元格".into()
        } else if let Some(id) = selected {
            let track = &source.tracks[id];
            format!("已选中《{}》 · {} · 空格勾选", track.title, track.artist).into()
        } else {
            "双击单元格编辑 · Shift + 点击表头箭头组合排序".into()
        };
        let table = self.table.clone();
        h_flex()
            .w_full()
            .h(px(26.))
            .flex_none()
            .gap_3()
            .text_sm()
            .text_color(cx.theme().muted_foreground)
            .child(
                div()
                    .id("grid-count")
                    .test_support()
                    .role(Role::Label)
                    .aria_label(count.clone())
                    .flex_none()
                    .child(count),
            )
            .child(
                div()
                    .id("grid-status")
                    .test_support()
                    .role(if error.is_some() {
                        Role::Alert
                    } else {
                        Role::Status
                    })
                    .aria_label(text.clone())
                    .flex_1()
                    .min_w_0()
                    .text_ellipsis()
                    .when(error.is_some(), |label| label.text_color(cx.theme().danger))
                    .child(text),
            )
            .when(selected.is_some() && source.edit.is_none(), |bar| {
                bar.child(
                    Button::new("grid-edit")
                        .small()
                        .borderless(ButtonKind::Primary, cx)
                        .icon(gpui_kit::assets::IconName::Pencil)
                        .label("编辑 · F2")
                        .on_click(move |_, window, cx| {
                            table.update(cx, |table, cx| {
                                Playlist::activate(table, false, window, cx)
                            })
                        }),
                )
            })
    }
}

impl Gallery {
    pub(super) fn render_grid(&self, window: &Window, cx: &Context<Self>) -> Div {
        let grid = &self.grid;
        let tools = h_flex()
            .w_full()
            .gap_x_3()
            .gap_y_2()
            .flex_wrap()
            .child(
                div().w(px(244.)).child(Filled::new(
                    Input::new(&grid.filter)
                        .id("grid-search")
                        .aria_label("搜索音乐库")
                        .prefix(Icon::new(IconName::Search).small())
                        .cleanable(true),
                )),
            )
            .child(grid.grouping_controls(cx))
            .child(
                h_flex()
                    .gap_4()
                    .child(
                        Checkbox::new("grid-tristate")
                            .label("三态勾选")
                            .checked(grid.table.read(cx).delegate().three_state)
                            .on_change(cx.listener(|this, checked: &bool, _, cx| {
                                this.grid.table.update(cx, |table, cx| {
                                    let source = table.delegate_mut();
                                    source.three_state = *checked;
                                    if !checked {
                                        for track in &mut source.tracks {
                                            track.marked.get_or_insert(false);
                                        }
                                    }
                                    cx.notify();
                                });
                            })),
                    )
                    .child(
                        Checkbox::new("grid-stripes")
                            .label("斑马纹")
                            .checked(grid.stripes)
                            .on_change(cx.listener(|this, checked: &bool, _, cx| {
                                this.grid.stripes = *checked;
                                cx.notify();
                            })),
                    )
                    .child(
                        Checkbox::new("grid-compact")
                            .label("紧凑行高")
                            .checked(grid.compact)
                            .on_change(cx.listener(|this, checked: &bool, _, cx| {
                                this.grid.compact = *checked;
                                cx.notify();
                            })),
                    ),
            )
            .child(
                Button::new("grid-add")
                    .small()
                    .light(ButtonKind::Primary, cx)
                    .icon(gpui_kit::assets::IconName::Plus)
                    .label("新增曲目")
                    .on_click(cx.listener(|this, _, window, cx| this.grid.add_track(window, cx))),
            );
        let table = grid.table.clone();
        let body = div()
            .flex_1()
            .min_h_0()
            .capture_action(cx.listener(|this, _: &SelectPrevColumn, window, cx| {
                this.grid.move_field(false, window, cx);
            }))
            .capture_action(cx.listener(|this, _: &SelectNextColumn, window, cx| {
                this.grid.move_field(true, window, cx);
            }))
            .on_key_down(move |event: &KeyDownEvent, window, cx| {
                let key = &event.keystroke;
                if !key.modifiers.modified()
                    && matches!(key.key.as_str(), "f2" | "enter" | "space")
                    && table.read(cx).focus_handle(cx).is_focused(window)
                {
                    table.update(cx, |table, cx| {
                        Playlist::activate(table, key.key == "space", window, cx)
                    });
                    cx.stop_propagation();
                }
            })
            .child(
                SemiDataGrid::new(&grid.table)
                    .accessibility_label("音乐库")
                    .striped(grid.stripes)
                    .compact(grid.compact),
            );
        v_flex()
            .flex_1()
            .min_h_0()
            .p_3()
            .gap_3()
            .when(window.viewport_size().height < px(560.), |body| {
                body.gap_2().pb_1()
            })
            .child(tools)
            .child(body)
            .child(grid.status(cx))
    }
}
