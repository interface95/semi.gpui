//! 集合控件采用 Kit 的虚拟列表、树节点与焦点管理。表格、命令和刷新由宿主持有状态。
//!
//! ```no_run
//! use gpui_kit::{component::tree::TreeState, Entity, IntoElement};
//! use gpui_semi::SemiTreeView;
//!
//! fn files(tree: &Entity<TreeState>) -> impl IntoElement {
//!     SemiTreeView::new(tree).compact(true).into_tree()
//! }
//! ```

use gpui_kit::{
    assets::IconName,
    component::{
        ActiveTheme as _, Icon, Sizable as _, h_flex,
        list::{List, ListDelegate, ListItem, ListState},
        tree::{Tree, TreeState},
    },
    prelude::FluentBuilder as _,
    *,
};

/// 树节点以宿主的 `TreeItem::id` 为稳定标识。放在高度确定的容器里。
#[derive(IntoElement)]
pub struct SemiTreeView {
    state: Entity<TreeState>,
    compact: bool,
}

impl SemiTreeView {
    pub fn new(state: &Entity<TreeState>) -> Self {
        Self {
            state: state.clone(),
            compact: false,
        }
    }

    pub fn compact(mut self, compact: bool) -> Self {
        self.compact = compact;
        self
    }

    /// 保留 Kit 的行菜单与键盘触发方式。
    pub fn into_tree(self) -> Tree {
        Tree::new(&self.state, move |_, entry, selected, _, cx| {
            let theme = cx.theme();
            let folder = entry.is_folder();
            let expanded = entry.is_expanded();
            let color = if selected {
                theme.primary
            } else {
                theme.foreground
            };
            let icon = if !folder {
                IconName::FileText
            } else if expanded {
                IconName::FolderOpen
            } else {
                IconName::Folder
            };
            let chevron = if expanded {
                IconName::ChevronDown
            } else {
                IconName::ChevronRight
            };
            let item = entry.item();
            let row = h_flex()
                .w_full()
                .gap_2()
                .text_sm()
                .text_color(color)
                .pl(px(entry.depth() as f32 * 18.))
                .child(div().size(px(14.)).flex_none().when(folder, |slot| {
                    slot.child(
                        Icon::new(chevron)
                            .with_size(px(14.))
                            .text_color(theme.muted_foreground),
                    )
                }))
                .child(Icon::new(icon).with_size(px(16.)).text_color(if folder {
                    theme.primary
                } else {
                    theme.muted_foreground
                }))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .text_ellipsis()
                        .child(item.label.clone()),
                )
                .when(folder, |row| {
                    row.child(
                        div()
                            .text_xs()
                            .text_color(theme.muted_foreground)
                            .child(item.children.len().to_string()),
                    )
                });
            ListItem::new(item.id.clone())
                .h(px(if self.compact { 28. } else { 34. }))
                .rounded(theme.radius)
                .px_2()
                .child(row)
        })
    }
}

impl RenderOnce for SemiTreeView {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        self.into_tree()
    }
}

/// 在给定高度内显示可滚动列表。宿主的 `ListDelegate` 控制选项内容与选择规则。
#[derive(IntoElement)]
pub struct SemiListBox<D: ListDelegate + 'static> {
    list: List<D>,
}

impl<D: ListDelegate + 'static> SemiListBox<D> {
    pub fn new(state: &Entity<ListState<D>>) -> Self {
        Self {
            list: List::new(state),
        }
    }

    pub fn search_placeholder(mut self, label: impl Into<SharedString>) -> Self {
        self.list = self.list.search_placeholder(label);
        self
    }

    pub fn into_list(self) -> List<D> {
        self.list
    }
}

impl<D: ListDelegate + 'static> RenderOnce for SemiListBox<D> {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        div()
            .size_full()
            .p_1()
            .rounded(cx.theme().radius_lg)
            .border_1()
            .border_color(cx.theme().border)
            .bg(cx.theme().background)
            .child(self.into_list())
    }
}

mod commands;
pub use commands::{SemiCommand, SemiCommandBar, SemiMenu};
mod table;
pub use table::{SemiTableView, TableViewState};
mod refresh;
pub use refresh::{RefreshRequested, RefreshState, SemiRefreshContainer};

#[cfg(test)]
mod tests;
