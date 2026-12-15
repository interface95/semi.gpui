//! 使用 GPUI Kit 的虚拟表格显示宿主数据。列、排序、单元格与选择状态由宿主的
//! [`TableDelegate`] 和 [`TableState`] 提供，不要求把记录转成字符串表格。
//!
//! ```no_run
//! use gpui_kit::{Entity, IntoElement};
//! use gpui_kit::component::table::{TableDelegate, TableState};
//! use gpui_semi::SemiDataGrid;
//!
//! fn results<D: TableDelegate>(state: &Entity<TableState<D>>) -> impl IntoElement {
//!     SemiDataGrid::new(state)
//!         .accessibility_label("查询结果")
//!         .striped(true)
//!         .compact(true)
//! }
//! ```
//!
//! # 编辑与分组
//!
//! 1. 筛选、排序记录 ID 后，用 [`GridGroups::rows`] 构造可见行。用结果长度实现
//!    [`TableDelegate::rows_count`]。分组顺序取决于键在结果中首次出现的位置。
//! 2. 在 [`TableDelegate::render_td`] 中区分 [`GridRow::Header`] 和 [`GridRow::Item`]。
//!    标题行可在固定列放置 [`GridGroupHeader`]，点击时切换折叠状态并重建可见行。
//! 3. 双击数据单元格时创建一个 [`GridCellEditor`]，按记录 ID 和列键保存它及其事件订阅。
//!    只在对应单元格渲染该编辑器。表格滚动会重复渲染单元格，切勿在每次渲染时重建草稿。
//! 4. 宿主处理 [`GridEditEvent`]，按业务规则校验和写回。分组或排序字段变更后，
//!    重新计算可见行，按 ID 恢复选中行。用 [`TableDelegate::cell_label`] 提供可读的原值。
//! 5. 可选的 [`GridCheckBox`] 支持独立三态勾选，[`GridCheckBox::select_all`] 负责表头汇总。
//!    数字编辑列可用 [`GridCellEditor::number`] 接收有步长的草稿。
//!
//! Gallery 的音乐库示例支持 Enter 保存、Esc 取消、Tab 和 Shift+Tab 跨格编辑。
//! 失焦时示例提交有效值，无效值恢复原值并显示原因。宿主可选择自己的失焦策略。

mod check_box;
pub mod editor;
pub mod grouping;

pub use check_box::GridCheckBox;
pub use editor::{GridCellEditor, GridEditEvent};
pub use grouping::{GridGroupHeader, GridGroups, GridRow};

use gpui_kit::component::{
    Sizable as _,
    table::{DataTable, TableDelegate, TableState},
};
use gpui_kit::{App, Entity, IntoElement, RenderOnce, SharedString, Window, px};

/// Semi 数据表格。将其放在有确定宽高的容器内，表头固定，表体在可用区域内滚动。
/// 每次渲染复用同一个状态实体，以保留焦点、选中行、滚动位置及列宽。
#[derive(IntoElement)]
pub struct SemiDataGrid<D: TableDelegate> {
    table: DataTable<D>,
}

impl<D: TableDelegate> SemiDataGrid<D> {
    pub fn new(state: &Entity<TableState<D>>) -> Self {
        Self {
            table: DataTable::new(state),
        }
        .compact(false)
    }

    /// 常规行高 44 像素，紧凑行高 32 像素。
    pub fn compact(mut self, compact: bool) -> Self {
        self.table = self
            .table
            .with_size(px(if compact { 32. } else { 44. }))
            .header_row_height(px(if compact { 32. } else { 40. }));
        self
    }

    /// 交替行使用主题的 `table.even.background` 颜色。
    pub fn striped(mut self, striped: bool) -> Self {
        self.table = self.table.stripe(striped);
        self
    }

    pub fn bordered(mut self, bordered: bool) -> Self {
        self.table = self.table.bordered(bordered);
        self
    }

    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.table = self.table.accessibility_label(label);
        self
    }

    /// 保留当前外观并继续使用 Kit 的滚动条、焦点环等原生选项。
    pub fn into_table(self) -> DataTable<D> {
        self.table
    }
}

impl<D: TableDelegate> RenderOnce for SemiDataGrid<D> {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        self.into_table()
    }
}

#[cfg(test)]
mod tests;
