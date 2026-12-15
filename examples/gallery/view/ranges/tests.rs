use crate::view::test_support::{click_page, open_gallery, with_gallery};
use gpui_kit::test::{TestQueryExt as _, TestWindowExt as _};
use gpui_kit::{TestAppContext, VisualTestContext, point, px};

#[gpui_kit::test]
fn stepped_and_disabled_sliders_keep_independent_values(cx: &mut TestAppContext) {
    with_gallery(cx, 1280., 820., |window, cx| {
        click_page(window, "Slider", cx);
        let step = window.find_by_label("步进滑块");
        let id = step.path().last().unwrap().clone();
        window.click_at(id, point(step.bounds().size.width * 0.79, px(12.)), cx);
        assert_eq!(window.find_by_label("步进滑块").numeric_value(), Some(80.));
        let disabled = window.find_by_label("禁用滑块");
        assert_eq!(disabled.disabled(), Some(true));
        window.click(disabled.path().last().unwrap().clone(), cx);
        assert_eq!(window.find_by_label("禁用滑块").numeric_value(), Some(30.));
        window.click("toggle-mode", cx);
        assert_eq!(window.find_by_label("步进滑块").numeric_value(), Some(80.));
        assert_eq!(window.find_by_label("音量").numeric_value(), Some(40.));
    });
}

#[gpui_kit::test]
fn progress_tracks_its_own_slider_across_pages(cx: &mut TestAppContext) {
    with_gallery(cx, 1280., 820., |window, cx| {
        click_page(window, "ProgressBar", cx);
        let slider = window.find_by_label("调节进度");
        window.click_at(
            slider.path().last().unwrap().clone(),
            point(slider.bounds().size.width * 0.72, px(12.)),
            cx,
        );
        for id in [
            "progress-circle",
            "progress-bar",
            "progress-left",
            "progress-right",
        ] {
            assert_eq!(window.find(id).numeric_value(), Some(70.), "{id}");
        }
        assert_eq!(window.find("progress-loading").numeric_value(), None);
        click_page(window, "Slider", cx);
        assert_eq!(window.find_by_label("音量").numeric_value(), Some(40.));
        click_page(window, "ProgressBar", cx);
        assert_eq!(window.find("progress-bar").numeric_value(), Some(70.));
    });
}

#[gpui_kit::test]
fn range_reports_both_ends_to_screen_readers(cx: &mut TestAppContext) {
    let handle = open_gallery(cx, 1280., 820.);
    let mut screen = VisualTestContext::from_window(handle.into(), cx);
    screen.simulate_accessibility_activation();
    screen.update(|window, cx| {
        window.render_frame(cx);
        click_page(window, "Slider", cx);
        assert!(
            window
                .debug_a11y_tree_json()
                .unwrap()
                .contains("下限 20，上限 75")
        );
        let slider = window.find_by_label("区间选择");
        window.click_at(
            slider.path().last().unwrap().clone(),
            point(slider.bounds().size.width * 0.1, px(12.)),
            cx,
        );
        window.render_frame(cx);
        assert!(
            window
                .debug_a11y_tree_json()
                .unwrap()
                .contains("下限 10，上限 75")
        );
    });
}

#[gpui_kit::test]
fn vertical_and_range_sliders_move_the_intended_thumb(cx: &mut TestAppContext) {
    with_gallery(cx, 1080., 820., |window, cx| {
        click_page(window, "Slider", cx);
        let vertical = window.find_by_label("垂直滑块 · 步进");
        let height = vertical.bounds().size.height;
        assert!(height > vertical.bounds().size.width);
        window.click_at(
            vertical.path().last().unwrap().clone(),
            point(px(12.), height * 0.78),
            cx,
        );
        assert_eq!(
            window.find_by_label("垂直滑块 · 步进").numeric_value(),
            Some(20.)
        );

        let interval = window.find_by_label("区间选择");
        let id = interval.path().last().unwrap().clone();
        let width = interval.bounds().size.width;
        window.click_at(id.clone(), point(width * 0.13, px(12.)), cx);
        assert_eq!(window.find_by_label("区间选择").numeric_value(), Some(75.));
        window.click_at(id, point(width * 0.89, px(12.)), cx);
        assert_eq!(window.find_by_label("区间选择").numeric_value(), Some(90.));
    });
}

#[gpui_kit::test]
fn progress_controls_fit_the_minimum_window(cx: &mut TestAppContext) {
    with_gallery(cx, 760., 520., |window, cx| {
        window.click("menu-search", cx);
        window.input("ProgressBar", cx);
        window.click("ProgressBar", cx);
        let slider = window.find_by_label("调节进度");
        let circle = window.find("progress-indeterminate");
        assert!(circle.visible() && slider.visible());
        assert!(slider.bounds().left() > circle.bounds().right());
        assert!(slider.bounds().right() < px(760.));
        assert!(window.find("progress-right").bounds().right() < px(760.));
    });
}
