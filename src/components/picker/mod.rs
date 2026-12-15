//! 日期和时间选择器。值和键盘输入交给 GPUI Kit 的日期、分段时间状态管理。
//!
//! 在视图初始化时创建并保存状态。非默认格式应在选择器上显式设置，确保
//! 分段输入框和弹出的滚动列表使用同一种时制与精度。
//!
//! ```no_run
//! use gpui_kit::{Entity, IntoElement, ParentElement as _};
//! use gpui_kit::component::{
//!     date_picker::DatePickerState, time_field::{HourCycle, TimeFieldState, TimePrecision}, v_flex,
//! };
//! use gpui_semi::{SemiDatePicker, SemiTimePicker};
//!
//! fn schedule(date: &Entity<DatePickerState>, time: &Entity<TimeFieldState>) -> impl IntoElement {
//!     v_flex()
//!         .child(SemiDatePicker::new("date", date).cleanable(true).placeholder("选择日期"))
//!         .child(SemiTimePicker::new("time", time)
//!             .hour_cycle(HourCycle::H12)
//!             .precision(TimePrecision::Second))
//! }
//! ```

mod extra;
pub use extra::{DatePart, DateParts, SemiCalendar, SemiColorPicker};

use crate::{ButtonKind, FieldAppearance, SemiButton as _};
use gpui_kit::assets::IconName;
use gpui_kit::base::{Radio, RadioGroup, TestSupportExt as _};
use gpui_kit::component::{
    ActiveTheme as _, Disableable as _, Sizable, Size,
    button::{Button, ButtonVariants as _},
    date_picker::{DatePicker, DatePickerState, DateRangePreset},
    h_flex,
    popover::{Popover, PopoverState},
    time_field::{HourCycle, TimeField, TimeFieldEvent, TimeFieldState, TimePrecision},
    v_flex,
};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use jiff::civil::Time;

#[cfg(test)]
mod tests;

struct Frame {
    id: ElementId,
    label: SharedString,
    appearance: FieldAppearance,
    size: Size,
    disabled: bool,
}

impl Frame {
    fn new(id: impl Into<ElementId>, label: &'static str) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            appearance: FieldAppearance::Filled,
            size: Size::Medium,
            disabled: false,
        }
    }

    fn render(self, control: impl IntoElement, focused: bool, cx: &App) -> impl IntoElement {
        let theme = cx.theme();
        let (fill, border) = match self.appearance {
            FieldAppearance::Filled => (theme.secondary, theme.transparent),
            FieldAppearance::Bordered => (theme.background, theme.input),
            FieldAppearance::Plain => (theme.transparent, theme.transparent),
        };
        let border = if focused && !self.disabled {
            theme.ring
        } else {
            border
        };
        div()
            .id(self.id)
            .test_support()
            .relative()
            .w_full()
            .role(Role::Group)
            .aria_label(self.label)
            .rounded(theme.radius)
            .bg(fill)
            .when(
                !self.disabled && self.appearance == FieldAppearance::Filled,
                |root| root.hover(|style| style.bg(theme.secondary_hover)),
            )
            .child(control)
            .child(
                div()
                    .absolute()
                    .inset_0()
                    .rounded(theme.radius)
                    .border_1()
                    .border_color(border),
            )
    }
}

/// 填充式日期选择框。传入单日或区间的 [`DatePickerState`]，保留原生日历、时间编辑与清除行为。
#[derive(IntoElement)]
pub struct SemiDatePicker {
    frame: Frame,
    picker: DatePicker,
}

impl SemiDatePicker {
    pub fn new(id: impl Into<ElementId>, state: &Entity<DatePickerState>) -> Self {
        Self {
            frame: Frame::new(id, "日期"),
            picker: DatePicker::new(state)
                .placeholder("请选择日期")
                .appearance(false),
        }
    }

    pub fn placeholder(mut self, value: impl Into<SharedString>) -> Self {
        self.picker = self.picker.placeholder(value);
        self
    }

    pub fn accessibility_label(mut self, value: impl Into<SharedString>) -> Self {
        self.frame.label = value.into();
        self
    }

    pub fn appearance(mut self, appearance: FieldAppearance) -> Self {
        self.frame.appearance = appearance;
        self
    }

    pub fn cleanable(mut self, cleanable: bool) -> Self {
        self.picker = self.picker.cleanable(cleanable);
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.frame.disabled = disabled;
        self
    }

    pub fn presets(mut self, presets: Vec<DateRangePreset>) -> Self {
        self.picker = self.picker.presets(presets);
        self
    }
}

