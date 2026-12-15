//! 滑块和进度条的数值由各自页面持有，返回页面时保留调整结果。

#[cfg(test)]
#[path = "ranges/tests.rs"]
mod tests;

use super::{Gallery, demo_group};
use gpui_kit::component::{
    ActiveTheme as _, h_flex,
    progress::ProgressCircle,
    slider::{SliderEvent, SliderState},
    v_flex,
};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use gpui_semi::{
    components::progress::{ProgressKind, ProgressLabel, SemiProgress, SemiSlider},
    styles::EMPHASIS,
};

pub(super) struct Ranges {
    volume: Entity<SliderState>,
    stepped: Entity<SliderState>,
    interval: Entity<SliderState>,
    remaining: Entity<SliderState>,
    disabled: Entity<SliderState>,
    vertical: [Entity<SliderState>; 4],
    progress: Entity<SliderState>,
    _subscriptions: Vec<Subscription>,
}

impl Ranges {
    pub(super) fn new(cx: &mut Context<Gallery>) -> Self {
        let mut subscriptions = Vec::new();
        let mut slider = |state: SliderState| {
            let slider = cx.new(|_| state);
            subscriptions.push(cx.subscribe(&slider, |_, _, event: &SliderEvent, cx| {
                if let SliderEvent::Change(_) = event {
                    cx.notify();
                }
            }));
            slider
        };

        Self {
            volume: slider(SliderState::new().default_value(40.)),
            stepped: slider(SliderState::new().step(10.).default_value(60.)),
            interval: slider(SliderState::new().step(5.).default_value((20., 75.))),
            remaining: slider(SliderState::new().default_value(35.)),
            disabled: slider(SliderState::new().default_value(30.)),
            vertical: [
                slider(SliderState::new().default_value(55.)),
                slider(SliderState::new().step(10.).default_value(70.)),
                slider(SliderState::new().default_value(35.)),
                slider(SliderState::new().default_value(30.)),
            ],
            progress: slider(SliderState::new().step(10.).default_value(60.)),
            _subscriptions: subscriptions,
        }
    }
}

fn readout(value: impl Into<SharedString>, cx: &App) -> Div {
    div()
        .text_sm()
        .text_color(cx.theme().muted_foreground)
        .child(value.into())
}

