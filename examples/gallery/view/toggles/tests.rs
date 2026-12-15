use crate::view::test_support::with_gallery;
use gpui_kit::TestAppContext;
use gpui_kit::test::TestWindowExt as _;

#[gpui_kit::test]
fn toggles_are_independent_and_keep_their_values(cx: &mut TestAppContext) {
    with_gallery(cx, 1280., 820., |window, cx| {
        window.click("ToggleSwitch", cx);
        assert_eq!(window.find("wifi").checked(), Some(true));
        assert_eq!(window.find("switch-small").checked(), Some(false));
        assert_eq!(window.find("switch-disabled").disabled(), Some(true));
        window.click("switch-small", cx);
        assert_eq!(window.find("switch-small").checked(), Some(true));
        window.click("wifi", cx);
        window.click("toggle-mode", cx);
        window.click("Button", cx);
        window.click("ToggleSwitch", cx);
        assert_eq!(window.find("wifi").checked(), Some(false));
        assert_eq!(window.find("switch-small").checked(), Some(true));
        window.click("switch-symbol", cx);
        assert_eq!(window.find("switch-symbol").checked(), Some(false));
    });
}
