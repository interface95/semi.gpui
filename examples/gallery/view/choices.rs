//! 普通、分段和卡片选项的各组选择互不影响。

use super::{Gallery, demo_group};
use gpui_kit::base::{CheckboxState, RadioGroup as BaseRadioGroup};
use gpui_kit::component::{
    ActiveTheme as _, Disableable as _, Size, checkbox::Checkbox, h_flex, v_flex,
};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use gpui_semi::components::choice::ChoiceItem;

const PLATFORMS: [&str; 6] = ["Windows", "macOS", "Linux", "iOS", "Android", "Wasm"];
const LOCKED: usize = 1;

pub(super) struct Choices {
    agreed: bool,
    newsletter: bool,
    tri_state: Option<bool>,
    platforms: [bool; PLATFORMS.len()],
    formats: [bool; 4],
    size_index: usize,
    periods: [usize; 3],
    framework: usize,
    edition: usize,
}

impl Default for Choices {
    fn default() -> Self {
        Self {
            agreed: true,
            newsletter: false,
            tri_state: None,
            platforms: [true, false, true, false, false, true],
            formats: [true, false, true, false],
            size_index: 1,
            periods: [0, 1, 2],
            framework: 0,
            edition: 0,
        }
    }
}

fn row() -> Div {
    h_flex().flex_wrap().gap_3()
}

impl Gallery {
    pub(super) fn render_checkboxes(&self, cx: &Context<Self>) -> Div {
        let state = &self.choices;
        let basic = v_flex()
            .gap_4()
            .child(
                row()
                    .gap_6()
                    .child(
                        Checkbox::new("agreed")
                            .label("我已阅读并同意协议")
                            .checked(state.agreed)
                            .on_change(cx.listener(|this, checked: &bool, _, cx| {
                                this.choices.agreed = *checked;
                                cx.notify();
                            })),
                    )
                    .child(
                        Checkbox::new("newsletter")
                            .label("订阅更新")
                            .checked(state.newsletter)
                            .on_change(cx.listener(|this, checked: &bool, _, cx| {
                                this.choices.newsletter = *checked;
                                cx.notify();
                            })),
                    )
                    .child(
                        Checkbox::new("choice-three-state")
                            .label("三态选择")
                            .checked(state.tri_state == Some(true))
                            .indeterminate(state.tri_state.is_none())
                            .on_change(cx.listener(|this, _: &bool, _, cx| {
                                this.choices.tri_state = match this.choices.tri_state {
                                    None => Some(false),
                                    Some(false) => Some(true),
                                    Some(true) => None,
                                };
                                cx.notify();
                            })),
                    ),
            )
            .child(
                row()
                    .gap_6()
                    .child(
                        Checkbox::new("checkbox-disabled")
                            .label("禁用 · 选中")
                            .checked(true)
                            .disabled(true),
                    )
                    .child(
                        Checkbox::new("disabled-empty")
                            .label("禁用 · 未选")
                            .disabled(true),
                    )
                    .child(
                        Checkbox::new("disabled-mixed")
                            .label("禁用 · 部分选中")
                            .indeterminate(true)
                            .disabled(true),
                    ),
            );

        let checked = state
            .platforms
            .iter()
            .enumerate()
            .filter(|(i, selected)| *i != LOCKED && **selected)
            .count();
        let total = PLATFORMS.len() - 1;
        let group = v_flex()
            .gap_3()
            .child(
                h_flex()
                    .gap_3()
                    .child(
                        Checkbox::new("all-platforms")
                            .label("全选可用平台")
                            .checked(checked == total)
                            .indeterminate(checked > 0 && checked < total)
                            .on_change(cx.listener(|this, checked: &bool, _, cx| {
                                for (i, platform) in this.choices.platforms.iter_mut().enumerate() {
                                    if i != LOCKED {
                                        *platform = *checked;
                                    }
                                }
                                cx.notify();
                            })),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(cx.theme().muted_foreground)
                            .child(format!("已选 {checked} / {total}")),
                    ),
            )
            .child(
                row().children(PLATFORMS.into_iter().enumerate().map(|(i, label)| {
                    let gallery = cx.entity();
                    ChoiceItem::new(("platform", i), label)
                        .checked(state.platforms[i])
                        .disabled(i == LOCKED)
                        .checkbox_card(cx)
                        .w(px(134.))
                        .on_change(move |value, _, _, cx| {
                            gallery.update(cx, |this, cx| {
                                this.choices.platforms[i] = value == CheckboxState::Checked;
                                cx.notify();
                            })
                        })
                })),
            );

        let pure = row().children(["PNG", "JPEG", "SVG", "WebP"].into_iter().enumerate().map(
            |(i, label)| {
                let gallery = cx.entity();
                ChoiceItem::new(("format", i), label)
                    .indicator(false)
                    .checked(state.formats[i])
                    .checkbox_card(cx)
                    .w(px(98.))
                    .justify_center()
                    .on_change(move |value, _, _, cx| {
                        gallery.update(cx, |this, cx| {
                            this.choices.formats[i] = value == CheckboxState::Checked;
                            cx.notify();
                        })
                    })
            },
        ));

        v_flex()
            .w_full()
            .gap_2()
            .child(demo_group("基础与三态", basic, cx))
            .child(demo_group("卡片复选 · 目标平台", group, cx))
            .child(demo_group("纯文字卡片 · 导出格式", pure, cx))
    }

