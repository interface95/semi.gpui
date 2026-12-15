//! 示例状态保存在 Gallery 中，切换菜单时保留输入和选择。

use gpui_kit::component::{
    ActiveTheme as _, Colorize as _, Disableable as _, Icon, IconName, Sizable as _,
    StyledExt as _, WindowExt as _,
    alert::Alert,
    avatar::{Avatar, AvatarGroup},
    badge::Badge,
    button::Button,
    checkbox::Checkbox,
    h_flex,
    input::{Input, Textarea},
    notification::Notification,
    progress::{Progress, ProgressCircle},
    radio::RadioGroup,
    select::Select,
    slider::Slider,
    switch::Switch,
    tab::{Tab, TabBar},
    tag::Tag,
    v_flex,
};
use gpui_kit::*;
use gpui_semi::{ButtonKind, Filled, SemiButton as _};

use super::{Gallery, Page, TABS, demo_group};

impl Gallery {
    pub(super) fn render_page(&self, cx: &mut Context<Self>) -> Div {
        match self.page {
            Page::Button => self.render_buttons(cx),
            Page::Palette => palette(cx),
            Page::CheckBox => self.render_checkboxes(cx),
            Page::RadioButton => demo_group(
                "选择尺寸",
                RadioGroup::horizontal("size")
                    .children(["小", "中", "大"])
                    .selected_index(Some(self.size_index))
                    .on_change(cx.listener(|this, index: &usize, _, cx| {
                        this.size_index = *index;
                        cx.notify();
                    })),
                cx,
            ),
            Page::ToggleSwitch => self.render_switches(cx),
            Page::TextBox => self.render_inputs(cx),
            Page::ComboBox => demo_group(
                "选择编程语言",
                div().w(px(240.)).child(Filled::new(
                    Select::new(&self.language).placeholder("请选择语言"),
                )),
                cx,
            ),
            Page::Slider => demo_group(
                "音量",
                wrap()
                    .child(Slider::new(&self.volume).w(px(280.)))
                    .child(div().w(px(40.)).child(format!("{:.0}", self.volume_value))),
                cx,
            ),
            Page::TabControl => self.render_tabs(cx),
            Page::Tag => tags(cx),
            Page::Badge => badges(cx),
            Page::Avatar => avatars(cx),
            Page::Alert => self.render_alerts(cx),
            Page::ProgressBar => self.render_progress(cx),
            Page::Notification => notifications(cx),
        }
    }

    fn render_checkboxes(&self, cx: &Context<Self>) -> Div {
        demo_group(
            "默认与禁用状态",
            h_flex()
                .flex_wrap()
                .gap_6()
                .child(
                    Checkbox::new("agreed")
                        .label("我已阅读并同意协议")
                        .checked(self.agreed)
                        .on_change(cx.listener(|this, checked: &bool, _, cx| {
                            this.agreed = *checked;
                            cx.notify();
                        })),
                )
                .child(
                    Checkbox::new("newsletter")
                        .label("订阅更新")
                        .checked(self.newsletter)
                        .on_change(cx.listener(|this, checked: &bool, _, cx| {
                            this.newsletter = *checked;
                            cx.notify();
                        })),
                )
                .child(
                    Checkbox::new("checkbox-disabled")
                        .label("禁用")
                        .checked(true)
                        .disabled(true),
                ),
            cx,
        )
    }

    fn render_switches(&self, cx: &Context<Self>) -> Div {
        let toggle = |this: &mut Self, checked: &bool, _: &mut Window, cx: &mut Context<Self>| {
            this.wifi = *checked;
            cx.notify();
        };

        demo_group(
            "尺寸与禁用状态",
            h_flex()
                .flex_wrap()
                .gap_6()
                .child(
                    Switch::new("wifi")
                        .label("无线网络")
                        .checked(self.wifi)
                        .on_change(cx.listener(toggle)),
                )
                .child(
                    Switch::new("switch-small")
                        .small()
                        .label("小尺寸")
                        .checked(self.wifi)
                        .on_change(cx.listener(toggle)),
                )
                .child(
                    Switch::new("switch-disabled")
                        .label("禁用")
                        .checked(true)
                        .disabled(true),
                ),
            cx,
        )
    }

