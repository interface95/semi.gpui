//! 由宿主管理状态的 Semi 布局控件。
//!
//! ```no_run
//! use gpui_kit::ParentElement as _;
//! use gpui_semi::{SemiExpander, SemiHeaderedContent};
//!
//! let panel = SemiHeaderedContent::new("工作区")
//!     .child(SemiExpander::new("archive", "已归档").expanded(true).child("年度回顾"));
//! ```
//!
//! [`SemiSplitView`] 同时支持固定分栏和页面内抽屉。宿主保留展开状态，覆盖模式可用
//! [`SemiSplitView::overlay_pane`] 提供选择后自动收起的导航项。分隔条可复用 Kit 的面板尺寸状态。
//!
//! ```no_run
//! use gpui_kit::{Axis, ParentElement as _, Styled as _, div, px};
//! use gpui_kit::component::resizable::resizable_panel;
//! use gpui_semi::{SemiGridSplitter, SemiSplitView, SplitViewMode};
//!
//! let documents = SemiGridSplitter::new("documents", Axis::Horizontal)
//!     .panel(resizable_panel().size(px(200.)).fixed().child("文件列表"))
//!     .panel(resizable_panel().child("预览"));
//! let workspace = SemiSplitView::new("workspace", "文件夹", documents)
//!     .mode(SplitViewMode::CompactInline)
//!     .compact_pane(px(48.), "目录")
//!     .open(false);
//! let view = div().w_full().h(px(480.)).child(workspace);
//! ```

mod content;
mod panes;

pub use content::{SemiExpander, SemiHeaderedContent, SemiTabStrip};
pub use panes::{SemiGridSplitter, SemiSplitView, SplitViewMode};

#[cfg(test)]
mod tests;
