//! 文字、边框、路径图标与行内链接共享当前主题的色彩和字重。
use super::{Gallery, Page, demo_group};
use gpui_kit::assets::IconName;
use gpui_kit::base::TestSupportExt as _;
use gpui_kit::component::{
    ActiveTheme as _, Icon, Sizable as _, StyledExt as _,
    button::Button,
    h_flex,
    input::{Input, InputState},
    v_flex,
};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use gpui_semi::{
    ButtonKind, Filled, PopupPlacement, SemiButton as _, SemiHyperlinkButton, SemiIcon,
    SemiOverlay as _, SemiSelectableText,
};

const SAMPLE: &str =
    "雨停以后，山谷里只剩下溪流的声音。\nThe sound of water carries through the valley.";
pub(super) struct TypeSamples {
    copied: bool,
    visited: bool,
    label_target: Entity<InputState>,
    view_index: usize,
    radius: usize,
    icon_size: usize,
}
impl TypeSamples {
    pub(super) fn new(window: &mut Window, cx: &mut Context<Gallery>) -> Self {
        Self {
            copied: false,
            visited: false,
            view_index: 0,
            radius: 1,
            icon_size: 1,
            label_target: cx.new(|cx| InputState::new(window, cx).placeholder("输入项目名称")),
        }
    }
}

