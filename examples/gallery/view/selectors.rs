//! 日历、分段日期和颜色选择器示例。不同外观共享宿主状态。
use super::{Gallery, Page, demo_group};
use gpui_kit::base::TestSupportExt as _;
use gpui_kit::component::{
    ActiveTheme as _, Colorize as _, Sizable as _,
    button::Button,
    calendar::{CalendarState, Date},
    clipboard::Clipboard,
    color_picker::{ColorPickerEvent, ColorPickerState},
    date_picker::{DatePickerEvent, DatePickerState},
    h_flex, v_flex,
};
use gpui_kit::*;
use gpui_semi::{
    ButtonKind, DateParts, SemiButton as _, SemiCalendar, SemiColorPicker, SemiDatePicker,
};
use jiff::{ZonedDateTime, civil::Weekday};

pub(super) struct Selectors {
    calendar: Entity<CalendarState>,
    date: Entity<DatePickerState>,
    color: Entity<ColorPickerState>,
    _events: [Subscription; 3],
}

impl Selectors {
    pub(super) fn new(window: &mut Window, cx: &mut Context<Gallery>) -> Self {
        let today = ZonedDateTime::now().date();
        let calendar = cx.new(|cx| {
            let mut state = CalendarState::new(window, cx);
            state.set_date(today, window, cx);
            state
        });
        let date = cx.new(|cx| {
            let mut state = DatePickerState::new(window, cx)
                .first_day_of_week(Weekday::Monday)
                .date_format("%Y-%m-%d");
            state.set_date(today, window, cx);
            state
        });
        let color =
            cx.new(|cx| ColorPickerState::new(window, cx).default_value(cx.theme().primary));
        let events = [
            cx.observe(&calendar, |_, _, cx| cx.notify()),
            cx.subscribe(&date, |_, _, _: &DatePickerEvent, cx| cx.notify()),
            cx.subscribe(&color, |_, _, _: &ColorPickerEvent, cx| cx.notify()),
        ];
        Self {
            calendar,
            date,
            color,
            _events: events,
        }
    }
}

