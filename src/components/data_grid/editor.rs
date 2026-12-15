//! 用于表格单元格的单行编辑器。每次开始编辑时新建实体，并在宿主中保留记录 ID
//! 和列键。宿主订阅 [`GridEditEvent`] 并校验草稿，只有校验成功才写回原记录。
//! 切换单元格时，处理事件前应核对来源实体，避免将旧编辑器的失焦事件应用到新草稿。
//!
//! 下面演示单个字段的会话。将 `Title::editing` 中的实体放在当前单元格，保留订阅直到编辑结束。
//!
//! ```no_run
//! use gpui_kit::*;
//! use gpui_semi::{GridCellEditor, GridEditEvent};
//!
//! struct Title {
//!     value: SharedString,
//!     editing: Option<(Entity<GridCellEditor>, Subscription)>,
//! }
//!
//! impl Title {
//!     fn begin(&mut self, window: &mut Window, cx: &mut Context<Self>) {
//!         let field = cx.new(|cx| GridCellEditor::new("title", self.value.clone(), window, cx));
//!         let listener = cx.subscribe(&field, |this, field, event: &GridEditEvent, cx| {
//!             if !this.editing.as_ref().is_some_and(|(current, _)| *current == field) {
//!                 return;
//!             }
//!             match event {
//!                 GridEditEvent::ErrorCleared => return,
//!                 GridEditEvent::Cancel | GridEditEvent::Blur => {}
//!                 GridEditEvent::Commit | GridEditEvent::Next | GridEditEvent::Previous => {
//!                     let draft = field.read(cx).value(cx);
//!                     if draft.trim().is_empty() {
//!                         field.update(cx, |editor, cx| editor.set_error("曲名不能为空", cx));
//!                         return;
//!                     }
//!                     this.value = draft;
//!                 }
//!             }
//!             this.editing = None;
//!             cx.notify();
//!         });
//!         field.update(cx, |editor, cx| editor.focus(window, cx));
//!         self.editing = Some((field, listener));
//!         cx.notify();
//!     }
//! }
//! ```

use crate::{FieldAppearance, NumericUpDown};
use gpui_kit::component::{
    ActiveTheme as _, Sizable as _,
    input::{Enter, Escape, IndentInline, Input, InputEvent, InputState, OutdentInline},
};
use gpui_kit::*;

#[cfg(test)]
#[path = "editor/tests.rs"]
mod tests;

/// 由宿主决定是否提交、结束或切换单元格。取消和失焦不会自行改写数据。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GridEditEvent {
    /// 回车。
    Commit,
    /// Esc。
    Cancel,
    /// Tab。
    Next,
    /// Shift + Tab。
    Previous,
    /// 输入框失去焦点，例如用户选择了另一行或宿主主动转移了焦点。
    Blur,
    /// 修改过无效草稿，旧的校验提示已清除。
    ErrorCleared,
}

/// 一个编辑会话共用一个 Kit 输入框。可直接作为 `TableDelegate::render_td` 的子元素。
pub struct GridCellEditor {
    id: ElementId,
    label: SharedString,
    input: Entity<InputState>,
    numeric: bool,
    error: Option<SharedString>,
    _events: Subscription,
}

impl EventEmitter<GridEditEvent> for GridCellEditor {}

impl GridCellEditor {
    pub fn new(
        id: impl Into<ElementId>,
        value: impl Into<SharedString>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let input = cx.new(|cx| InputState::new(window, cx).default_value(value));
        Self::with_state(id.into(), input, false, cx)
    }

    /// 在单元格中使用数字步进器。每次编辑传入新的草稿状态，可通过其
    /// `step`、`min` 和 `max` 控制步进，提交仍由宿主校验。
    pub fn number(
        id: impl Into<ElementId>,
        input: Entity<InputState>,
        cx: &mut Context<Self>,
    ) -> Self {
        Self::with_state(id.into(), input, true, cx)
    }

    fn with_state(
        id: ElementId,
        input: Entity<InputState>,
        numeric: bool,
        cx: &mut Context<Self>,
    ) -> Self {
        let events = cx.subscribe(&input, |this, _, event: &InputEvent, cx| match event {
            InputEvent::Blur => cx.emit(GridEditEvent::Blur),
            InputEvent::Change if this.error.take().is_some() => {
                cx.emit(GridEditEvent::ErrorCleared);
                cx.notify();
            }
            _ => {}
        });
        Self {
            id,
            label: "编辑单元格".into(),
            input,
            numeric,
            error: None,
            _events: events,
        }
    }

    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }

    /// 编辑开始时聚焦并全选，便于直接输入新值。
    pub fn focus(&self, window: &mut Window, cx: &mut App) {
        self.input.update(cx, |input, cx| {
            input.focus(window, cx);
            input.select_all(window, cx);
        });
    }

    /// 获取当前草稿，包含尚未通过校验的输入。
    pub fn value(&self, cx: &App) -> SharedString {
        self.input.read(cx).value()
    }

    pub fn error(&self) -> Option<&SharedString> {
        self.error.as_ref()
    }

    /// 保留无效草稿并标红，下一次输入会清除旧提示。
    pub fn set_error(&mut self, message: impl Into<SharedString>, cx: &mut Context<Self>) {
        self.error = Some(message.into());
        cx.notify();
    }
}

impl Render for GridCellEditor {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let label = match &self.error {
            Some(error) => format!("{}，{error}", self.label).into(),
            None => self.label.clone(),
        };
        let border = if self.error.is_some() {
            cx.theme().danger
        } else {
            cx.theme().ring
        };
        let input = if self.numeric {
            NumericUpDown::new(self.id.clone(), &self.input)
                .small()
                .accessibility_label(label)
                .appearance(FieldAppearance::Plain)
                .into_any_element()
        } else {
            Input::new(&self.input)
                .id(self.id.clone())
                .small()
                .aria_label(label)
                .appearance(false)
                .focus_bordered(false)
                .into_any_element()
        };
        // 监听输入框处理后向上冒泡的命令，保留输入法选词、光标移动和原生撤销。
        div()
            .w_full()
            .min_w_0()
            .rounded(cx.theme().radius)
            .border_1()
            .border_color(border)
            .bg(cx.theme().background)
            .on_action(cx.listener(|_, _: &Enter, _, cx| cx.emit(GridEditEvent::Commit)))
            .on_action(cx.listener(|_, _: &Escape, _, cx| cx.emit(GridEditEvent::Cancel)))
            .on_action(cx.listener(|_, _: &IndentInline, _, cx| cx.emit(GridEditEvent::Next)))
            .on_action(cx.listener(|_, _: &OutdentInline, _, cx| cx.emit(GridEditEvent::Previous)))
            .child(input)
    }
}
