//! 按业务键分组已经过滤和排序的记录。把扁平化的结果作为表格的可见行，
//! 在固定列绘制 [`GridGroupHeader`]，在数据行继续使用宿主的单元格。
//!
//! ```
//! use gpui_semi::{GridGroups, GridRow};
//!
//! let mut groups = GridGroups::default();
//! groups.set_collapsed("已完成", true);
//! let state = ["待办", "已完成", "待办"];
//! let rows = groups.rows(0..state.len(), |id| state[*id]);
//! assert_eq!(rows, [
//!     GridRow::Header { key: "待办", count: 2, collapsed: false },
//!     GridRow::Item(0),
//!     GridRow::Item(2),
//!     GridRow::Header { key: "已完成", count: 1, collapsed: true },
//! ]);
//! ```

use crate::styles::EMPHASIS;
use gpui_kit::base::Button;
use gpui_kit::component::{ActiveTheme as _, Icon, IconName, Sizable as _};
use gpui_kit::{
    App, ClickEvent, ElementId, InteractiveElement as _, IntoElement, ParentElement as _,
    RenderOnce, SharedString, StatefulInteractiveElement as _, Styled as _, Window, div, px,
};
use std::collections::{HashMap, HashSet};
use std::hash::Hash;

#[cfg(test)]
#[path = "grouping/tests.rs"]
mod tests;

/// 标题和记录共享同一张虚拟表格。建议让 `R` 使用稳定的记录 ID，避免排序后编辑错行。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GridRow<K, R> {
    /// `count` 是过滤后匹配该组的记录数，收起后仍保留。
    Header {
        key: K,
        count: usize,
        collapsed: bool,
    },
    Item(R),
}

/// 按分组键记录折叠状态，重建可见行后仍然有效。默认展开所有组。
/// 如果支持不同的分组列，可以把列名也放入 `K`，或者为每列保留独立状态。
#[derive(Debug, Clone)]
pub struct GridGroups<K> {
    collapsed: HashSet<K>,
}

impl<K> Default for GridGroups<K> {
    fn default() -> Self {
        Self {
            collapsed: HashSet::new(),
        }
    }
}

impl<K: Eq + Hash> GridGroups<K> {
    pub fn is_collapsed(&self, key: &K) -> bool {
        self.collapsed.contains(key)
    }

    pub fn set_collapsed(&mut self, key: K, collapsed: bool) {
        if collapsed {
            self.collapsed.insert(key);
        } else {
            self.collapsed.remove(&key);
        }
    }

    /// 返回切换后的折叠状态。
    pub fn toggle(&mut self, key: K) -> bool {
        let collapsed = !self.is_collapsed(&key);
        self.set_collapsed(key, collapsed);
        collapsed
    }

    /// 只修改传入的组，保留暂时被过滤掉的其他组的状态。
    pub fn set_all(&mut self, keys: impl IntoIterator<Item = K>, collapsed: bool) {
        for key in keys {
            self.set_collapsed(key, collapsed);
        }
    }

    /// 保持分组首次出现的顺序和组内记录顺序。每条记录只取一次键，
    /// 折叠组只累计数量，不需要克隆记录。
    pub fn rows<R>(
        &self,
        items: impl IntoIterator<Item = R>,
        mut key: impl FnMut(&R) -> K,
    ) -> Vec<GridRow<K, R>>
    where
        K: Clone,
    {
        let mut indices = HashMap::new();
        let mut groups = Vec::new();
        let mut visible = 0;
        for item in items {
            let index = indices.entry(key(&item)).or_insert_with_key(|key| {
                let index = groups.len();
                let members = (!self.is_collapsed(key)).then(Vec::new);
                groups.push((key.clone(), 0, members));
                index
            });
            let (_, count, members) = &mut groups[*index];
            *count += 1;
            if let Some(members) = members {
                members.push(item);
                visible += 1;
            }
        }

        let mut rows = Vec::with_capacity(groups.len() + visible);
        for (key, count, members) in groups {
            rows.push(GridRow::Header {
                key,
                count,
                collapsed: members.is_none(),
            });
            if let Some(members) = members {
                rows.extend(members.into_iter().map(GridRow::Item));
            }
        }
        rows
    }
}

/// 填满单元格的分组按钮，支持单击、Enter 和空格。标题过长时省略末尾文字，
/// 读屏器始终能读取完整标题、数量和展开状态。宿主在回调里更新 [`GridGroups`] 并重建行。
#[derive(IntoElement)]
pub struct GridGroupHeader {
    button: Button,
    label: SharedString,
    count: usize,
    collapsed: bool,
}

impl GridGroupHeader {
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>, count: usize) -> Self {
        Self {
            button: Button::new(id),
            label: label.into(),
            count,
            collapsed: false,
        }
    }

    pub fn collapsed(mut self, collapsed: bool) -> Self {
        self.collapsed = collapsed;
        self
    }

    /// 由表格代理处理方向键与折叠操作时，可跳过行内的 Tab 焦点。
    pub fn tab_stop(mut self, enabled: bool) -> Self {
        self.button = self.button.tab_stop(enabled);
        self
    }

    /// 激活分组时拦截点击，避免父级表格同时选中标题行或开启编辑。
    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.button = self.button.on_click(move |event, window, cx| {
            cx.stop_propagation();
            handler(event, window, cx);
        });
        self
    }
}

impl RenderOnce for GridGroupHeader {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let chevron = if self.collapsed {
            IconName::ChevronRight
        } else {
            IconName::ChevronDown
        };
        self.button
            .accessibility_label(format!("{} ({})", self.label, self.count))
            .aria_expanded(!self.collapsed)
            .size_full()
            .min_w_0()
            .overflow_hidden()
            .justify_start()
            .gap_1p5()
            .rounded(theme.radius)
            .cursor_pointer()
            .text_sm()
            .text_color(theme.foreground)
            .hover(|style| style.text_color(theme.primary_hover))
            .active(|style| style.text_color(theme.primary_active))
            .focus_visible(|style| style.text_color(theme.primary).underline())
            .child(Icon::new(chevron).with_size(px(14.)))
            .child(
                div()
                    .min_w_0()
                    .truncate()
                    .font_weight(EMPHASIS)
                    .child(self.label),
            )
            .child(
                div()
                    .flex_none()
                    .rounded_full()
                    .bg(theme.foreground.opacity(0.07))
                    .text_color(theme.muted_foreground)
                    .text_xs()
                    .line_height(px(18.))
                    .px_1p5()
                    .child(self.count.to_string()),
            )
    }
}
