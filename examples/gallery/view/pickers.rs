//! 各示例分别持有 Kit 状态，切换主题、收起侧栏或切页都不会重置用户的选择。

use super::{Gallery, demo_group};
use gpui_kit::component::{
    ActiveTheme as _, Sizable as _, Size,
    button::Button,
    date_picker::{DatePickerState, DateRangePreset},
    h_flex,
    time_field::{HourCycle, TimeFieldState, TimePrecision},
    v_flex,
};
use gpui_kit::*;
use gpui_semi::{ButtonKind, FieldAppearance, SemiButton as _, SemiDatePicker, SemiTimePicker};
use jiff::{
    ToSpan as _, ZonedDateTime,
    civil::{Weekday, time},
};

#[cfg(test)]
#[path = "pickers/tests.rs"]
mod tests;

pub(super) struct Pickers {
    single: Entity<DatePickerState>,
    formatted: Entity<DatePickerState>,
    range: Entity<DatePickerState>,
    combined: Entity<DatePickerState>,
    weekday: Entity<DatePickerState>,
    date_sizes: [Entity<DatePickerState>; 3],
    date_disabled: Entity<DatePickerState>,
    date_bordered: Entity<DatePickerState>,
    basic: Entity<TimeFieldState>,
    twelve: Entity<TimeFieldState>,
    seconds: Entity<TimeFieldState>,
    quarter: Entity<TimeFieldState>,
    time_sizes: [Entity<TimeFieldState>; 3],
    time_disabled: Entity<TimeFieldState>,
    time_bordered: Entity<TimeFieldState>,
}

impl Pickers {
    pub(super) fn new(window: &mut Window, cx: &mut Context<Gallery>) -> Self {
        let today = ZonedDateTime::now().date();
        let mut date = |format: &'static str, initial: bool| {
            cx.new(|cx| {
                let mut picker = DatePickerState::new(window, cx)
                    .date_format(format)
                    .first_day_of_week(Weekday::Monday);
                if initial {
                    picker.set_date(today, window, cx);
                }
                picker
            })
        };
        let single = date("%Y-%m-%d", false);
        let formatted = date("%Y 年 %m 月 %d 日", true);
        let date_sizes = std::array::from_fn(|_| date("%Y-%m-%d", true));
        let date_disabled = date("%Y-%m-%d", true);
        let date_bordered = date("%Y-%m-%d", false);
        let weekday = cx.new(|cx| {
            DatePickerState::new(window, cx)
                .first_day_of_week(Weekday::Monday)
                .date_format("%Y-%m-%d")
                .disabled_matcher(vec![0, 6])
        });
        let range = cx.new(|cx| {
            DatePickerState::range(window, cx)
                .first_day_of_week(Weekday::Monday)
                .date_format("%Y-%m-%d")
        });
        let combined = cx.new(|cx| {
            let mut picker = DatePickerState::new(window, cx)
                .date_format("%Y-%m-%d  %H:%M")
                .time_precision(TimePrecision::Minute)
                .default_time(time(9, 30, 0, 0));
            picker.set_date(today, window, cx);
            picker
        });
        let mut clock = |hour, minute, second| {
            cx.new(|cx| {
                let mut field = TimeFieldState::new(window, cx).precision(if second == 0 {
                    TimePrecision::Minute
                } else {
                    TimePrecision::Second
                });
                field.set_time(time(hour, minute, second, 0), window, cx);
                field
            })
        };
        Self {
            single,
            formatted,
            weekday,
            range,
            combined,
            date_sizes,
            date_disabled,
            date_bordered,
            basic: clock(9, 30, 0),
            twelve: clock(17, 45, 0),
            seconds: clock(9, 30, 15),
            quarter: clock(14, 0, 0),
            time_sizes: std::array::from_fn(|_| clock(9, 30, 0)),
            time_disabled: clock(12, 30, 0),
            time_bordered: clock(18, 45, 0),
        }
    }
}

fn row() -> Div {
    h_flex().w_full().flex_wrap().gap_3().items_center()
}

fn slot(width: f32, picker: impl IntoElement) -> Div {
    div().w(px(width)).max_w_full().child(picker)
}

const SIZES: [(Size, &str); 3] = [
    (Size::Small, "小尺寸"),
    (Size::Medium, "默认尺寸"),
    (Size::Large, "大尺寸"),
];