    pub(super) fn render_radios(&self, cx: &Context<Self>) -> Div {
        let state = &self.choices;
        let basic = row()
            .gap_6()
            .child(
                BaseRadioGroup::new("size")
                    .axis(Axis::Horizontal)
                    .aria_label("选择尺寸")
                    .flex()
                    .gap_4()
                    .children(
                        ["小", "中", "大"]
                            .into_iter()
                            .enumerate()
                            .map(|(i, label)| {
                                let gallery = cx.entity();
                                ChoiceItem::new(label, label)
                                    .checked(i == state.size_index)
                                    .radio(cx)
                                    .set_position(i + 1, 3)
                                    .on_change(move |_, _, _, cx| {
                                        gallery.update(cx, |this, cx| {
                                            this.choices.size_index = i;
                                            cx.notify();
                                        })
                                    })
                            }),
                    ),
            )
            .child(
                BaseRadioGroup::new("size-disabled")
                    .axis(Axis::Horizontal)
                    .flex()
                    .gap_4()
                    .aria_label("禁用示例")
                    .child(
                        ChoiceItem::new("radio-disabled-off", "禁用 · 未选")
                            .disabled(true)
                            .radio(cx)
                            .set_position(1, 2),
                    )
                    .child(
                        ChoiceItem::new("radio-disabled-on", "禁用 · 选中")
                            .disabled(true)
                            .checked(true)
                            .radio(cx)
                            .set_position(2, 2),
                    ),
            );

        let segments = v_flex().gap_3().children(
            [
                (
                    "小尺寸",
                    "period-small",
                    "period-small-disabled",
                    Size::Small,
                ),
                ("默认", "period", "period-disabled", Size::Medium),
                (
                    "大尺寸",
                    "period-large",
                    "period-large-disabled",
                    Size::Large,
                ),
            ]
            .into_iter()
            .enumerate()
            .map(|(group, (label, id, disabled_id, size))| {
                let segment = |id: &'static str, disabled| {
                    let selected = if disabled { 1 } else { state.periods[group] };
                    let options = ["日", "周", "月"];
                    BaseRadioGroup::new(id)
                        .axis(Axis::Horizontal)
                        .aria_label(format!(
                            "统计周期 · {label}{}",
                            if disabled { "（禁用）" } else { "" }
                        ))
                        .flex()
                        .items_center()
                        .flex_none()
                        .rounded(cx.theme().radius)
                        .bg(cx.theme().secondary)
                        .p(px(2.))
                        .children(options.into_iter().enumerate().map(|(i, text)| {
                            let gallery = cx.entity();
                            ChoiceItem::new((id, i), text)
                                .checked(selected == i)
                                .disabled(disabled)
                                .segment(size, cx)
                                .set_position(i + 1, options.len())
                                .on_change(move |_, _, _, cx| {
                                    gallery.update(cx, |this, cx| {
                                        this.choices.periods[group] = i;
                                        cx.notify();
                                    })
                                })
                        }))
                };
                row()
                    .child(
                        div()
                            .w(px(56.))
                            .text_color(cx.theme().muted_foreground)
                            .child(label),
                    )
                    .child(segment(id, false))
                    .child(segment(disabled_id, true))
            }),
        );

        let cards = |id: &'static str,
                     group: &'static str,
                     options: [&'static str; 3],
                     selected,
                     indicator| {
            BaseRadioGroup::new(id)
                .axis(Axis::Horizontal)
                .aria_label(group)
                .flex()
                .flex_wrap()
                .gap_3()
                .children(options.into_iter().enumerate().map(|(i, label)| {
                    let gallery = cx.entity();
                    ChoiceItem::new((id, i), label)
                        .checked(selected == i)
                        .indicator(indicator)
                        .disabled(i == 2)
                        .radio_card(cx)
                        .set_position(i + 1, options.len())
                        .w(px(142.))
                        .when(!indicator, |item| item.justify_center())
                        .on_change(move |_, _, _, cx| {
                            gallery.update(cx, |this, cx| {
                                if indicator {
                                    this.choices.framework = i;
                                } else {
                                    this.choices.edition = i;
                                }
                                cx.notify();
                            })
                        })
                }))
        };
        v_flex()
            .w_full()
            .gap_2()
            .child(demo_group("基础与禁用", basic, cx))
            .child(demo_group("分段单选 · 统计周期", segments, cx))
            .child(demo_group(
                "卡片单选 · 界面框架",
                cards(
                    "framework",
                    "界面框架",
                    ["GPUI", "Avalonia", "WPF"],
                    state.framework,
                    true,
                ),
                cx,
            ))
            .child(demo_group(
                "纯文字卡片 · 版本",
                cards(
                    "edition",
                    "版本",
                    ["个人版", "团队版", "企业版"],
                    state.edition,
                    false,
                ),
                cx,
            ))
    }
}

#[cfg(test)]
#[path = "choices/tests.rs"]
mod tests;
