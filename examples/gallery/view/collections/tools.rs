//! 操作只修改当前演示的内存数据。窗口菜单、右键和工具栏共享处理函数。
use super::super::demo_group;
use super::{Gallery, status};
use gpui_kit::{
    assets::IconName,
    base::TestSupportExt as _,
    component::{ActiveTheme as _, Icon, h_flex, toolbar::Toolbar, v_flex},
    prelude::FluentBuilder as _,
    *,
};
use gpui_semi::{SemiCommand, SemiCommandBar, SemiMenu};

#[derive(Default)]
pub(super) struct Commands {
    grid: bool,
    compact: bool,
    starred: bool,
    created: usize,
    copies: usize,
    last: Option<Operation>,
}

#[derive(Clone, Copy, PartialEq)]
enum Operation {
    New,
    Duplicate,
    Star,
    Grid,
    Compact,
    Reset,
    Export,
}

impl Operation {
    fn item(self, state: &Commands, cx: &Context<Gallery>) -> SemiCommand {
        let (id, label, icon, checked) = match self {
            Self::New => ("command-new", "新建", IconName::Plus, None),
            Self::Duplicate => ("command-duplicate", "复制", IconName::Copy, None),
            Self::Star => ("command-star", "收藏", IconName::Star, Some(state.starred)),
            Self::Grid => (
                "command-grid",
                "显示网格",
                IconName::Grid2x2,
                Some(state.grid),
            ),
            Self::Compact => (
                "command-compact",
                "紧凑",
                IconName::Rows3,
                Some(state.compact),
            ),
            Self::Reset => ("command-reset", "重置", IconName::RotateCcw, None),
            Self::Export => ("command-export", "导出", IconName::Download, None),
        };
        let item = SemiCommand::new(
            id,
            label,
            cx.listener(move |this, _, _, cx| {
                let model = &mut this.collections.commands;
                match self {
                    Self::New => model.created += 1,
                    Self::Duplicate => model.copies += 1,
                    Self::Star => model.starred = !model.starred,
                    Self::Grid => model.grid = !model.grid,
                    Self::Compact => model.compact = !model.compact,
                    Self::Reset => *model = Commands::default(),
                    Self::Export => {}
                }
                model.last = Some(self);
                cx.notify();
            }),
        )
        .icon(icon);
        if let Some(value) = checked {
            item.checked(value)
        } else {
            item
        }
    }
}

impl Commands {
    fn preview(&self, cx: &Context<Gallery>) -> Div {
        let total = 1 + self.created + self.copies;
        let row_height = px(if self.compact { 32. } else { 46. });
        let area = v_flex()
            .w_full()
            .gap_2()
            .children((0..total.min(4)).map(|idx| {
                let item = if idx == 0 {
                    "组件清单".to_string()
                } else if idx <= self.created {
                    format!("未命名文档 {idx}")
                } else {
                    format!("组件清单 · 副本 {}", idx - self.created)
                };
                h_flex()
                    .w_full()
                    .h(row_height)
                    .gap_2()
                    .px_3()
                    .rounded(cx.theme().radius)
                    .when(self.grid, |line| {
                        line.border_1().border_color(cx.theme().border)
                    })
                    .child(
                        Icon::new(IconName::FileText)
                            .size_4()
                            .text_color(cx.theme().primary),
                    )
                    .child(div().flex_1().child(item))
                    .when(idx == 0 && self.starred, |line| {
                        line.child(
                            Icon::new(IconName::Star)
                                .size_4()
                                .text_color(cx.theme().warning),
                        )
                    })
            }));
        let description = if self.last == Some(Operation::Export) {
            format!(
                "导出预览 · {total} 份文档，{} 份收藏",
                usize::from(self.starred)
            )
        } else {
            format!(
                "共 {total} 份文档 · 新建 {} · 副本 {}",
                self.created, self.copies
            )
        };
        v_flex().w_full().gap_3().child(area).child(
            h_flex()
                .gap_4()
                .flex_wrap()
                .child(status("command-state", description, cx))
                .child(status(
                    "menu-state",
                    if self.grid {
                        "网格已开启"
                    } else {
                        "网格已关闭"
                    },
                    cx,
                )),
        )
    }
}

impl Gallery {
    pub(super) fn menu_demo(&self, cx: &Context<Self>) -> Div {
        use Operation::*;
        let state = &self.collections.commands;
        let action = |op: Operation| op.item(state, cx);
        let file = SemiMenu::new("文件", [action(New), action(Duplicate), action(Export)]);
        let view = SemiMenu::new("视图", [action(Grid), action(Compact), action(Star)]);
        let bar = Toolbar::new("window-menu")
            .w_full()
            .rounded(cx.theme().radius)
            .bg(cx.theme().secondary)
            .content(file.trigger("menu-file", cx))
            .content(view.trigger("menu-view", cx));
        let context = SemiMenu::new(
            "文档操作",
            [
                action(Star),
                action(Grid),
                action(Compact),
                action(Duplicate),
                action(Reset),
            ],
        );
        let surface = div()
            .id("menu-surface")
            .test_support()
            .role(Role::Group)
            .aria_label("文档列表，右键打开操作菜单")
            .focusable()
            .tab_index(0)
            .w_full()
            .rounded(cx.theme().radius_lg)
            .p_3()
            .border_1()
            .border_color(cx.theme().border)
            .focus_visible(|style| style.border_color(cx.theme().ring))
            .child(state.preview(cx));
        demo_group(
            "窗口菜单与右键菜单",
            v_flex()
                .w_full()
                .gap_3()
                .child(bar)
                .child(context.attach(surface))
                .child(status(
                    "menu-hint",
                    "在文档区点按右键，或聚焦后按 Shift + F10。",
                    cx,
                )),
            cx,
        )
    }

    pub(super) fn command_demo(&self, cx: &Context<Self>) -> Div {
        use Operation::*;
        let state = &self.collections.commands;
        let commands = [New, Duplicate, Star, Grid, Compact, Reset, Export]
            .map(|operation| operation.item(state, cx));
        demo_group(
            "自适应命令栏",
            v_flex()
                .w_full()
                .gap_3()
                .child(SemiCommandBar::new("command", commands).item_width(px(104.)))
                .child(state.preview(cx))
                .child(status(
                    "command-hint",
                    "缩小窗口时，放不下的操作可从右侧「更多操作」中打开。",
                    cx,
                )),
            cx,
        )
    }
}
