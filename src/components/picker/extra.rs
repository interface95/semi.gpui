//! 内嵌日历、年月日分段调整和颜色选择。数据沿用 Kit 的状态，方便和表单共享。
use crate::{ButtonKind, SemiButton as _};
use gpui_kit::base::TestSupportExt as _;
use gpui_kit::component::{
    ActiveTheme as _, Disableable as _, Sizable as _,
    button::Button,
    calendar::{Calendar, CalendarState},
    color_picker::{ColorPickerState, ColorSelect},
    date_picker::DatePickerState,
    h_flex, v_flex,
};
use gpui_kit::*;
use jiff::{
    ToSpan as _,
    civil::{Date, Weekday},
};

/// 常驻页面的日历。调用方在 CalendarState 中设置单日、区间或禁用日期。
#[derive(IntoElement)]
pub struct SemiCalendar {
    state: Entity<CalendarState>,
    first: Weekday,
    months: usize,
}
impl SemiCalendar {
    pub fn new(state: &Entity<CalendarState>) -> Self {
        Self {
            state: state.clone(),
            first: Weekday::Monday,
            months: 1,
        }
    }
    pub fn first_day_of_week(mut self, first: Weekday) -> Self {
        self.first = first;
        self
    }
    pub fn months(mut self, count: usize) -> Self {
        self.months = count.max(1);
        self
    }
}
impl RenderOnce for SemiCalendar {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme();
        div()
            .flex_none()
            .rounded(t.radius_lg)
            .bg(t.background)
            .child(
                Calendar::new(&self.state)
                    .number_of_months(self.months)
                    .first_day_of_week(self.first),
            )
    }
}

/// 使用 Kit 的十六进制输入、色彩滑块与预设面板，默认提供当前主题的语义色。
#[derive(IntoElement)]
pub struct SemiColorPicker {
    state: Entity<ColorPickerState>,
    label: SharedString,
    presets: Option<Vec<Hsla>>,
}
impl SemiColorPicker {
    pub fn new(state: &Entity<ColorPickerState>) -> Self {
        Self {
            state: state.clone(),
            label: "选择颜色".into(),
            presets: None,
        }
    }
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }
    pub fn presets(mut self, colors: Vec<Hsla>) -> Self {
        self.presets = Some(colors);
        self
    }
}
impl RenderOnce for SemiColorPicker {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme();
        ColorSelect::new(&self.state)
            .w_full()
            .accessibility_label(self.label)
            .featured_colors(self.presets.unwrap_or_else(|| {
                vec![
                    t.primary,
                    t.info,
                    t.success,
                    t.warning,
                    t.danger,
                    t.foreground,
                ]
            }))
            .rounded(t.radius)
            .bg(t.secondary)
            .border_color(t.transparent)
    }
}

/// 按公历规则调整所选日期。月份较短时自动限制到最后一天。
#[derive(Clone, Copy, Debug)]
pub enum DatePart {
    Year,
    Month,
    Day,
}
impl DatePart {
    pub fn step(self, date: Date, forward: bool) -> Option<Date> {
        let by = if forward { 1 } else { -1 };
        let delta = match self {
            Self::Year => by.years(),
            Self::Month => by.months(),
            Self::Day => by.days(),
        };
        date.checked_add(delta).ok()
    }
}

/// 年、月、日三个独立步进器，适用于宿主控制的单日输入。
/// 与日期选择器共享一个状态。处理 `on_change` 可以将结果同步到宿主模型。
#[derive(IntoElement)]
pub struct DateParts {
    id: ElementId,
    state: Entity<DatePickerState>,
    disabled: Option<gpui_kit::component::calendar::Matcher>,
    change: Option<std::rc::Rc<DateChange>>,
}
type DateChange = dyn Fn(&Date, &mut Window, &mut App);
impl DateParts {
    pub fn new(id: impl Into<ElementId>, state: &Entity<DatePickerState>) -> Self {
        Self {
            id: id.into(),
            state: state.clone(),
            change: None,
            disabled: None,
        }
    }
    /// Kit 不公开日期输入框的禁用规则。与受限输入框配对时，请向两者传入相同的规则。
    pub fn disabled_matcher(
        mut self,
        matcher: impl Into<gpui_kit::component::calendar::Matcher>,
    ) -> Self {
        self.disabled = Some(matcher.into());
        self
    }
    pub fn on_change(mut self, f: impl Fn(&Date, &mut Window, &mut App) + 'static) -> Self {
        self.change = Some(std::rc::Rc::new(f));
        self
    }
}
impl RenderOnce for DateParts {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        use gpui_kit::assets::IconName;
        let value = self.state.read(cx).date();
        let date = value
            .start()
            .unwrap_or_else(|| jiff::ZonedDateTime::now().date());
        let parts = [
            (DatePart::Year, format!("{} 年", date.year())),
            (DatePart::Month, format!("{:02} 月", date.month())),
            (DatePart::Day, format!("{:02} 日", date.day())),
        ];
        let step = |i: usize, part: DatePart, forward: bool| {
            let state = self.state.clone();
            let event = self.change.clone();
            let next = part
                .step(date, forward)
                .filter(|day| self.disabled.as_ref().is_none_or(|rule| !rule.matched(day)));
            let (key, icon, word) = if forward {
                ("part-next", IconName::ChevronUp, "增加")
            } else {
                ("part-back", IconName::ChevronDown, "减少")
            };
            Button::new((key, i))
                .small()
                .borderless(ButtonKind::Tertiary, cx)
                .icon(icon)
                .accessibility_label(format!("{word}{}", ["年", "月", "日"][i]))
                .disabled(next.is_none() || !value.is_single())
                .on_click(move |_, window, cx| {
                    if let Some(next) = next {
                        state.update(cx, |field, cx| field.set_date(next, window, cx));
                        if let Some(event) = &event {
                            event(&next, window, cx);
                        }
                    }
                })
        };
        h_flex()
            .id(self.id)
            .test_support()
            .role(Role::Group)
            .aria_label(format!("调整日期 {date}"))
            .gap_2()
            .children(parts.into_iter().enumerate().map(|(i, (part, text))| {
                v_flex()
                    .gap_1()
                    .items_center()
                    .w(px(if i == 0 { 96. } else { 76. }))
                    .rounded(cx.theme().radius)
                    .bg(cx.theme().secondary)
                    .py_1()
                    .child(step(i, part, true))
                    .child(div().font_weight(crate::styles::EMPHASIS).child(text))
                    .child(step(i, part, false))
            }))
    }
}

#[cfg(test)]
mod tests {
    use super::{Date, DatePart};
    use jiff::civil::date;
    #[test]
    fn calendar_steps_clamp_short_months_and_stop_at_limits() {
        let leap = date(2024, 2, 29);
        assert_eq!(DatePart::Month.step(date(2024, 1, 31), true), Some(leap));
        assert_eq!(DatePart::Year.step(leap, true), Some(date(2025, 2, 28)));
        assert_eq!(DatePart::Day.step(date(2024, 3, 1), false), Some(leap));
        assert!(DatePart::Day.step(Date::MAX, true).is_none());
        assert!(DatePart::Year.step(Date::MIN, false).is_none());
    }
}