impl Sizable for SemiDatePicker {
    fn with_size(mut self, size: impl Into<Size>) -> Self {
        self.frame.size = size.into();
        self
    }
}

impl RenderOnce for SemiDatePicker {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let focused = self.picker.focus_handle(cx).contains_focused(window, cx);
        let picker = self
            .picker
            .with_size(self.frame.size)
            .disabled(self.frame.disabled)
            .when(self.frame.disabled, |control| control.opacity(0.5));
        self.frame.render(picker, focused, cx)
    }
}

/// 分段编辑与滚动列表共用 `TimeFieldState`。键盘输入即时生效，弹层内的选择在确认后
/// 才写回，并发出同一个 `TimeFieldEvent::Change`。弹层默认采用 24 小时制、精确到分。
/// Kit 未公开状态中的格式。若宿主预先设置了 12 小时制或秒精度，请同时通过
/// [`Self::hour_cycle`] 和 [`Self::precision`] 设置相应选项，使输入框与弹层一致。
#[derive(IntoElement)]
pub struct SemiTimePicker {
    frame: Frame,
    state: Entity<TimeFieldState>,
    cycle: Option<HourCycle>,
    precision: Option<TimePrecision>,
}

impl SemiTimePicker {
    pub fn new(id: impl Into<ElementId>, state: &Entity<TimeFieldState>) -> Self {
        Self {
            frame: Frame::new(id, "时间"),
            state: state.clone(),
            cycle: None,
            precision: None,
        }
    }

    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.frame.label = label.into();
        self
    }

    pub fn appearance(mut self, appearance: FieldAppearance) -> Self {
        self.frame.appearance = appearance;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.frame.disabled = disabled;
        self
    }

    pub fn hour_cycle(mut self, cycle: HourCycle) -> Self {
        self.cycle = Some(cycle);
        self
    }

    pub fn precision(mut self, precision: TimePrecision) -> Self {
        self.precision = Some(precision);
        self
    }

    fn popup(&self, window: &mut Window, cx: &mut App) -> Popover {
        let cycle = self.cycle.unwrap_or_default();
        let precision = self.precision.unwrap_or_default();
        let state = self.state.clone();
        let draft = window.use_keyed_state(("time-draft", state.entity_id()), cx, |_, cx| {
            Draft::new(state.read(cx).time(), cycle)
        });
        let target = self.state.clone();
        let open_draft = draft.clone();
        Popover::new("clock-menu")
            .anchor(Anchor::TopRight)
            .trigger(
                Button::new("open-clock")
                    .ghost()
                    .xsmall()
                    .icon(IconName::Clock)
                    .accessibility_label(format!("选择{}", self.frame.label)),
            )
            .on_open_change(move |open, _, cx| {
                if *open {
                    let time = state.read(cx).time();
                    open_draft.update(cx, |draft, cx| {
                        *draft = Draft::new(time, cycle);
                        cx.notify();
                    });
                }
            })
            .content(move |_, _, cx| {
                let columns = h_flex()
                    .items_start()
                    .gap_1()
                    .child(column(
                        &draft,
                        if cycle == HourCycle::H12 {
                            Part::Hour12
                        } else {
                            Part::Hour
                        },
                        cx,
                    ))
                    .child(column(&draft, Part::Minute, cx))
                    .when(precision == TimePrecision::Second, |row| {
                        row.child(column(&draft, Part::Second, cx))
                    })
                    .when(cycle == HourCycle::H12, |row| {
                        row.child(column(&draft, Part::Period, cx))
                    });
                let target = target.clone();
                let selection = draft.clone();
                let actions = h_flex()
                    .justify_end()
                    .gap_2()
                    .pt_2()
                    .border_t_1()
                    .border_color(cx.theme().border)
                    .child(
                        Button::new("cancel-time")
                            .small()
                            .ghost()
                            .label("取消")
                            .on_click(
                                cx.listener(|popover, _, window, cx| popover.dismiss(window, cx)),
                            ),
                    )
                    .child(
                        Button::new("apply-time")
                            .small()
                            .solid(ButtonKind::Primary, cx)
                            .label("确定")
                            .on_click(cx.listener(move |popover, _, window, cx| {
                                let value = selection.read(cx).value;
                                target.update(cx, |field, cx| {
                                    if field.time() != value {
                                        field.set_time(value, window, cx);
                                        cx.emit(TimeFieldEvent::Change(field.time()));
                                    }
                                });
                                popover.dismiss(window, cx);
                            })),
                    );
                v_flex().gap_2().child(columns).child(actions)
            })
    }
}

impl Sizable for SemiTimePicker {
    fn with_size(mut self, size: impl Into<Size>) -> Self {
        self.frame.size = size.into();
        self
    }
}