    fn render_tabs(&self, cx: &Context<Self>) -> Div {
        demo_group(
            "下划线样式",
            v_flex()
                .w_full()
                .gap_3()
                .child(
                    TabBar::new("tabs")
                        .underline()
                        .selected_index(self.tab_index)
                        .children(TABS.map(|label| Tab::new().label(label)))
                        .on_click(cx.listener(|this, index: &usize, _, cx| {
                            this.tab_index = *index;
                            cx.notify();
                        })),
                )
                .child(
                    div()
                        .text_color(cx.theme().muted_foreground)
                        .child(match self.tab_index {
                            0 => "文档：这里放组件的使用说明。",
                            1 => "快速起步：在 Cargo.toml 里加入 gpui-kit 依赖即可。",
                            _ => "帮助：遇到问题可以先查看常见问题。",
                        }),
                ),
            cx,
        )
    }

    fn render_alerts(&self, cx: &Context<Self>) -> Div {
        demo_group(
            "状态提示",
            v_flex()
                .w_full()
                .gap_3()
                .child(
                    Alert::info("alert-info", "这是一条可以关闭的普通提示。")
                        .title("提示")
                        .visible(self.alert_visible)
                        .on_close(cx.listener(|this, _, _, cx| {
                            this.alert_visible = false;
                            cx.notify();
                        })),
                )
                .child(Alert::success("alert-success", "配置已保存并生效。"))
                .child(Alert::warning("alert-warning", "磁盘剩余空间不足 10%。"))
                .child(Alert::error("alert-error", "连接服务器失败，请稍后重试。")),
            cx,
        )
    }

    fn render_progress(&self, cx: &App) -> Div {
        demo_group(
            "条形与环形进度",
            h_flex()
                .flex_wrap()
                .gap_6()
                .child(
                    div()
                        .w(px(280.))
                        .child(Progress::new("progress-bar").value(self.volume_value)),
                )
                .child(ProgressCircle::new("progress-circle").value(self.volume_value))
                .child(
                    div()
                        .text_color(cx.theme().muted_foreground)
                        .child("在 Slider 页拖动滑块可调整进度。"),
                ),
            cx,
        )
    }

    fn render_inputs(&self, cx: &App) -> Div {
        let [small, medium, large] = &self.size_inputs;
        let field = |input: Input, width| div().w(px(width)).child(Filled::new(input));
        v_flex()
            .w_full()
            .gap_2()
            .child(demo_group(
                "基础",
                wrap()
                    .child(field(Input::new(&self.name_input), 240.))
                    .child(field(
                        Input::new(&self.search_input)
                            .prefix(Icon::new(IconName::Search).small())
                            .cleanable(true),
                        240.,
                    )),
                cx,
            ))
            .child(demo_group(
                "尺寸",
                wrap()
                    .child(field(Input::new(small).small(), 160.))
                    .child(field(Input::new(medium), 160.))
                    .child(field(Input::new(large).large(), 160.)),
                cx,
            ))
            .child(demo_group(
                "禁用",
                div().w(px(240.)).child(
                    Filled::new(Input::new(&self.disabled_input).disabled(true)).disabled(true),
                ),
                cx,
            ))
            .child(demo_group(
                "多行",
                div()
                    .w_full()
                    .child(Filled::new(Textarea::new(&self.notes))),
                cx,
            ))
    }
}

