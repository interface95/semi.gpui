use super::{Part, adjust};
use jiff::civil::time;

#[test]
fn changing_twelve_hour_parts_keeps_the_correct_half_day() {
    let noon = time(12, 30, 20, 0);
    let midnight = time(0, 30, 20, 0);
    assert_eq!(adjust(noon, Part::Period, 0), midnight);
    assert_eq!(adjust(midnight, Part::Period, 1), noon);
    assert_eq!(adjust(noon, Part::Hour12, 1), time(13, 30, 20, 0));
    assert_eq!(adjust(midnight, Part::Hour12, 12), midnight);
    assert_eq!(adjust(noon, Part::Hour, 23), time(23, 30, 20, 0));
    assert_eq!(adjust(noon, Part::Minute, 15), time(12, 15, 20, 0));
    assert_eq!(adjust(noon, Part::Second, 59), time(12, 30, 59, 0));
}

use super::{SemiDatePicker, SemiTimePicker};
use crate::FieldAppearance;
use gpui_kit::component::{
    ActiveTheme as _, Sizable as _,
    date_picker::{DatePickerState, DateRangePreset},
    time_field::{HourCycle, TimeFieldEvent, TimeFieldState, TimePrecision},
    v_flex,
};
use gpui_kit::test::TestWindowExt as _;
use gpui_kit::{
    AppContext, Context, Entity, IntoElement, ParentElement as _, Render, Role, Styled as _,
    Subscription, TestAppContext, Window, base, px, size,
};
use jiff::civil::{Time, date};

struct Pickers {
    date: Entity<DatePickerState>,
    time: Entity<TimeFieldState>,
    locked: Entity<TimeFieldState>,
    changes: Vec<Time>,
    _subscription: Subscription,
}

impl Render for Pickers {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        v_flex()
            .p_4()
            .gap_3()
            .w(px(280.))
            .child(
                SemiDatePicker::new("event-day", &self.date)
                    .accessibility_label("活动日期")
                    .placeholder("选择日期")
                    .presets(vec![DateRangePreset::single("活动日", date(2026, 6, 3))])
                    .cleanable(true)
                    .disabled(false)
                    .appearance(FieldAppearance::Bordered)
                    .small(),
            )
            .child(
                SemiTimePicker::new("event-time", &self.time)
                    .hour_cycle(HourCycle::H12)
                    .precision(TimePrecision::Second)
                    .accessibility_label("活动时间")
                    .large(),
            )
            .child(
                SemiTimePicker::new("locked-time", &self.locked)
                    .appearance(FieldAppearance::Plain)
                    .disabled(true),
            )
    }
}

