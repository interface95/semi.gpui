//! 在表格中分离勾选状态和当前行焦点，适用于数据行和表头。

use gpui_kit::component::{Disableable as _, checkbox::Checkbox};
use gpui_kit::{App, ElementId, IntoElement, RenderOnce, SharedString, Window};

type Handler = Box<dyn Fn(&Option<bool>, &mut Window, &mut App)>;

/// 可复用的勾选单元格。`None` 表示不确定或部分勾选。
/// 在 `render_td` 中按记录 ID 更新选项，在 `render_th` 中传入同一范围的值做全选。
#[derive(IntoElement)]
pub struct GridCheckBox {
    checkbox: Checkbox,
    value: Option<bool>,
    three_state: bool,
    on_change: Option<Handler>,
}

impl GridCheckBox {
    pub fn new(id: impl Into<ElementId>, value: Option<bool>) -> Self {
        Self {
            checkbox: Checkbox::new(id)
                .checked(value == Some(true))
                .indeterminate(value.is_none()),
            value,
            three_state: false,
            on_change: None,
        }
    }

    /// 全选框只汇总传入的记录，空集合禁用。部分勾选时点击可全选。
    pub fn select_all(
        id: impl Into<ElementId>,
        values: impl IntoIterator<Item = Option<bool>>,
    ) -> Self {
        let mut values = values.into_iter();
        let Some(first) = values.next() else {
            let mut empty = Self::new(id, Some(false));
            empty.checkbox = empty.checkbox.disabled(true);
            return empty;
        };
        let value = if values.all(|value| value == first) {
            first
        } else {
            None
        };
        Self::new(id, value)
    }

    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.checkbox = self.checkbox.accessibility_label(label);
        self
    }

    /// 开启后按未勾选、勾选、不确定的顺序循环。关闭时保留普通复选框的两态操作。
    pub fn three_state(mut self, enabled: bool) -> Self {
        self.three_state = enabled;
        self
    }

    /// 表格自身处理空格键时，可让 Tab 直接离开整组行内勾选框。
    pub fn tab_stop(mut self, enabled: bool) -> Self {
        self.checkbox = self.checkbox.tab_stop(enabled);
        self
    }

    /// 鼠标点击和表格的键盘操作共用同一套二态或三态切换规则。
    pub fn next_value(current: Option<bool>, three_state: bool) -> Option<bool> {
        match (current, three_state) {
            (Some(true), true) => None,
            (None, true) | (Some(true), false) => Some(false),
            _ => Some(true),
        }
    }

    pub fn on_change(
        mut self,
        handler: impl Fn(&Option<bool>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_change = Some(Box::new(handler));
        self
    }
}

impl RenderOnce for GridCheckBox {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Some(handler) = self.on_change else {
            return self.checkbox.disabled(true);
        };
        self.checkbox.on_change(move |_, window, cx| {
            cx.stop_propagation();
            let next = Self::next_value(self.value, self.three_state);
            handler(&next, window, cx);
        })
    }
}