impl RenderOnce for SemiTimePicker {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        // 未指定格式时保留宿主已有的设置，尤其不能在重绘时把已保存的秒清零。
        if self.precision.is_some() || self.cycle.is_some() {
            self.state.update(cx, |field, cx| {
                if let Some(precision) = self.precision {
                    field.set_precision(precision, window, cx);
                }
                if let Some(cycle) = self.cycle {
                    field.set_hour_cycle(cycle, window, cx);
                }
            });
        }
        let focused = self.state.read(cx).focus_handle(cx).is_focused(window);
        let input = TimeField::new(&self.state)
            .with_size(self.frame.size)
            .disabled(self.frame.disabled)
            .border_0()
            .bg(cx.theme().transparent)
            .flex_1()
            .min_w_0();
        let row = h_flex()
            .w_full()
            .pl_1()
            .pr_1()
            .child(input)
            .when(!self.frame.disabled, |row| {
                row.child(self.popup(window, cx))
            });
        self.frame.render(row, focused, cx)
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Part {
    Hour,
    Hour12,
    Minute,
    Second,
    Period,
}

fn adjust(time: Time, part: Part, value: i8) -> Time {
    let edit = time.with();
    let edit = match part {
        Part::Hour => edit.hour(value),
        Part::Hour12 => edit.hour(time.hour() / 12 * 12 + value % 12),
        Part::Minute => edit.minute(value),
        Part::Second => edit.second(value),
        Part::Period => edit.hour(time.hour() % 12 + value * 12),
    };
    edit.build().unwrap_or(time)
}

struct Draft {
    value: Time,
    scroll: [ScrollHandle; 3],
}

impl Draft {
    fn new(value: Time, cycle: HourCycle) -> Self {
        let scroll = std::array::from_fn(|_| ScrollHandle::new());
        let hour = if cycle == HourCycle::H12 {
            (value.hour() + 11) % 12
        } else {
            value.hour()
        };
        for (handle, position) in scroll.iter().zip([hour, value.minute(), value.second()]) {
            handle.scroll_to_top_of_item((position as usize).saturating_sub(2));
        }
        Self { value, scroll }
    }
}

fn column(draft: &Entity<Draft>, part: Part, cx: &Context<PopoverState>) -> Div {
    let time = draft.read(cx).value;
    let (id, title, value, range, index) = match part {
        Part::Hour => ("hour", "时", time.hour(), 0..24, 0),
        Part::Hour12 => ("hour", "时", (time.hour() + 11) % 12 + 1, 1..13, 0),
        Part::Minute => ("minute", "分", time.minute(), 0..60, 1),
        Part::Second => ("second", "秒", time.second(), 0..60, 2),
        Part::Period => ("period", "时段", time.hour() / 12, 0..2, 0),
    };
    let theme = cx.theme();
    let buttons = RadioGroup::new(id)
        .axis(Axis::Vertical)
        .aria_label(title)
        .flex()
        .flex_col()
        .flex_none()
        .w_full()
        .h(px(140.))
        .overflow_y_scroll()
        .when(part != Part::Period, |group| {
            group.track_scroll(&draft.read(cx).scroll[index])
        })
        .children(range.clone().map(|item| {
            let selection = draft.clone();
            let label = match part {
                Part::Period if item == 0 => "AM".to_owned(),
                Part::Period => "PM".to_owned(),
                _ => format!("{item:02}"),
            };
            Radio::new((id, item as usize))
                .checked(value == item)
                .accessibility_label(format!("{label} {title}"))
                .flex()
                .flex_none()
                .w_full()
                .h(px(28.))
                .items_center()
                .justify_center()
                .rounded(theme.radius)
                .cursor_pointer()
                .when(value == item, |option| {
                    option
                        .bg(theme.primary.opacity(0.12))
                        .text_color(theme.primary)
                })
                .when(value != item, |option| {
                    option.hover(|style| style.bg(theme.secondary_hover))
                })
                .focus_visible(|style| style.underline().text_color(theme.primary))
                .child(label)
                .on_change(move |_, _, _, cx| {
                    selection.update(cx, |draft, cx| {
                        draft.value = adjust(draft.value, part, item);
                        if part != Part::Period {
                            draft.scroll[index].scroll_to_item((item - range.start) as usize);
                        }
                        cx.notify();
                    });
                })
        }));
    v_flex()
        .gap_1()
        .w(px(60.))
        .child(
            div()
                .text_center()
                .text_xs()
                .text_color(theme.muted_foreground)
                .child(title),
        )
        .child(buttons)
}
