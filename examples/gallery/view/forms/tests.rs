use crate::view::{Page, test_support::open_page};
use gpui_kit::test::TestWindowExt as _;
use gpui_kit::{App, TestAppContext, VisualTestContext, Window};

fn page(cx: &mut TestAppContext, page: Page) -> VisualTestContext {
    let handle = open_page(cx, page, 760., 520.);
    let mut screen = VisualTestContext::from_window(handle.into(), cx);
    screen.update(|window, _| window.activate_window());
    screen.run_until_parked();
    screen
}

fn frame(screen: &mut VisualTestContext, action: impl FnOnce(&mut Window, &mut App)) {
    screen.run_until_parked();
    screen.update(|window, cx| {
        window.render_frame(cx);
        action(window, cx);
    });
}

#[gpui_kit::test]
fn number_input_steps_and_honors_limits(cx: &mut TestAppContext) {
    let mut screen = page(cx, Page::NumericUpDown);
    frame(&mut screen, |window, cx| {
        window.click("quantity", cx);
        window.press("up", cx);
    });
    frame(&mut screen, |window, cx| {
        assert_eq!(window.find("quantity").value(), Some("4"));
        window.press("secondary-a", cx);
        window.input("10", cx);
        window.press("up", cx);
    });
    frame(&mut screen, |window, _| {
        assert_eq!(window.find("quantity").value(), Some("10"));
    });
}

#[gpui_kit::test]
fn autocomplete_supports_free_text_keyboard_and_pointer(cx: &mut TestAppContext) {
    let mut screen = page(cx, Page::AutoCompleteBox);
    frame(&mut screen, |window, cx| {
        window.click("city-entry", cx);
        window.input("北", cx);
    });
    frame(&mut screen, |window, cx| {
        assert!(window.find(("suggestion", 0usize)).visible());
        window.press("down", cx);
        window.press("enter", cx);
    });
    frame(&mut screen, |window, cx| {
        assert_eq!(window.find("city-entry").value(), Some("北京"));
        assert!(window.try_find(("suggestion", 0usize)).is_none());
        window.press("secondary-a", cx);
        window.input("杭", cx);
    });
    frame(&mut screen, |window, cx| {
        window.click(("suggestion", 0usize), cx);
    });
    frame(&mut screen, |window, cx| {
        assert_eq!(window.find("city-entry").value(), Some("杭州"));
        window.press("secondary-a", cx);
        window.input("星空之城", cx);
        window.press("escape", cx);
    });
    frame(&mut screen, |window, _| {
        assert_eq!(window.find("city-entry").value(), Some("星空之城"));
        assert!(window.try_find(("suggestion", 0usize)).is_none());
    });
}

#[gpui_kit::test]
fn spinner_can_cycle_arbitrary_content_and_hide_buttons(cx: &mut TestAppContext) {
    let mut screen = page(cx, Page::ButtonSpinner);
    frame(&mut screen, |window, cx| {
        window.within("weekday-spin").click("spin-up", cx);
    });
    frame(&mut screen, |window, cx| {
        assert_eq!(window.find("weekday-spin").value(), Some("星期二"));
        window.click("spin-show", cx);
    });
    frame(&mut screen, |window, cx| {
        assert!(window.within("weekday-spin").try_find("spin-up").is_none());
        window.click("spin-show", cx);
        window.within("weekday-spin").click("spin-down", cx);
        window.click("spin-enable", cx);
    });
    frame(&mut screen, |window, _| {
        assert_eq!(window.find("weekday-spin").value(), Some("星期一"));
        assert_eq!(
            window.within("weekday-spin").find("spin-up").disabled(),
            Some(true)
        );
    });
}

#[gpui_kit::test]
fn validation_announces_invalid_values_and_recovers_on_input(cx: &mut TestAppContext) {
    let mut screen = page(cx, Page::DataValidationErrors);
    frame(&mut screen, |window, cx| window.click("validate-form", cx));
    frame(&mut screen, |window, cx| {
        assert_eq!(
            window.find("name-error").role(),
            Some(gpui_kit::Role::Alert)
        );
        window.click("validate-name", cx);
        window.input("赵露", cx);
    });
    frame(&mut screen, |window, cx| {
        assert!(window.try_find("name-error").is_none());
        window.click("validate-email", cx);
        window.input("lu@example.com", cx);
    });
    frame(&mut screen, |window, cx| window.click("validate-form", cx));
    frame(&mut screen, |window, cx| {
        assert_eq!(window.find("validated").label(), Some("校验通过"));
        window.click("reset-form", cx);
    });
    frame(&mut screen, |window, _| {
        assert_eq!(window.find("validate-email").value(), Some(""));
        assert!(window.try_find("validated").is_none());
        assert!(window.try_find("name-error").is_none());
    });
}
