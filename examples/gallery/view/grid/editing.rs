//! 编辑会话绑定原始记录和列键。排序、过滤和拖动列不会改变写入目标。

use super::{Grid, Playlist, Row, Track};
use gpui_kit::component::{input::InputState, table::TableState};
use gpui_kit::*;
use gpui_semi::{GridCellEditor, GridCheckBox, GridEditEvent};

type Table = TableState<Playlist>;

pub(super) struct Editing {
    pub(super) id: usize,
    pub(super) key: SharedString,
    pub(super) editor: Entity<GridCellEditor>,
    _subscription: Subscription,
}

impl Grid {
    pub(super) fn add_track(&self, window: &mut Window, cx: &mut App) {
        self.table.update(cx, |table, cx| {
            // 工具栏按钮不会主动夺走输入焦点，新建前必须先结束当前单元格的编辑。
            if let Some(edit) = &table.delegate().edit {
                let editor = edit.editor.clone();
                Playlist::edit_action(table, &editor, &GridEditEvent::Commit, window, cx);
                if table.delegate().edit.is_some() {
                    return;
                }
            }
            // 新记录必须可见，清除旧搜索并只展开它所在的组。
            self.filter
                .update(cx, |field, cx| field.set_value("", window, cx));
            table.clear_selection(cx);
            let source = table.delegate_mut();
            let id = source.tracks.len();
            let track = Track::draft(id + 1);
            source.query.clear();
            source.selected_track = Some(id);
            if let Some(group) = source.group_by {
                source.groups.set_collapsed(track.text(group), false);
            }
            source.tracks.push(track);
            Playlist::rebuild(table, cx);
            Playlist::begin_edit(table, id, "title".into(), window, cx);
        });
    }

    // 数据行切换当前字段，标题行则用左右键收起和展开。输入框保留原生光标行为。
    pub(super) fn move_field(&self, right: bool, window: &mut Window, cx: &mut App) {
        if !self.table.read(cx).focus_handle(cx).is_focused(window) {
            return;
        }
        self.table.update(cx, |table, cx| {
            let Some(row) = table.selected_row() else {
                return;
            };
            let source = table.delegate_mut();
            match source.visible.get(row) {
                Some(Row::Header { key, collapsed, .. }) if *collapsed == right => {
                    let key = key.clone();
                    Playlist::fold(table, key, window, cx);
                }
                Some(Row::Item(_)) => {
                    let Some(col) = source
                        .columns
                        .iter()
                        .position(|column| column.key == source.active_key)
                    else {
                        return;
                    };
                    let next = if right {
                        col + 1
                    } else {
                        col.saturating_sub(1)
                    };
                    if let Some(column) =
                        source.columns.get(next).filter(|column| column.selectable)
                    {
                        source.active_key = column.key.clone();
                        table.scroll_to_col(next, cx);
                        cx.notify();
                    }
                }
                _ => {}
            }
        });
        cx.stop_propagation();
    }
}

impl Playlist {
    pub(super) fn finish_before_grouping(
        table: &mut Table,
        window: &mut Window,
        cx: &mut Context<Table>,
    ) {
        let source = table.delegate_mut();
        if source.edit.is_none() {
            return;
        }
        // 工具栏可能保留输入焦点。先按失焦策略结束草稿，在分组操作后统一重建一次可见行。
        source.apply_draft(GridEditEvent::Blur, cx);
        table.focus_handle(cx).focus(window, cx);
    }

    pub(super) fn activate(
        table: &mut Table,
        mark: bool,
        window: &mut Window,
        cx: &mut Context<Table>,
    ) {
        if table.delegate().visible.is_empty() || table.delegate().edit.is_some() {
            return;
        }
        let row = table.selected_row().unwrap_or_else(|| {
            table.set_selected_row(0, cx);
            table.scroll_to_row(0, cx);
            0
        });
        match table.delegate().visible.get(row) {
            Some(Row::Header { key, .. }) => Self::fold(table, key.clone(), window, cx),
            Some(Row::Item(id)) if mark => {
                let id = *id;
                let source = table.delegate_mut();
                let value = &mut source.tracks[id].marked;
                *value = GridCheckBox::next_value(*value, source.three_state);
                cx.notify();
            }
            Some(Row::Item(id)) => {
                let key = table.delegate().active_key.clone();
                Self::begin_edit(table, *id, key, window, cx);
            }
            None => {}
        }
    }