impl Gallery {
    pub(super) fn render_sliders(&self, cx: &Context<Self>) -> Div {
        let ranges = &self.ranges;
        let horizontal = |label: &'static str, state: &Entity<SliderState>, slider: SemiSlider| {
            let value = state.read(cx).value();
            let text = if value.is_range() {
                format!("{:.0} – {:.0}", value.start(), value.end())
            } else {
                format!("{:.0}", value.start())
            };
            h_flex()
                .id(("slider-row", state.entity_id()))
                .when(value.is_range(), |row| {
                    row.role(Role::Group).aria_label(format!(
                        "下限 {:.0}，上限 {:.0}",
                        value.start(),
                        value.end()
                    ))
                })
                .w_full()
                .max_w(px(508.))
                .gap_4()
                .child(div().flex_none().w(px(88.)).child(label))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .child(slider.accessibility_label(label)),
                )
                .child(readout(text, cx).flex_none().w(px(68.)).text_right())
        };
        let rows = v_flex()
            .w_full()
            .gap_4()
            .child(horizontal(
                "音量",
                &ranges.volume,
                SemiSlider::new(&ranges.volume),
            ))
            .child(horizontal(
                "步进滑块",
                &ranges.stepped,
                SemiSlider::new(&ranges.stepped).ticks(10),
            ))
            .child(horizontal(
                "区间选择",
                &ranges.interval,
                SemiSlider::new(&ranges.interval).ticks(10),
            ))
            .child(horizontal(
                "反向填充",
                &ranges.remaining,
                SemiSlider::new(&ranges.remaining).reverse(),
            ))
            .child(horizontal(
                "禁用滑块",
                &ranges.disabled,
                SemiSlider::new(&ranges.disabled).disabled(true),
            ))
            .child(readout(
                "区间选择时，方向键调整上限，Shift + 方向键调整下限。",
                cx,
            ));

        let columns = h_flex().gap_6().items_start().children(
            ranges
                .vertical
                .iter()
                .zip(["默认", "步进", "反向", "禁用"])
                .enumerate()
                .map(|(i, (state, label))| {
                    let slider = SemiSlider::new(state)
                        .vertical()
                        .accessibility_label(format!("垂直滑块 · {label}"))
                        .when(i == 1, |slider| slider.ticks(10))
                        .when(i == 2, |slider| slider.reverse())
                        .disabled(i == 3);
                    v_flex()
                        .items_center()
                        .gap_3()
                        .w(px(64.))
                        .child(readout(
                            format!("{:.0}", state.read(cx).value().start()),
                            cx,
                        ))
                        .child(div().h(px(176.)).child(slider))
                        .child(label)
                }),
        );

        v_flex()
            .w_full()
            .gap_2()
            .child(demo_group("水平滑块", rows, cx))
            .child(demo_group("垂直滑块", columns, cx))
    }

    pub(super) fn render_progress(&self, cx: &Context<Self>) -> Div {
        let state = &self.ranges.progress;
        let value = state.read(cx).value().start();
        let color = cx.theme().primary;
        let circle = |id: &'static str, loading: bool| {
            ProgressCircle::new(id)
                .size(px(88.))
                .color(color)
                .value(value)
                .loading(loading)
                .accessibility_label(if loading { "加载中" } else { "当前进度" })
                .when(!loading, |circle| {
                    circle.child(div().font_weight(EMPHASIS).child(format!("{value:.0}%")))
                })
        };
        let controls = h_flex()
            .w_full()
            .gap_6()
            .flex_wrap()
            .child(circle("progress-circle", false))
            .child(circle("progress-indeterminate", true))
            .child(
                v_flex()
                    .flex_1()
                    .min_w(px(180.))
                    .max_w(px(320.))
                    .gap_2()
                    .child(readout("拖动滑块调节进度", cx))
                    .child(
                        SemiSlider::new(state)
                            .ticks(10)
                            .accessibility_label("调节进度"),
                    ),
            );

        let bar = |id: &'static str, placement: ProgressLabel, label: &'static str| {
            SemiProgress::new(id)
                .value(value)
                .label(placement)
                .accessibility_label(label)
        };
        let positions = v_flex()
            .w_full()
            .max_w(px(508.))
            .gap_4()
            .child(bar("progress-bar", ProgressLabel::Hidden, "当前进度条"))
            .child(bar("progress-left", ProgressLabel::Left, "百分比居左"))
            .child(bar("progress-right", ProgressLabel::Right, "百分比居右"))
            .child(
                SemiProgress::new("progress-loading")
                    .loading(true)
                    .accessibility_label("不确定进度"),
            );

        let kinds = [
            ("Primary", ProgressKind::Primary),
            ("Secondary", ProgressKind::Secondary),
            ("Tertiary", ProgressKind::Tertiary),
            ("Success", ProgressKind::Success),
            ("Warning", ProgressKind::Warning),
            ("Danger", ProgressKind::Danger),
        ];
        let colors =
            v_flex()
                .w_full()
                .max_w(px(508.))
                .gap_2()
                .children(kinds.into_iter().enumerate().map(|(index, (name, kind))| {
                    h_flex()
                        .w_full()
                        .gap_4()
                        .child(div().w(px(88.)).flex_none().child(name))
                        .child(
                            div().min_w_0().flex_1().child(
                                SemiProgress::new(("semantic-progress", index))
                                    .kind(kind)
                                    .value(value)
                                    .label(ProgressLabel::Right)
                                    .accessibility_label(name),
                            ),
                        )
                }));

        v_flex()
            .w_full()
            .gap_2()
            .child(demo_group("环形与不确定进度", controls, cx))
            .child(demo_group("百分比位置与加载状态", positions, cx))
            .child(demo_group("语义色", colors, cx))
    }
}
