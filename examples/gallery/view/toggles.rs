//! Semi.Avalonia 的默认、强调、加载及带开关标记的变体。

use super::{Gallery, demo_group};
use gpui_kit::component::{ActiveTheme as _, h_flex, v_flex};
use gpui_kit::{Context, Div, ParentElement as _, Styled as _, div, px};
use gpui_semi::components::toggle::{ToggleSize, ToggleSwitch};
use std::collections::HashMap;

#[derive(Default)]
pub(super) struct Switches {
    values: HashMap<&'static str, bool>,
}

impl Gallery {
    fn switch(&self, id: &'static str, initial: bool, cx: &Context<Self>) -> ToggleSwitch {
        let checked = self.switches.values.get(id).copied().unwrap_or(initial);
        ToggleSwitch::new(id)
            .checked(checked)
            .on_change(cx.listener(move |this, next: &bool, _, cx| {
                this.switches.values.insert(id, *next);
                cx.notify();
            }))
    }

    pub(super) fn render_switches(&self, cx: &Context<Self>) -> Div {
        let row = || h_flex().flex_wrap().gap_6();
        let normal = row()
            .child(self.switch("wifi", true, cx).label("无线网络"))
            .child(self.switch("switch-bluetooth", false, cx).label("蓝牙"))
            .child(
                ToggleSwitch::new("switch-off-disabled")
                    .label("禁用关闭")
                    .disabled(true),
            )
            .child(
                ToggleSwitch::new("switch-disabled")
                    .checked(true)
                    .label("禁用开启")
                    .disabled(true),
            );
        let accent = row()
            .child(
                self.switch("accent-sync", true, cx)
                    .accent(true)
                    .label("自动同步"),
            )
            .child(
                self.switch("accent-backup", false, cx)
                    .accent(true)
                    .label("备份"),
            )
            .child(
                ToggleSwitch::new("accent-off-disabled")
                    .label("禁用关闭")
                    .accent(true)
                    .disabled(true),
            )
            .child(
                ToggleSwitch::new("accent-on-disabled")
                    .label("禁用开启")
                    .accent(true)
                    .checked(true)
                    .disabled(true),
            );

        let sizes = [
            (ToggleSize::Small, "小号", "switch-small", "switch-small-on"),
            (
                ToggleSize::Medium,
                "默认",
                "switch-default",
                "switch-default-on",
            ),
            (ToggleSize::Large, "大号", "switch-large", "switch-large-on"),
        ];
        let group = || h_flex().w(px(144.)).justify_between().items_center();
        let muted = cx.theme().muted_foreground;
        let matrix = v_flex()
            .gap_3()
            .child(
                h_flex()
                    .gap_6()
                    .text_xs()
                    .text_color(muted)
                    .child(div().w(px(60.)).child("尺寸"))
                    .child(group().justify_center().child("可切换"))
                    .child(group().justify_center().child("加载中")),
            )
            .children(sizes.map(|(size, name, off, on)| {
                let pair = |loading: bool| {
                    let cell = |id: &'static str, initial| {
                        let (switch, state) = if loading {
                            (
                                ToggleSwitch::new((gpui_kit::ElementId::from(id), "loading"))
                                    .checked(initial)
                                    .loading(true),
                                "加载中",
                            )
                        } else {
                            (self.switch(id, initial, cx), "可切换")
                        };
                        let index = if initial { 2 } else { 1 };
                        h_flex().justify_center().w(px(54.)).child(
                            switch
                                .size(size)
                                .accessibility_label(format!("{name} {state} {index}")),
                        )
                    };
                    group().child(cell(off, false)).child(cell(on, true))
                };
                h_flex()
                    .gap_6()
                    .child(div().w(px(60.)).child(name))
                    .child(pair(false))
                    .child(pair(true))
            }));

        let symbols = row()
            .child(
                self.switch("switch-symbol", true, cx)
                    .symbols('关', '开')
                    .accessibility_label("默认文字开关"),
            )
            .child(
                self.switch("switch-binary", false, cx)
                    .symbols('〇', '｜')
                    .accessibility_label("默认符号开关"),
            )
            .child(
                self.switch("switch-symbol-large", false, cx)
                    .size(ToggleSize::Large)
                    .symbols('关', '开')
                    .accessibility_label("大号文字开关"),
            )
            .child(
                self.switch("switch-binary-large", true, cx)
                    .size(ToggleSize::Large)
                    .symbols('〇', '｜')
                    .accessibility_label("大号符号开关"),
            );

        v_flex()
            .w_full()
            .gap_2()
            .child(demo_group("基础开关", normal, cx))
            .child(demo_group("强调色 Accent", accent, cx))
            .child(demo_group("尺寸与加载状态", matrix, cx))
            .child(demo_group("内嵌文字与符号", symbols, cx))
    }
}

#[cfg(test)]
#[path = "toggles/tests.rs"]
mod tests;