impl Gallery {
    pub(super) fn render_date_picker(&self, cx: &Context<Self>) -> Div {
        let state = &self.pickers;
        let today = ZonedDateTime::now().date();
        let basic = row()
            .child(slot(
                216.,
                SemiDatePicker::new("date-single", &state.single)
                    .cleanable(true)
                    .accessibility_label("单日选择"),
            ))
            .child(slot(
                232.,
                SemiDatePicker::new("date-formatted", &state.formatted)
                    .cleanable(true)
                    .accessibility_label("中文日期"),
            ));
        let range = SemiDatePicker::new("date-range", &state.range)
            .cleanable(true)
            .placeholder("开始日期　–　结束日期")
            .accessibility_label("日期区间")
            .presets(
                [7, 14, 30]
                    .map(|days| {
                        DateRangePreset::range(
                            format!("最近 {days} 天"),
                            today.saturating_sub((days - 1).days()),
                            today,
                        )
                    })
                    .to_vec(),
            );
        let special = row()
            .child(slot(
                216.,
                SemiDatePicker::new("date-combined", &state.combined)
                    .accessibility_label("日期与时间")
                    .cleanable(true),
            ))
            .child(slot(
                232.,
                SemiDatePicker::new("date-weekday", &state.weekday)
                    .placeholder("仅工作日可选")
                    .accessibility_label("工作日")
                    .cleanable(true),
            ));
        let sizes = row().children(SIZES.into_iter().zip(&state.date_sizes).enumerate().map(
            |(i, ((size, label), field))| {
                slot(
                    144.,
                    SemiDatePicker::new(("date-size", i), field)
                        .accessibility_label(label)
                        .with_size(size),
                )
            },
        ));
        let variants = row()
            .child(slot(
                216.,
                SemiDatePicker::new("date-bordered", &state.date_bordered)
                    .appearance(FieldAppearance::Bordered)
                    .accessibility_label("描边日期框")
                    .cleanable(true),
            ))
            .child(slot(
                232.,
                SemiDatePicker::new("date-disabled", &state.date_disabled)
                    .accessibility_label("禁用日期框")
                    .disabled(true),
            ));
        v_flex()
            .w_full()
            .gap_2()
            .child(demo_group("单日选择与自定义格式", basic, cx))
            .child(demo_group("日期区间与快捷选择", slot(320., range), cx))
            .child(demo_group("日期时间与禁用周末", special, cx))
            .child(demo_group("尺寸", sizes, cx))
            .child(demo_group("描边与禁用", variants, cx))
    }

    pub(super) fn render_time_picker(&self, cx: &Context<Self>) -> Div {
        let state = &self.pickers;
        let basic = row()
            .child(slot(
                136.,
                SemiTimePicker::new("time-24", &state.basic).accessibility_label("24 小时时间"),
            ))
            .child(slot(
                156.,
                SemiTimePicker::new("time-12", &state.twelve)
                    .hour_cycle(HourCycle::H12)
                    .accessibility_label("12 小时时间"),
            ))
            .child(slot(
                148.,
                SemiTimePicker::new("time-seconds", &state.seconds)
                    .precision(TimePrecision::Second)
                    .accessibility_label("时分秒"),
            ));
        let presets = row()
            .child(slot(
                136.,
                SemiTimePicker::new("time-quarter", &state.quarter).accessibility_label("预约时间"),
            ))
            .children([0, 15, 30, 45].map(|minute| {
                let field = state.quarter.clone();
                Button::new(("quarter", minute as usize))
                    .light(ButtonKind::Primary, cx)
                    .small()
                    .label(format!("14:{minute:02}"))
                    .on_click(move |_, window, cx| {
                        field.update(cx, |field, cx| {
                            field.set_time(time(14, minute, 0, 0), window, cx)
                        })
                    })
            }));
        let sizes = row().children(SIZES.into_iter().zip(&state.time_sizes).enumerate().map(
            |(i, ((size, label), field))| {
                slot(
                    144.,
                    SemiTimePicker::new(("time-size", i), field)
                        .with_size(size)
                        .accessibility_label(label),
                )
            },
        ));
        let variants = row()
            .child(slot(
                144.,
                SemiTimePicker::new("time-bordered", &state.time_bordered)
                    .appearance(FieldAppearance::Bordered)
                    .accessibility_label("描边时间框"),
            ))
            .child(slot(
                144.,
                SemiTimePicker::new("time-disabled", &state.time_disabled)
                    .hour_cycle(HourCycle::H12)
                    .accessibility_label("禁用时间框")
                    .disabled(true),
            ));
        let inputs = v_flex().gap_3().child(basic).child(
            div()
                .text_sm()
                .text_color(cx.theme().muted_foreground)
                .child("点击时、分、秒输入数字，或用方向键调整。点击时钟可从列表中选择。"),
        );
        v_flex()
            .w_full()
            .gap_2()
            .child(demo_group("24 小时、12 小时与秒", inputs, cx))
            .child(demo_group("快捷预约 · 15 分钟间隔", presets, cx))
            .child(demo_group("尺寸", sizes, cx))
            .child(demo_group("描边与禁用", variants, cx))
    }
}
