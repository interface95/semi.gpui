use crate::view::{
    Page,
    test_support::{open_page, with_page},
};
use gpui_kit::test::{TestQueryExt as _, TestWindowExt as _};
use gpui_kit::{AppContext as _, Role, TestAppContext, Window, px};
use jiff::ZonedDateTime;

fn read_time(window: &mut Window, id: &'static str) -> String {
    window.within(id).find_all_by_role(Role::TimeInput)[0]
        .value()
        .unwrap()
        .to_owned()
}

#[gpui_kit::test]
fn date_picker_selects_and_clears_without_losing_other_dates(cx: &mut TestAppContext) {
    let handle = open_page(cx, Page::DatePicker, 1280., 820.);
    let today = ZonedDateTime::now().date();
    let date = today.with().day(12).build().unwrap().to_string();
    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);
        window.click("date-single", cx);
        let day = window.find_by_label(&date);
        window.click(day.path().last().unwrap().clone(), cx);
    })
    .unwrap();
    cx.run_until_parked();
    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);
        assert_eq!(
            window
                .within("date-single")
                .find_all_by_role(Role::ComboBox)[0]
                .value(),
            Some(date.as_str())
        );
        window.within("date-single").click("clean", cx);
        assert_eq!(
            window
                .within("date-single")
                .find_all_by_role(Role::ComboBox)[0]
                .value(),
            None
        );
        assert!(
            window
                .within("date-disabled")
                .find_all_by_role(Role::ComboBox)[0]
                .disabled()
                .unwrap()
        );
        window.click("date-disabled", cx);
        assert!(window.try_find_by_label(&date).is_none());
        window.click("date-range", cx);
        window.click(("preset", 0usize), cx);
        let selected = window.within("date-range").find_all_by_role(Role::ComboBox)[0]
            .value()
            .unwrap()
            .to_owned();
        window.click("toggle-mode", cx);
        window.click("TimePicker", cx);
        window.click("DatePicker", cx);
        assert_eq!(
            window.within("date-range").find_all_by_role(Role::ComboBox)[0].value(),
            Some(selected.as_str())
        );
    })
    .unwrap();
}

#[gpui_kit::test]
fn time_picker_confirm_cancel_and_key_edits_are_independent(cx: &mut TestAppContext) {
    with_page(cx, Page::TimePicker, 1280., 820., |window, cx| {
        assert_eq!(read_time(window, "time-24"), "09:30");
        window.within("time-24").click("open-clock", cx);
        window.click(("hour", 10usize), cx);
        window.click("cancel-time", cx);
        assert_eq!(read_time(window, "time-24"), "09:30");
        window.within("time-24").click("open-clock", cx);
        window.click(("hour", 10usize), cx);
        window.click(("minute", 31usize), cx);
        window.click("apply-time", cx);
        assert_eq!(read_time(window, "time-24"), "10:31");
        window.within("time-24").click("minute", cx);
        window.press("up", cx);
        assert_eq!(read_time(window, "time-24"), "10:32");
        window.click("toggle-mode", cx);
        window.click("DatePicker", cx);
        window.click("TimePicker", cx);
        assert_eq!(read_time(window, "time-24"), "10:32");
        assert!(read_time(window, "time-12").ends_with("PM"));
        assert_eq!(read_time(window, "time-seconds"), "09:30:15");
        assert!(
            window
                .within("time-disabled")
                .find_all_by_role(Role::TimeInput)[0]
                .disabled()
                .unwrap()
        );
    });
}

#[gpui_kit::test]
fn time_picker_popup_fits_the_smallest_window_and_escape_discards(cx: &mut TestAppContext) {
    with_page(cx, Page::TimePicker, 760., 520., |window, cx| {
        window.within("time-24").click("open-clock", cx);
        let apply = window.find("apply-time");
        assert!(apply.bounds().bottom() <= px(520.));
        assert!(apply.bounds().right() <= px(760.));
        window.click(("minute", 31usize), cx);
        window.press("escape", cx);
        assert!(window.try_find("apply-time").is_none());
        assert_eq!(read_time(window, "time-24"), "09:30");
    });
}

#[gpui_kit::test]
fn time_picker_presets_and_size_variants_use_independent_state(cx: &mut TestAppContext) {
    with_page(cx, Page::TimePicker, 1280., 820., |window, cx| {
        let heights = [0usize, 1, 2].map(|i| window.find(("time-size", i)).bounds().size.height);
        assert!(heights[0] < heights[1] && heights[1] < heights[2]);
        window.click(("quarter", 45usize), cx);
        assert_eq!(read_time(window, "time-quarter"), "14:45");
        assert_eq!(read_time(window, "time-24"), "09:30");
        window.within("time-12").click("open-clock", cx);
        window.click(("period", 0usize), cx);
        window.click("apply-time", cx);
        assert_eq!(read_time(window, "time-12"), "05:45 AM");
    });
}