    pub(super) fn begin_edit(
        table: &mut Table,
        id: usize,
        key: SharedString,
        window: &mut Window,
        cx: &mut Context<Table>,
    ) {
        if table.delegate().edit.is_some() {
            return;
        }
        let source = table.delegate();
        let Some(row) = source.index_of(id) else {
            return;
        };
        let Some(col) = source.columns.iter().position(|column| column.key == key) else {
            return;
        };
        let label = format!("编辑{}", source.columns[col].name);
        let value = source.tracks[id].text(&key);
        let editor = cx.new(|cx| {
            let editor = if key == "year" {
                // 只在写回时检查四位年份，避免输入框失焦时按上下限静默更正草稿。
                let input = cx.new(|cx| InputState::new(window, cx).default_value(value).step(1.));
                GridCellEditor::number("grid-editor", input, cx)
            } else {
                GridCellEditor::new("grid-editor", value, window, cx)
            };
            editor.accessibility_label(label)
        });
        let subscription = cx.subscribe_in(&editor, window, Self::edit_action);
        table.set_selected_row(row, cx);
        // Kit 会保留完全可见的行，并把只露出一部分的行滚动到视口内。
        table.scroll_to_row(row, cx);
        table.scroll_to_col(col, cx);
        let source = table.delegate_mut();
        source.active_key = key.clone();
        source.message = None;
        source.edit = Some(Editing {
            id,
            key,
            editor: editor.clone(),
            _subscription: subscription,
        });
        editor.update(cx, |field, cx| field.focus(window, cx));
        cx.notify();
    }

    fn edit_action(
        table: &mut Table,
        editor: &Entity<GridCellEditor>,
        event: &GridEditEvent,
        window: &mut Window,
        cx: &mut Context<Table>,
    ) {
        let source = table.delegate_mut();
        let Some(edit) = source.edit.as_ref().filter(|e| &e.editor == editor) else {
            return; // 旧输入框延迟送达的失焦不能提交下一格。
        };
        if *event == GridEditEvent::ErrorCleared {
            cx.notify();
            return;
        }
        let (id, key) = (edit.id, edit.key.clone());
        let changed = source.apply_draft(*event, cx);
        if source.edit.is_some() {
            return;
        }
        if changed {
            Self::rebuild(table, cx);
        }
        if matches!(event, GridEditEvent::Next | GridEditEvent::Previous)
            && let Some((next_id, next_key)) =
                table
                    .delegate()
                    .adjacent(id, &key, *event == GridEditEvent::Next)
        {
            Self::begin_edit(table, next_id, next_key, window, cx);
            return;
        }
        if *event != GridEditEvent::Blur {
            table.focus_handle(cx).focus(window, cx);
        }
        cx.notify();
    }

    fn apply_draft(&mut self, event: GridEditEvent, cx: &mut Context<Table>) -> bool {
        let Some(edit) = &self.edit else { return false };
        let id = edit.id;
        let key = edit.key.as_ref();
        let value = edit.editor.read(cx).value(cx);
        let previous = self.tracks[id].text(key);
        let changed = event != GridEditEvent::Cancel && value != previous;
        if changed {
            match self.tracks[id].edit(key, &value) {
                Err(message) if event != GridEditEvent::Blur => {
                    edit.editor
                        .update(cx, |edit, cx| edit.set_error(message, cx));
                    cx.notify();
                    return false;
                }
                Err(message) => self.message = Some(format!("未保存，{message}").into()),
                Ok(()) if self.group_by == Some(key) => {
                    let destination = self.tracks[id].text(key);
                    if destination != previous {
                        self.groups.set_collapsed(destination, false);
                    }
                }
                Ok(()) => {}
            }
        }
        self.edit = None;
        changed
    }

    fn adjacent(
        &self,
        id: usize,
        key: &SharedString,
        forward: bool,
    ) -> Option<(usize, SharedString)> {
        let row = self.index_of(id)?;
        let col = self.columns.iter().position(|column| column.key == *key)?;
        let last = self.columns.iter().rposition(|column| column.selectable)?;
        let (next, column) = match (forward, col) {
            (true, i) if i < last => (id, i + 1),
            (false, i) if i > 0 => (id, i - 1),
            (true, _) => (self.visible[row + 1..].iter().find_map(Self::item_id)?, 0),
            (false, _) => (
                self.visible[..row].iter().rev().find_map(Self::item_id)?,
                last,
            ),
        };
        Some((next, self.columns[column].key.clone()))
    }
}