#[gpui_kit::test]
fn picker_host_gets_one_change_only_when_a_new_time_is_confirmed(cx: &mut TestAppContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        crate::init(cx);
        cx.set_reduce_motion(true);
    });
    let mut control = None;
    let handle = cx.open_window(size(px(600.), px(620.)), |window, cx| {
        let view = cx.new(|cx: &mut Context<Pickers>| {
            let state = cx.new(|cx| {
                let mut field = TimeFieldState::new(window, cx).precision(TimePrecision::Second);
                field.set_time(time(14, 12, 8, 0), window, cx);
                field
            });
            let subscription = cx.subscribe(&state, |this, _, event: &TimeFieldEvent, _| {
                let TimeFieldEvent::Change(value) = event;
                this.changes.push(*value);
            });
            Pickers {
                date: cx.new(|cx| DatePickerState::new(window, cx)),
                time: state,
                locked: cx.new(|cx| {
                    let mut field =
                        TimeFieldState::new(window, cx).precision(TimePrecision::Second);
                    field.set_time(time(23, 58, 34, 0), window, cx);
                    field
                }),
                changes: Vec::new(),
                _subscription: subscription,
            }
        });
        control = Some(view.clone());
        base::Root::new(view, window, cx)
    });
    let control = control.unwrap();
    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);
        assert_eq!(control.read(cx).locked.read(cx).time(), time(23, 58, 34, 0));
        let frame = window.find("event-time");
        assert_eq!(frame.label(), Some("活动时间"));
        assert!(
            window
                .painted_quads()
                .iter()
                .any(|q| q.bounds == frame.bounds().scale(window.scale_factor())
                    && q.background == cx.theme().secondary.into())
        );
        assert!(
            window
                .within("locked-time")
                .try_find("open-clock")
                .is_none()
        );
        window.click("event-day", cx);
        window.click(("preset", 0usize), cx);
        assert_eq!(
            control.read(cx).date.read(cx).date().start(),
            Some(date(2026, 6, 3))
        );
        window.within("event-day").click("clean", cx);
        window.click("open-clock", cx);
        window.click(("second", 9usize), cx);
        assert_eq!(window.find(("second", 9usize)).checked(), Some(true));
        window.click("cancel-time", cx);
        assert_eq!(control.read(cx).time.read(cx).time(), time(14, 12, 8, 0));
        window.click("open-clock", cx);
        window.click(("period", 0usize), cx);
        window.click(("hour", 3usize), cx);
        window.click(("minute", 13usize), cx);
        window.click(("second", 9usize), cx);
        window.click("apply-time", cx);
        assert_eq!(control.read(cx).time.read(cx).time(), time(3, 13, 9, 0));
        let displayed = window
            .within("event-time")
            .find_all_by_role(Role::TimeInput);
        assert_eq!(displayed[0].value(), Some("03:13:09 AM"));
        window.click("open-clock", cx);
        window.click("apply-time", cx);
    })
    .unwrap();
    cx.run_until_parked();
    cx.update(|cx| assert_eq!(control.read(cx).changes, vec![time(3, 13, 9, 0)]));
}

struct Booking {
    selected: Entity<DatePickerState>,
    month: Entity<gpui_kit::component::calendar::CalendarState>,
    tint: Entity<gpui_kit::component::color_picker::ColorPickerState>,
    changed: Option<jiff::civil::Date>,
}

impl Render for Booking {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        use super::{DateParts, SemiCalendar, SemiColorPicker};
        v_flex()
            .w(px(310.))
            .gap_2()
            .child(
                DateParts::new("schedule", &self.selected)
                    .disabled_matcher(vec![0, 6])
                    .on_change(cx.listener(|this, value, _, cx| {
                        this.changed = Some(*value);
                        cx.notify();
                    })),
            )
            .child(
                SemiColorPicker::new(&self.tint)
                    .presets(vec![gpui_kit::rgb(0x3676cf).into()])
                    .accessibility_label("日程颜色"),
            )
            .child(
                SemiCalendar::new(&self.month)
                    .months(1)
                    .first_day_of_week(jiff::civil::Weekday::Monday),
            )
    }
}

#[gpui_kit::test]
fn date_parts_preserve_disallowed_days_and_report_accepted_changes(cx: &mut TestAppContext) {
    use gpui_kit::component::{calendar::CalendarState, color_picker::ColorPickerState};
    let friday = date(2026, 12, 18);
    cx.update(|cx| {
        gpui_kit::init(cx);
        crate::init(cx);
    });
    let (host, screen) = cx.add_window_view(|window, cx| Booking {
        selected: cx.new(|cx| {
            let mut state = DatePickerState::new(window, cx).disabled_matcher(vec![0, 6]);
            state.set_date(friday, window, cx);
            state
        }),
        month: cx.new(|cx| CalendarState::new(window, cx)),
        tint: cx.new(|cx| ColorPickerState::new(window, cx)),
        changed: None,
    });
    screen.update(|w, cx| {
        w.render_frame(cx);
        assert_eq!(w.find(("part-next", 2usize)).disabled(), Some(true));
        w.click(("part-next", 2usize), cx);
        assert_eq!(host.read(cx).selected.read(cx).date().start(), Some(friday));
        assert!(host.read(cx).changed.is_none());
        w.click(("part-back", 2usize), cx);
        assert_eq!(host.read(cx).changed, Some(date(2026, 12, 17)));
    });
}