impl Gallery {
    pub(super) fn render_selectors(&self, cx: &Context<Self>) -> Div {
        let state = &self.selectors;
        match self.page {
            Page::ColorPicker => self.render_color(cx),
            Page::CalendarDatePicker => {
                let picker = SemiDatePicker::new("calendar-field", &state.date)
                    .accessibility_label("计划日期");
                let parts = DateParts::new("date-parts", &state.date)
                    .on_change(cx.listener(|_, _, _, cx| cx.notify()));
                v_flex().w_full().gap_2()
                    .child(demo_group("从日历选择",h_flex().gap_3().flex_wrap().child(div().w(px(252.)).child(picker))
                        .child(Button::new("date-today").light(ButtonKind::Primary,cx).label("今天").on_click(cx.listener(|this,_,w,cx|{
                            this.selectors.date.update(cx,|state,cx|state.set_date(ZonedDateTime::now().date(),w,cx));
                            cx.notify();
                        }))),cx))
                    .child(demo_group("按年、月、日调整",v_flex().gap_3().child(parts)
                        .child(div().text_sm().text_color(cx.theme().muted_foreground).child("两种输入方式同步更新。切换到较短的月份时，日期会自动调整到月末。")),cx))
            }
            _ => {
                let value = state.calendar.read(cx).date();
                let range = !value.is_single();
                let summary = match value {
                    Date::Single(Some(d)) => d.to_string(),
                    Date::Range(Some(a), Some(b)) => format!("{a} 至 {b}"),
                    Date::Range(Some(a), None) => format!("{a} 起，请选择结束日期"),
                    Date::Range(..) => "请选择起止日期".to_owned(),
                    _ => "请选择日期".to_owned(),
                };
                let prefs = h_flex().gap_2().flex_wrap().children(
                    [
                        (
                            "calendar-single",
                            "单日",
                            Date::Single(Some(ZonedDateTime::now().date())),
                        ),
                        ("calendar-range", "区间", Date::Range(None, None)),
                        (
                            "calendar-reset",
                            "清空",
                            if range {
                                Date::Range(None, None)
                            } else {
                                Date::Single(None)
                            },
                        ),
                    ]
                    .into_iter()
                    .map(|(id, label, date)| {
                        let active =
                            id != "calendar-reset" && date.is_single() == value.is_single();
                        let kind = if active {
                            ButtonKind::Primary
                        } else {
                            ButtonKind::Tertiary
                        };
                        Button::new(id)
                            .small()
                            .light(kind, cx)
                            .label(label)
                            .on_click(cx.listener(move |this, _, w, cx| {
                                this.selectors
                                    .calendar
                                    .update(cx, |field, cx| field.set_date(date, w, cx));
                                cx.notify();
                            }))
                    }),
                );
                v_flex().p_3().gap_3().child(prefs).child(
                    h_flex()
                        .w_full()
                        .items_start()
                        .flex_wrap()
                        .gap_4()
                        .child(SemiCalendar::new(&state.calendar))
                        .child(
                            v_flex()
                                .gap_2()
                                .min_w(px(160.))
                                .max_w_full()
                                .flex_1()
                                .p_3()
                                .bg(cx.theme().secondary)
                                .rounded(cx.theme().radius_lg)
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(cx.theme().muted_foreground)
                                        .child(if range {
                                            "日期区间"
                                        } else {
                                            "所选日期"
                                        }),
                                )
                                .child(
                                    div()
                                        .id("calendar-value")
                                        .test_support()
                                        .role(Role::Status)
                                        .aria_label(if range {
                                            summary.clone()
                                        } else {
                                            format!("所选日期 {summary}")
                                        })
                                        .font_weight(gpui_semi::styles::EMPHASIS)
                                        .child(summary),
                                ),
                        ),
                )
            }
        }
    }

    fn render_color(&self, cx: &Context<Self>) -> Div {
        let t = cx.theme();
        let state = &self.selectors.color;
        let palette = [
            t.primary,
            t.success,
            t.warning,
            t.danger,
            t.info,
            t.foreground,
        ];
        let current = state.read(cx).value().unwrap_or(t.primary);
        let hex = current.to_hex();
        let preview = h_flex()
            .gap_3()
            .flex_wrap()
            .child(
                div()
                    .size(px(72.))
                    .bg(current)
                    .rounded(t.radius_lg)
                    .border_1()
                    .border_color(t.border),
            )
            .child(
                v_flex()
                    .gap_1()
                    .child(
                        div()
                            .text_xs()
                            .text_color(t.muted_foreground)
                            .child("当前颜色"),
                    )
                    .child(
                        h_flex()
                            .gap_2()
                            .child(
                                div()
                                    .id("color-value")
                                    .test_support()
                                    .role(Role::Status)
                                    .aria_label(hex.clone())
                                    .font_weight(gpui_semi::styles::EMPHASIS)
                                    .child(hex.clone()),
                            )
                            .child(
                                Clipboard::new(SharedString::from(format!("color-{hex}")))
                                    .value(hex),
                            ),
                    ),
            );
        let presets = h_flex()
            .gap_3()
            .flex_wrap()
            .children(palette.into_iter().enumerate().map(|(i, color)| {
                let selected = color == current;
                Button::new(("color-chip", i))
                    .borderless(ButtonKind::Tertiary, cx)
                    .accessibility_label(format!("使用 {}", color.to_hex()))
                    .aria_selected(selected)
                    .p_0()
                    .child(
                        div()
                            .size(px(26.))
                            .rounded(t.radius)
                            .bg(color)
                            .border_color(if selected {
                                t.foreground
                            } else {
                                t.transparent
                            })
                            .border_2(),
                    )
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.selectors
                            .color
                            .update(cx, |state, cx| state.set_value(color, window, cx));
                        cx.notify();
                    }))
            }));
        v_flex()
            .gap_2()
            .w_full()
            .child(demo_group(
                "自定义颜色",
                h_flex()
                    .flex_wrap()
                    .gap_6()
                    .child(div().w(px(224.)).child(SemiColorPicker::new(state)))
                    .child(preview),
                cx,
            ))
            .child(demo_group("当前主题色", presets, cx))
    }
}