impl Gallery {
    pub(super) fn render_type_samples(&self, cx: &Context<Self>) -> Div {
        let t = cx.theme();
        let state = &self.type_samples;
        let row = || h_flex().w_full().flex_wrap().items_center().gap_4();
        let note = |text: &'static str| div().text_sm().text_color(t.muted_foreground).child(text);
        let group = match self.page {
            Page::SelectableTextBlock => {
                let message = if state.copied {
                    "已复制全文"
                } else {
                    "拖动选择文字后可按 ⌘ C 复制选中部分"
                };
                demo_group(
                    "选择与复制",
                    v_flex()
                        .w_full()
                        .gap_4()
                        .child(
                            div()
                                .rounded(t.radius_lg)
                                .bg(t.secondary)
                                .p_4()
                                .line_height(px(26.))
                                .child(SemiSelectableText::new("selection-sample", SAMPLE)),
                        )
                        .child(
                            row()
                                .child(
                                    Button::new("copy-sample")
                                        .light(ButtonKind::Primary, cx)
                                        .label("复制全文")
                                        .icon(IconName::Copy)
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            cx.write_to_clipboard(ClipboardItem::new_string(
                                                SAMPLE.to_owned(),
                                            ));
                                            this.type_samples.copied = true;
                                            cx.notify();
                                        })),
                                )
                                .child(
                                    note(message)
                                        .id("copied-state")
                                        .test_support()
                                        .role(Role::Status)
                                        .aria_label(message),
                                ),
                        ),
                    cx,
                )
            }
            Page::HyperlinkButton => {
                let status = if state.visited {
                    "已打开使用说明"
                } else {
                    "点击使用说明，在此处查看详情"
                };
                demo_group("链接与访问状态",v_flex().gap_3().child(row()
                    .child(SemiHyperlinkButton::new("visit-link","使用说明").visited(state.visited)
                        .on_click(cx.listener(|this,_,_,cx|{this.type_samples.visited=true;cx.notify();})))
                    .child(SemiHyperlinkButton::new("external-link","项目主页 ↗")
                        .on_click(|_,_,cx|cx.open_url("https://github.com/interface95/semi.gpui")))
                    .child(SemiHyperlinkButton::new("unavailable-link","不可用").disabled(true)))
                    .child(note(status).id("link-status").test_support().role(Role::Status).aria_label(status))
                    .when(state.visited,|panel|panel.child(div().rounded(t.radius).p_3().bg(t.secondary)
                        .child("在左侧查找控件，使用右上角的主题菜单切换外观。按 Tab 键可在可用链接之间移动。"))),cx)
            }
            Page::Label => {
                let target = state.label_target.clone();
                let label = gpui_kit::base::Button::new("focus-project")
                    .accessibility_label("聚焦项目名称")
                    .cursor_pointer()
                    .gap_1()
                    .text_sm()
                    .child("项目名称")
                    .child(div().text_color(t.danger).child("*"))
                    .hover(|s| s.text_color(t.primary))
                    .focus_visible(|s| s.underline())
                    .on_click(move |_, window, cx| {
                        target.update(cx, |field, cx| field.focus(window, cx))
                    });
                demo_group(
                    "关联输入框",
                    v_flex()
                        .gap_2()
                        .items_start()
                        .child(label)
                        .child(
                            div().w(px(300.)).max_w_full().child(Filled::new(
                                Input::new(&state.label_target)
                                    .id("project-name")
                                    .aria_label("项目名称")
                                    .cleanable(true),
                            )),
                        )
                        .child(note("点击上方的标签可将焦点移到输入框。")),
                    cx,
                )
            }
            Page::PathIcon => {
                let size = [16., 24., 36.][state.icon_size];
                let presets = row().children(["小", "默认", "大"].into_iter().enumerate().map(
                    |(index, label)| {
                        Button::new(("icon-scale", index))
                            .light(
                                if index == state.icon_size {
                                    ButtonKind::Primary
                                } else {
                                    ButtonKind::Tertiary
                                },
                                cx,
                            )
                            .label(format!("{label} · {} px", [16, 24, 36][index]))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.type_samples.icon_size = index;
                                cx.notify();
                            }))
                    },
                ));
                demo_group(
                    "矢量图标的尺寸和颜色",
                    v_flex().gap_5().child(presets).child(
                        row().children(
                            [
                                (SemiIcon::Box, t.primary),
                                (SemiIcon::Tick, t.success),
                                (SemiIcon::HeartStroked, t.danger),
                                (SemiIcon::Sun, t.warning),
                                (SemiIcon::Moon, t.foreground),
                            ]
                            .into_iter()
                            .map(|(icon, color)| {
                                div()
                                    .size(px(60.))
                                    .rounded(t.radius_lg)
                                    .bg(color.opacity(0.09))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .child(Icon::new(icon).with_size(px(size)).text_color(color))
                            }),
                        ),
                    ),
                    cx,
                )
            }
            Page::Border => {
                let radius = [px(0.), t.radius, t.radius_lg, px(24.)][state.radius];
                demo_group(
                    "圆角与边框",
                    v_flex()
                        .gap_5()
                        .child(
                            row().children(
                                ["直角", "默认", "大圆角", "胶囊"]
                                    .into_iter()
                                    .enumerate()
                                    .map(|(index, label)| {
                                        Button::new(("border-radius", index))
                                            .light(
                                                if index == state.radius {
                                                    ButtonKind::Primary
                                                } else {
                                                    ButtonKind::Tertiary
                                                },
                                                cx,
                                            )
                                            .label(label)
                                            .on_click(cx.listener(move |this, _, _, cx| {
                                                this.type_samples.radius = index;
                                                cx.notify();
                                            }))
                                    }),
                            ),
                        )
                        .child(
                            row().children(
                                [
                                    ("基础边框", t.border),
                                    ("强调边框", t.primary),
                                    ("警告边框", t.warning),
                                ]
                                .into_iter()
                                .map(|(name, color)| {
                                    h_flex()
                                        .justify_center()
                                        .w(px(124.))
                                        .h(px(48.))
                                        .border_1()
                                        .border_color(color)
                                        .rounded(radius)
                                        .child(name)
                                }),
                            ),
                        ),
                    cx,
                )
            }
            Page::Flyout => {
                let gallery = cx.entity();
                let labels = ["列表", "卡片", "紧凑"];
                let chosen = state.view_index;
                let trigger = Button::new("open-flyout")
                    .light(ButtonKind::Primary, cx)
                    .icon(IconName::SlidersHorizontal)
                    .label("视图设置")
                    .semi_flyout("view-panel", PopupPlacement::BelowStart, cx)
                    .content(move |_, _, cx| {
                        v_flex()
                            .gap_1()
                            .w(px(180.))
                            .child(
                                div()
                                    .px_2()
                                    .py_1()
                                    .text_xs()
                                    .text_color(cx.theme().muted_foreground)
                                    .child("显示方式"),
                            )
                            .children(labels.into_iter().enumerate().map(|(i, text)| {
                                let gallery = gallery.clone();
                                Button::new(("flyout-option", i))
                                    .w_full()
                                    .borderless(
                                        if chosen == i {
                                            ButtonKind::Primary
                                        } else {
                                            ButtonKind::Tertiary
                                        },
                                        cx,
                                    )
                                    .label(text)
                                    .aria_selected(chosen == i)
                                    .on_click(cx.listener(move |panel, _, window, cx| {
                                        panel.dismiss(window, cx);
                                        gallery.update(cx, |this, cx| {
                                            this.type_samples.view_index = i;
                                            cx.notify();
                                        });
                                    }))
                            }))
                    });
                let list = if chosen == 1 {
                    row()
                } else {
                    v_flex().w_full().gap(px(if chosen == 0 { 8. } else { 2. }))
                };
                demo_group(
                    "浮出面板",
                    v_flex()
                        .gap_4()
                        .child(row().child(trigger).child(note(labels[chosen])))
                        .child(
                            list.children(["界面规范", "组件清单", "主题资源"].into_iter().map(
                                |label| {
                                    h_flex()
                                        .gap_2()
                                        .rounded(t.radius)
                                        .bg(t.secondary)
                                        .px_3()
                                        .py(px([12., 24., 5.][chosen]))
                                        .child(Icon::new(IconName::FileText).small())
                                        .child(label)
                                },
                            )),
                        ),
                    cx,
                )
            }
            _ => demo_group(
                "字号与层级",
                v_flex()
                    .w_full()
                    .gap_4()
                    .child(div().text_2xl().font_semibold().child("城市漫步指南"))
                    .child(div().text_lg().font_semibold().child("沿着河岸向北"))
                    .child(div().text_sm().line_height(px(23.)).child(
                        "穿过长廊，到老码头看日落。沿途可以停下来喝杯咖啡，等第一盏路灯亮起。",
                    ))
                    .child(note("阅读时间约 3 分钟  ·  更新于今天"))
                    .child(
                        div()
                            .w(px(200.))
                            .text_ellipsis()
                            .text_color(t.primary)
                            .child("街区导览和附近的公共交通换乘信息"),
                    ),
                cx,
            ),
        };
        v_flex().w_full().child(group)
    }
}
