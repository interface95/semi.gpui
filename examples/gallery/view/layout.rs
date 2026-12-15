//! 布局与页面容器示例。状态独立保存在各页，切换主题和窗口大小时保持输入与选择。

use super::{Gallery, Page, demo_group};
use gpui_kit::assets::IconName;
use gpui_kit::base::TestSupportExt as _;
use gpui_kit::component::{
    ActiveTheme as _, Icon, Sizable as _, StyledExt as _,
    button::Button,
    h_flex,
    input::{Input, InputState},
    resizable::ResizableState,
    tab::{Tab, TabVariant},
    v_flex,
};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use gpui_semi::{
    ButtonKind, Filled, NavigationItem, SemiButton as _, SemiExpander, SemiHeaderedContent,
    SemiTabStrip, ToggleSwitch,
};

#[path = "layout/pages.rs"]
mod pages;
#[path = "layout/panes.rs"]
mod panes;
#[cfg(test)]
#[path = "layout/tests.rs"]
mod tests;

pub(super) struct Layout {
    details: bool,
    name: Entity<InputState>,
    chapter: Option<usize>,
    vertical: bool,
    preview: usize,
    sizes: [Entity<ResizableState>; 2],
    panes: [panes::Pane; 2],
    strip: usize,
    notifications: bool,
    saved: bool,
    history: Vec<usize>,
    cursor: usize,
    active_note: usize,
    notes: [Entity<InputState>; 3],
    scroll: ScrollHandle,
}

impl Layout {
    pub(super) fn new(window: &mut Window, cx: &mut Context<Gallery>) -> Self {
        Self {
            details: true,
            name: cx.new(|cx| InputState::new(window, cx).default_value("设计协作组")),
            chapter: Some(0),
            vertical: false,
            preview: 0,
            sizes: std::array::from_fn(|_| cx.new(|_| ResizableState::default())),
            panes: Default::default(),
            strip: 0,
            notifications: true,
            saved: false,
            history: vec![0],
            cursor: 0,
            active_note: 0,
            notes: std::array::from_fn(|_| {
                cx.new(|cx| InputState::new(window, cx).placeholder("输入内容…"))
            }),
            scroll: ScrollHandle::new(),
        }
    }
}

fn muted(text: &'static str, cx: &App) -> Div {
    div()
        .text_sm()
        .text_color(cx.theme().muted_foreground)
        .child(text)
}

impl Gallery {
    pub(super) fn render_layout(&self, cx: &Context<Self>) -> Div {
        match self.page {
            Page::Expander => self.expander(cx),
            Page::GridSplitter => self.grid_splitter(cx),
            Page::SplitView => self.pane_page(false, cx),
            Page::DrawerPage => self.pane_page(true, cx),
            Page::TabStrip => self.tab_strip(cx),
            Page::HeaderedContentControl => self.headered_content(cx),
            Page::NavigationPage => self.history_page(cx),
            Page::ContentPage => self.content_page(cx),
            Page::TabbedPage => self.tabbed_page(cx),
            Page::ScrollViewer => self.scroll_viewer(cx),
            _ => unreachable!("布局页面路由错误"),
        }
    }

    fn expander(&self, cx: &Context<Self>) -> Div {
        let reset = Button::new("details-reset")
            .small()
            .borderless(ButtonKind::Primary, cx)
            .label("重置")
            .on_click(cx.listener(|this, _, window, cx| {
                this.layout
                    .name
                    .update(cx, |input, cx| input.set_value("设计协作组", window, cx));
            }));
        let details = SemiExpander::new("details", "工作区设置")
            .expanded(self.layout.details)
            .action(reset)
            .on_click(cx.listener(|this, _, _, cx| {
                this.layout.details = !this.layout.details;
                cx.notify();
            }))
            .child(muted("工作区名称", cx))
            .child(
                div().w(px(300.)).max_w_full().child(Filled::new(
                    Input::new(&self.layout.name)
                        .id("details-name")
                        .aria_label("工作区名称"),
                )),
            );
        let chapters = [
            (
                "如何修改名称？",
                "在上方设置中编辑名称，收起面板后仍会保留。",
            ),
            (
                "收起后如何重新打开？",
                "点击标题，或聚焦标题后按空格键和回车键。",
            ),
            (
                "可以同时打开多个面板吗？",
                "每个面板都可以独立控制。这里的三个问题共用一个展开位置。",
            ),
        ];
        let accordion = v_flex()
            .w_full()
            .children(
                chapters
                    .into_iter()
                    .enumerate()
                    .map(|(index, (question, answer))| {
                        let opened = self.layout.chapter == Some(index);
                        SemiExpander::new(("chapter", index), question)
                            .expanded(opened)
                            .card(false)
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.layout.chapter = (!opened).then_some(index);
                                cx.notify();
                            }))
                            .child(muted(answer, cx))
                    }),
            );
        v_flex()
            .w_full()
            .gap_3()
            .child(details)
            .child(demo_group("手风琴", accordion, cx))
            .child(SemiExpander::new("details-disabled", "高级权限 · 暂不可用").disabled(true))
    }

    fn headered_content(&self, cx: &Context<Self>) -> Div {
        let enabled = self.layout.notifications;
        let action = ToggleSwitch::new("notifications-enabled")
            .accessibility_label("接收通知")
            .checked(enabled)
            .on_change(cx.listener(|this, value: &bool, _, cx| {
                this.layout.notifications = *value;
                cx.notify();
            }));
        let panel = SemiHeaderedContent::new(
            h_flex()
                .gap_2()
                .child(
                    Icon::new(IconName::Bell)
                        .small()
                        .text_color(cx.theme().primary),
                )
                .child("通知偏好"),
        )
        .action(action)
        .child(if enabled {
            "工作区有新评论时提醒我。"
        } else {
            "工作区消息已静音。"
        })
        .footer("仅影响当前工作区");
        v_flex()
            .w_full()
            .gap_3()
            .child(
                SemiHeaderedContent::new("工作区成员")
                    .child(muted("设计协作组 · 6 位成员，2 位管理员", cx)),
            )
            .child(panel)
    }

    fn tab_strip(&self, cx: &Context<Self>) -> Div {
        let active = self.layout.strip;
        let sections = [
            "最近访问",
            "设计稿",
            "原型",
            "归档",
            "共享",
            "收藏",
            "回收站",
            "只读示例",
        ];
        let strip = |id: &'static str, variant| {
            SemiTabStrip::new(id, active)
                .variant(variant)
                .overflow_menu(true)
                .tabs(
                    sections
                        .into_iter()
                        .enumerate()
                        .map(|(index, label)| Tab::new().label(label).disabled(index == 7)),
                )
                .on_change(cx.listener(|this, index: &usize, _, cx| {
                    this.layout.strip = *index;
                    cx.notify();
                }))
        };
        let status = format!("当前目录  /  {}", sections[active]);
        v_flex()
            .w_full()
            .gap_3()
            .child(demo_group(
                "下划线",
                strip("strip-line", TabVariant::Underline),
                cx,
            ))
            .child(demo_group(
                "文件夹与溢出菜单",
                strip("strip-folder", TabVariant::Folder),
                cx,
            ))
            .child(
                div()
                    .id("strip-status")
                    .test_support()
                    .role(Role::Status)
                    .aria_label(status.clone())
                    .px_3()
                    .text_sm()
                    .text_color(cx.theme().muted_foreground)
                    .child(status),
            )
    }
}
