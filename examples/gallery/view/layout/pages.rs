//! 一个小型项目工作区演示页面状态、导航历史和独立滚动区域。
use super::*;
use gpui_kit::component::{Disableable as _, scroll::ScrollableElement as _, tab::Tab};

const SECTIONS: [(&str, IconName, &str); 4] = [
    (
        "工作区",
        IconName::Layers,
        "选择一个目录，使用左右箭头在访问过的目录之间切换。",
    ),
    (
        "设计稿",
        IconName::Folder,
        "图标源文件、排版规范与交互原型。",
    ),
    (
        "开发文档",
        IconName::FileText,
        "接入步骤、组件接口和版本记录。",
    ),
    ("归档", IconName::Archive, "项目里程碑和已发布的历史版本。"),
];

impl Gallery {
    pub(super) fn history_page(&self, cx: &Context<Self>) -> Div {
        let state = &self.layout;
        let active = state.history[state.cursor];
        let (title, icon, description) = SECTIONS[active];
        let nav = h_flex()
            .gap_1()
            .child(
                Button::new("history-back")
                    .small()
                    .light(ButtonKind::Tertiary, cx)
                    .icon(IconName::ArrowLeft)
                    .tooltip("返回上一页")
                    .disabled(state.cursor == 0)
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.layout.cursor -= 1;
                        cx.notify();
                    })),
            )
            .child(
                Button::new("history-forward")
                    .small()
                    .light(ButtonKind::Tertiary, cx)
                    .icon(IconName::ArrowRight)
                    .tooltip("前进一页")
                    .disabled(state.cursor + 1 == state.history.len())
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.layout.cursor += 1;
                        cx.notify();
                    })),
            );
        let current = h_flex()
            .gap_2()
            .id("history-current")
            .test_support()
            .role(Role::Heading)
            .aria_label(title)
            .child(Icon::new(icon).small().text_color(cx.theme().primary))
            .child(title);
        let destinations = v_flex().gap_1().children(
            SECTIONS
                .iter()
                .enumerate()
                .filter(|(i, _)| *i != active)
                .map(|(index, &(title, icon, _))| {
                    NavigationItem::new(("history-go", index), icon, title)
                        .suffix("›")
                        .into_button(cx)
                        .on_click(cx.listener(move |this, _, _, cx| {
                            let state = &mut this.layout;
                            state.history.truncate(state.cursor + 1);
                            state.history.push(index);
                            state.cursor += 1;
                            cx.notify();
                        }))
                }),
        );
        let trail = h_flex()
            .w_full()
            .min_w_0()
            .gap_2()
            .child(
                div().flex_1().min_w_0().truncate().child(
                    state
                        .history
                        .iter()
                        .map(|&i| SECTIONS[i].0)
                        .collect::<Vec<_>>()
                        .join("   /   "),
                ),
            )
            .child(format!("{} / {}", state.cursor + 1, state.history.len()));
        div().w_full().child(
            SemiHeaderedContent::new(current)
                .action(nav)
                .child(muted(description, cx))
                .child(destinations)
                .footer(trail),
        )
    }

    pub(super) fn content_page(&self, cx: &Context<Self>) -> Div {
        let saved = self.layout.saved;
        let action = Button::new("content-save")
            .small()
            .light(
                if saved {
                    ButtonKind::Primary
                } else {
                    ButtonKind::Tertiary
                },
                cx,
            )
            .icon(IconName::Star)
            .label(if saved { "已收藏" } else { "收藏" })
            .on_click(cx.listener(|this, _, _, cx| {
                this.layout.saved = !this.layout.saved;
                cx.notify();
            }));
        let sections = [
            (
                "01",
                "基本结构",
                "标题和常用操作放在同一行，正文可以插入表单、列表或分栏。",
            ),
            (
                "02",
                "页内状态",
                "点击右上角的收藏按钮，切换到其他控件后再回来，收藏状态仍会保留。",
            ),
            (
                "03",
                "色彩与排版",
                "标题、正文和说明使用当前主题的前景色。切换亮暗主题即可查看差异。",
            ),
        ];
        let body = v_flex()
            .gap_5()
            .children(sections.map(|(number, title, text)| {
                h_flex()
                    .items_start()
                    .gap_3()
                    .child(
                        div()
                            .px_2()
                            .py_1()
                            .rounded(cx.theme().radius)
                            .bg(cx.theme().secondary)
                            .text_xs()
                            .text_color(cx.theme().primary)
                            .child(number),
                    )
                    .child(
                        v_flex()
                            .flex_1()
                            .min_w_0()
                            .gap_1()
                            .child(div().font_semibold().child(title))
                            .child(muted(text, cx)),
                    )
            }));
        div().w_full().child(
            SemiHeaderedContent::new("使用指南")
                .action(action)
                .child(body)
                .footer(if saved {
                    "已添加到工作区收藏"
                } else {
                    "工作区  /  开发文档"
                }),
        )
    }

    pub(super) fn tabbed_page(&self, cx: &Context<Self>) -> Div {
        const NAMES: [&str; 3] = ["概览", "讨论", "任务"];
        let active = self.layout.active_note;
        let tabs = SemiTabStrip::new("page-tabs", active)
            .tabs(NAMES.map(|label| Tab::new().label(label)))
            .on_change(cx.listener(|this, index: &usize, _, cx| {
                this.layout.active_note = *index;
                cx.notify();
            }));
        let tip = ["记录项目目标和范围", "留下待讨论的问题", "添加下一步事项"][active];
        let body = v_flex()
            .id("tabbed-body")
            .test_support()
            .role(Role::TabPanel)
            .aria_label(format!("{}草稿", NAMES[active]))
            .gap_3()
            .child(div().font_semibold().child(tip))
            .child(Filled::new(
                Input::new(&self.layout.notes[active])
                    .id("tabbed-note")
                    .aria_label("页面草稿"),
            ))
            .child(muted("每个页面单独保留草稿，切换标签不会清空。", cx));
        div()
            .w_full()
            .child(SemiHeaderedContent::new("项目笔记").child(tabs).child(body))
    }

    pub(super) fn scroll_viewer(&self, cx: &Context<Self>) -> Div {
        let controls = h_flex()
            .gap_1()
            .child(
                Button::new("scroll-top")
                    .small()
                    .light(ButtonKind::Tertiary, cx)
                    .icon(IconName::ArrowUp)
                    .label("顶部")
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.layout.scroll.set_offset(point(px(0.), px(0.)));
                        cx.notify();
                    })),
            )
            .child(
                Button::new("scroll-bottom")
                    .small()
                    .light(ButtonKind::Tertiary, cx)
                    .icon(IconName::ArrowDown)
                    .label("底部")
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.layout.scroll.scroll_to_bottom();
                        cx.notify();
                    })),
            );
        let logs = [
            ("更新设计稿", "林晓"),
            ("提交排版规范", "陈鹿"),
            ("完成主题校对", "周晴"),
            ("同步图标资源", "许澄"),
            ("整理版本记录", "顾遥"),
        ];
        let list = v_flex()
            .w_full()
            .h(px(240.))
            .id("log-scroll")
            .overflow_y_scroll()
            .track_scroll(&self.layout.scroll)
            .vertical_scrollbar(&self.layout.scroll)
            .children((0..30usize).map(|i| {
                let (message, name) = logs[i % logs.len()];
                let stamp = format!("{:02}:{:02}", 9 + i / 6, i % 6 * 10);
                h_flex()
                    .id(("log-row", i))
                    .test_support()
                    .role(Role::Label)
                    .aria_label(format!("{stamp} {name} {message}"))
                    .w_full()
                    .h(px(40.))
                    .flex_none()
                    .gap_4()
                    .px_3()
                    .border_b_1()
                    .border_color(cx.theme().border)
                    .child(
                        div()
                            .w(px(45.))
                            .text_xs()
                            .text_color(cx.theme().muted_foreground)
                            .child(stamp),
                    )
                    .child(div().flex_1().min_w_0().truncate().child(message))
                    .child(
                        div()
                            .text_sm()
                            .text_color(cx.theme().muted_foreground)
                            .child(name),
                    )
            }));
        div().w_full().child(
            SemiHeaderedContent::new("活动记录")
                .action(controls)
                .child(list)
                .footer("共 30 条动态"),
        )
    }
}