fn palette(cx: &App) -> Div {
    let theme = cx.theme();
    let swatch = |name: &'static str, color: Hsla| {
        v_flex()
            .w(px(124.))
            .gap_2()
            .child(
                div()
                    .h(px(52.))
                    .rounded(theme.radius_lg)
                    .border_1()
                    .border_color(theme.border)
                    .bg(color),
            )
            .child(
                v_flex().child(div().font_medium().child(name)).child(
                    div()
                        .text_xs()
                        .text_color(theme.muted_foreground)
                        .child(color.to_hex()),
                ),
            )
    };

    v_flex()
        .w_full()
        .gap_2()
        .child(demo_group(
            "语义色",
            h_flex()
                .flex_wrap()
                .gap_4()
                .child(swatch("Primary", theme.primary))
                .child(swatch("Info", theme.info))
                .child(swatch("Success", theme.success))
                .child(swatch("Warning", theme.warning))
                .child(swatch("Danger", theme.danger)),
            cx,
        ))
        .child(demo_group(
            "中性色",
            h_flex()
                .flex_wrap()
                .gap_4()
                .child(swatch("Text", theme.foreground))
                .child(swatch("Text Muted", theme.muted_foreground))
                .child(swatch("Fill", theme.muted))
                .child(swatch("Background", theme.background)),
            cx,
        ))
}

fn tags(cx: &App) -> Div {
    v_flex()
        .w_full()
        .gap_2()
        .child(demo_group(
            "语义色",
            wrap()
                .child(Tag::secondary().child("默认"))
                .child(Tag::primary().child("主要"))
                .child(Tag::info().child("信息"))
                .child(Tag::success().child("成功"))
                .child(Tag::warning().child("警告"))
                .child(Tag::danger().child("危险")),
            cx,
        ))
        .child(demo_group(
            "描边与圆角",
            wrap()
                .child(Tag::primary().outline().child("主要"))
                .child(Tag::success().outline().child("成功"))
                .child(Tag::warning().outline().child("警告"))
                .child(Tag::danger().outline().child("危险"))
                .child(Tag::primary().small().rounded_full().child("v1.0.0")),
            cx,
        ))
}

fn badges(cx: &App) -> Div {
    demo_group(
        "计数与圆点",
        h_flex()
            .flex_wrap()
            .gap_8()
            .child(
                Badge::new()
                    .count(5)
                    .child(Avatar::new().name("Semi Design").with_size(px(36.))),
            )
            .child(
                Badge::new()
                    .count(120)
                    .max(99)
                    .child(Avatar::new().name("Byte Dance").with_size(px(36.))),
            )
            .child(Badge::new().dot().child(Icon::new(IconName::Bell).large())),
        cx,
    )
}

fn avatars(cx: &App) -> Div {
    demo_group(
        "头像与头像组",
        h_flex()
            .flex_wrap()
            .gap_4()
            .child(Avatar::new().name("Alice Brown").small())
            .child(Avatar::new().name("Carol Davis").with_size(px(36.)))
            .child(Avatar::new().name("Evan Ford"))
            .child(Avatar::new().with_size(px(36.)))
            .child(
                AvatarGroup::new().limit(3).ellipsis().children(
                    ["Gina Hall", "Ivan Jones", "Kate Lee", "Mike Nash"]
                        .map(|name| Avatar::new().name(name).with_size(px(36.))),
                ),
            ),
        cx,
    )
}

fn notifications(cx: &App) -> Div {
    demo_group(
        "点击按钮查看通知",
        wrap()
            .child(
                Button::new("notify-info")
                    .light(ButtonKind::Primary, cx)
                    .label("普通通知")
                    .on_click(|_, window, cx| {
                        window.push_notification(
                            Notification::info("有 3 条新的评论等待处理。").title("新消息"),
                            cx,
                        );
                    }),
            )
            .child(
                Button::new("notify-success")
                    .solid(ButtonKind::Success, cx)
                    .label("成功通知")
                    .on_click(|_, window, cx| {
                        window.push_notification(
                            Notification::success("修改已保存。").title("保存成功"),
                            cx,
                        );
                    }),
            )
            .child(
                Button::new("notify-error")
                    .solid(ButtonKind::Danger, cx)
                    .label("失败通知")
                    .on_click(|_, window, cx| {
                        window.push_notification(
                            Notification::error("请检查网络后重试。").title("保存失败"),
                            cx,
                        );
                    }),
            ),
        cx,
    )
}

fn wrap() -> Div {
    h_flex().flex_wrap().gap_3()
}
