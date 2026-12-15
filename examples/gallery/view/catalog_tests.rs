use crate::view::{
    Page,
    test_support::{open_page, with_page},
};
use gpui_kit::test::{TestQueryExt as _, TestWindowExt as _};
use gpui_kit::{App, Role, TestAppContext, VisualTestContext, Window, px};
use jiff::ZonedDateTime;

fn frame(screen: &mut VisualTestContext, act: impl FnOnce(&mut Window, &mut App)) {
    screen.run_until_parked();
    screen.update(|window, cx| {
        window.render_frame(cx);
        act(window, cx);
    });
}

#[gpui_kit::test]
fn inline_calendar_switches_to_range_and_reports_both_dates(cx: &mut TestAppContext) {
    let handle = open_page(cx, Page::Calendar, 760., 520.);
    let mut screen = VisualTestContext::from_window(handle.into(), cx);
    frame(&mut screen, |w, cx| w.click("calendar-range", cx));
    for index in [9, 16] {
        frame(&mut screen, |w, cx| {
            let date = ZonedDateTime::now()
                .date()
                .with()
                .day(index)
                .build()
                .unwrap()
                .to_string();
            let day = w.find_by_label(&date);
            assert!(day.bounds().right() < px(760.));
            w.click(day.path().last().unwrap().clone(), cx);
        });
    }
    frame(&mut screen, |w, cx| {
        let dates = w.find("calendar-value");
        let value = dates.label().unwrap();
        assert!(value.contains("-09") && value.contains("-16"), "{value}");
        w.click("calendar-reset", cx);
    });
    frame(&mut screen, |w, _| {
        assert_eq!(w.find("calendar-value").label(), Some("请选择起止日期"))
    });
}

#[gpui_kit::test]
fn calendar_picker_steps_and_color_picker_presets_change_values(cx: &mut TestAppContext) {
    with_page(cx, Page::CalendarDatePicker, 1080., 780., |w, cx| {
        let previous = w.find("date-parts").label().unwrap().to_owned();
        w.click(("part-next", 2usize), cx);
        assert_ne!(w.find("date-parts").label(), Some(previous.as_str()));
        w.click(("part-back", 2usize), cx);
        assert_eq!(w.find("date-parts").label(), Some(previous.as_str()));
        w.click("calendar-field", cx);
        assert!(
            w.try_find_by_label(&ZonedDateTime::now().date().to_string())
                .is_some()
        );
    });
    with_page(cx, Page::ColorPicker, 760., 520., |w, cx| {
        let old = w.find("color-value").label().unwrap().to_owned();
        w.click(("color-chip", 1usize), cx);
        assert_ne!(w.find("color-value").label(), Some(old.as_str()));
        assert_eq!(w.find(("color-chip", 1usize)).selected(), Some(true));
    });
}

#[gpui_kit::test]
fn pager_and_carousel_use_the_same_navigation_contract(cx: &mut TestAppContext) {
    for page in [Page::Carousel, Page::CarouselPage, Page::PipsPager] {
        let handle = open_page(cx, page, 760., 520.);
        let mut screen = VisualTestContext::from_window(handle.into(), cx);
        frame(&mut screen, |w, cx| w.click("pip-next", cx));
        frame(&mut screen, |w, cx| {
            assert_eq!(w.find(("pip", 1usize)).selected(), Some(true));
            w.click(("pip", 2usize), cx);
        });
        frame(&mut screen, |w, cx| {
            assert_eq!(w.find(("pip", 2usize)).selected(), Some(true));
            w.click("pip-prev", cx);
        });
        frame(&mut screen, |w, _| {
            assert_eq!(w.find(("pip", 1usize)).selected(), Some(true))
        });
    }
}

#[gpui_kit::test]
fn chooser_allows_review_and_removal_before_confirming(cx: &mut TestAppContext) {
    let handle = open_page(cx, Page::ManagedFileChooser, 1000., 720.);
    let mut screen = VisualTestContext::from_window(handle.into(), cx);
    frame(&mut screen, |w, cx| {
        assert_eq!(w.find("choose-files").disabled(), Some(true));
        let item = w.find_by_label("semi.json").path().last().unwrap().clone();
        w.click(item, cx);
        assert_ne!(w.find("choose-files").disabled(), Some(true));
        w.click("choose-files", cx);
        assert!(w.find("file-result").label().unwrap().contains("semi.json"));
        w.click("clear-files", cx);
        assert_eq!(w.find("choose-files").disabled(), Some(true));
    });
}

#[gpui_kit::test]
fn text_and_link_expose_native_actions(cx: &mut TestAppContext) {
    with_page(cx, Page::HyperlinkButton, 760., 520., |w, cx| {
        w.click("visit-link", cx);
        assert_eq!(w.find("link-status").label(), Some("已打开使用说明"));
    });
    with_page(cx, Page::SelectableTextBlock, 760., 520., |w, cx| {
        assert_eq!(w.find("copy-sample").role(), Some(Role::Button));
        w.click("copy-sample", cx);
        assert_eq!(w.find("copied-state").label(), Some("已复制全文"));
    });
}

#[gpui_kit::test]
fn catalog_resources_are_searchable_and_local_color_changes_stay_scoped(cx: &mut TestAppContext) {
    use gpui_kit::component::ActiveTheme as _;
    with_page(cx, Page::Icon, 760., 520., |w, cx| {
        w.click("icon-search", cx);
        w.input("listtree", cx);
        assert!(w.find("glyph-ListTree").visible());
        assert!(w.try_find("glyph-Palette").is_none());
        w.click("glyph-ListTree", cx);
        assert!(w.find("glyph-status").label().unwrap().contains("ListTree"));
    });
    with_page(cx, Page::ThemeVariantScope, 760., 520., |w, cx| {
        w.click("scope-dark", cx);
        assert_eq!(w.find("scope-preview").label(), Some("One Dark"));
        assert_eq!(cx.theme().theme_name(), "Semi Light");
    });
    with_page(cx, Page::HighContrastTheme, 760., 520., |w, cx| {
        w.click("use-contrast", cx);
        assert_eq!(cx.theme().theme_name(), "Contrast Light");
        w.click("toggle-mode", cx);
        assert_eq!(cx.theme().theme_name(), "Contrast Dark");
        w.click("use-standard", cx);
        assert_eq!(cx.theme().theme_name(), "Semi Dark");
    });
}

#[gpui_kit::test]
fn sidebar_uses_one_page_tab_stop_and_arrows_skip_hidden_pages(cx: &mut TestAppContext) {
    with_page(cx, Page::Button, 760., 520., |w, cx| {
        w.click("CheckBox", cx);
        w.press("down", cx);
        assert_eq!(w.find("RadioButton").selected(), Some(true));
        w.press("end", cx);
        assert!(w.find("DropdownMenu").visible());
        assert_eq!(w.find("DropdownMenu").selected(), Some(true));
        w.press("home", cx);
        assert!(w.find("Overview").visible());
        assert_eq!(w.find("Overview").selected(), Some(true));
        w.click("menu-search", cx);
        w.input("calendar", cx);
        w.click("Calendar", cx);
        w.press("down", cx);
        assert_eq!(w.find("CalendarDatePicker").selected(), Some(true));
        w.press("down", cx);
        assert_eq!(w.find("CalendarDatePicker").selected(), Some(true));
    });
}

#[gpui_kit::test]
fn flyout_option_changes_are_committed_and_keep_focus_outside_the_panel(cx: &mut TestAppContext) {
    let handle = open_page(cx, Page::Flyout, 760., 520.);
    let mut screen = VisualTestContext::from_window(handle.into(), cx);
    frame(&mut screen, |w, cx| w.click("open-flyout", cx));
    frame(&mut screen, |w, cx| {
        assert_eq!(w.find(("flyout-option", 0usize)).selected(), Some(true));
        w.click(("flyout-option", 1usize), cx);
    });
    frame(&mut screen, |w, cx| {
        assert!(w.try_find(("flyout-option", 1usize)).is_none());
        w.click("open-flyout", cx);
    });
    frame(&mut screen, |w, cx| {
        assert_eq!(w.find(("flyout-option", 1usize)).selected(), Some(true));
        w.press("escape", cx);
    });
    frame(&mut screen, |w, _| {
        assert!(w.try_find(("flyout-option", 1usize)).is_none())
    });
}

#[gpui_kit::test]
fn icon_browser_pages_reset_when_query_changes(cx: &mut TestAppContext) {
    let handle = open_page(cx, Page::Icon, 760., 520.);
    let mut screen = VisualTestContext::from_window(handle.into(), cx);
    frame(&mut screen, |w, cx| {
        assert_eq!(w.find("icon-prev").disabled(), Some(true));
        w.click("icon-next", cx);
    });
    frame(&mut screen, |w, cx| {
        assert_ne!(w.find("icon-prev").disabled(), Some(true));
        w.click("icon-prev", cx);
    });
    frame(&mut screen, |w, cx| {
        assert_eq!(w.find("icon-prev").disabled(), Some(true));
        w.click("icon-next", cx);
        w.click("icon-search", cx);
        w.input("no-such-glyph-1739", cx);
    });
    frame(&mut screen, |w, cx| {
        for id in ["icon-prev", "icon-next"] {
            assert_eq!(w.find(id).disabled(), Some(true));
        }
        w.press("escape", cx);
    });
    frame(&mut screen, |w, _| {
        assert_ne!(w.find("icon-next").disabled(), Some(true))
    });
}

#[gpui_kit::test]
fn label_focus_and_overview_shortcuts_are_live(cx: &mut TestAppContext) {
    with_page(cx, Page::Label, 760., 520., |w, cx| {
        w.click("focus-project", cx);
        assert_eq!(w.find("project-name").focused(), Some(true));
        w.input("工作区", cx);
        assert_eq!(w.find("project-name").value(), Some("工作区"));
    });
    with_page(cx, Page::Overview, 760., 520., |w, cx| {
        w.click(("jump", Page::Palette as usize), cx);
        assert_eq!(w.find("Palette").selected(), Some(true));
        assert!(w.find("Palette").visible());
    });
}

#[test]
fn exact_search_wins_over_substrings_and_accepts_upstream_spacing() {
    use super::navigation::{SECTIONS, first_match};
    assert_eq!(Page::from_key("About Us").unwrap(), Page::AboutUs);
    for (_, _, pages) in SECTIONS {
        for &page in *pages {
            let (chinese, english, _) = page.details();
            assert_eq!(first_match(chinese), Some(page));
            assert_eq!(first_match(english), Some(page));
        }
    }
}

#[gpui_kit::test]
fn semi_icons_support_code_keys_and_the_existing_lucide_catalog(cx: &mut TestAppContext) {
    use gpui_kit::Modifiers;
    with_page(cx, Page::Icon, 760., 520., |w, cx| {
        w.click("icon-search", cx);
        w.input("SemiIcon::ai_wand", cx);
        let wand = "glyph-SemiIconAIWand";
        assert!(w.find(wand).visible());
        w.click(wand, cx);
        assert_eq!(
            cx.read_from_clipboard().and_then(|v| v.text()).as_deref(),
            Some("SemiIcon::AIWand")
        );
        w.click_with_modifiers(
            wand,
            Modifiers {
                shift: true,
                ..Default::default()
            },
            cx,
        );
        assert_eq!(
            cx.read_from_clipboard().and_then(|v| v.text()).as_deref(),
            Some("SemiIconAIWand")
        );
        w.click("icon-search", cx);
        w.press("escape", cx);
        w.input("activity", cx);
        assert!(w.find("glyph-SemiIconActivity").visible());
        assert!(w.find("glyph-Activity").visible());
        w.click("glyph-Activity", cx);
        assert_eq!(
            cx.read_from_clipboard().and_then(|v| v.text()).as_deref(),
            Some("Activity")
        );
    });
}

#[gpui_kit::test]
fn copied_icon_keeps_its_highlight_under_the_pointer(cx: &mut TestAppContext) {
    use gpui_kit::component::ActiveTheme as _;

    with_page(cx, Page::Icon, 1080., 820., |w, cx| {
        let tile = "glyph-SemiIconActivity";
        let bounds = w.find(tile).bounds().scale(w.scale_factor());
        let has_fill = |w: &Window, fill: gpui_kit::Background| {
            w.painted_quads()
                .iter()
                .any(|quad| quad.bounds == bounds && quad.background == fill)
        };

        w.hover(tile, cx);
        assert!(has_fill(w, cx.theme().secondary_hover.into()));
        w.click(tile, cx);
        w.hover(tile, cx);
        assert!(has_fill(w, cx.theme().sidebar_primary.into()));
    });
}

#[gpui_kit::test]
fn semi_icon_filters_reset_the_page_and_survive_theme_changes(cx: &mut TestAppContext) {
    with_page(cx, Page::Icon, 1080., 820., |w, cx| {
        w.click("icon-next", cx);
        let ai = w.within("icon-tabs").find_by_label("AI");
        w.within("icon-tabs")
            .click(ai.path().last().unwrap().clone(), cx);
        assert_eq!(w.find("icon-prev").disabled(), Some(true));
        assert_eq!(w.find("icon-next").disabled(), Some(true));
        assert!(w.find("glyph-SemiIconAIStroked").visible());
        assert!(w.try_find("glyph-Activity").is_none());
        w.click("toggle-mode", cx);
        assert!(w.find("glyph-SemiIconAIWand").visible());
        let outline = w.within("icon-tabs").find_by_label("描边");
        w.within("icon-tabs")
            .click(outline.path().last().unwrap().clone(), cx);
        w.click("icon-search", cx);
        w.input("alarm", cx);
        assert!(w.find("glyph-SemiIconAlarmStroked").visible());
        assert!(w.try_find("glyph-SemiIconAlarm").is_none());
        assert!(w.try_find("glyph-AlarmClock").is_none());
    });
}

#[gpui_kit::test]
fn icon_catalog_can_isolate_semi_and_select_a_design_category(cx: &mut TestAppContext) {
    let handle = open_page(cx, Page::Icon, 760., 520.);
    let mut screen = VisualTestContext::from_window(handle.into(), cx);
    frame(&mut screen, |w, cx| {
        let semi = w.within("icon-tabs").find_by_label("Semi");
        w.within("icon-tabs")
            .click(semi.path().last().unwrap().clone(), cx);
        assert_eq!(w.find("icon-count").label(), Some("512 个图标"));
        w.click("icon-next", cx);
        w.click("icon-category", cx);
    });
    frame(&mut screen, |w, cx| {
        let arrow = w.within("popup-menu").find_by_label("Arrow");
        w.within("popup-menu")
            .click(arrow.path().last().unwrap().clone(), cx);
    });
    frame(&mut screen, |w, cx| {
        assert_eq!(w.find("icon-prev").disabled(), Some(true));
        assert_eq!(w.find("icon-count").label(), Some("38 个图标"));
        assert!(w.find("glyph-SemiIconArrowDown").visible());
        assert!(w.try_find("glyph-SemiIconActivity").is_none());
        assert!(w.find("icon-category").bounds().right() < w.find("icon-prev").bounds().left());
        w.click("Palette", cx);
        w.click("Icon", cx);
        assert_eq!(w.find("icon-count").label(), Some("38 个图标"));
    });
}

#[gpui_kit::test]
fn icon_grid_scrolls_independently_and_new_pages_start_at_the_top(cx: &mut TestAppContext) {
    use gpui_kit::{ScrollDelta, point};
    with_page(cx, Page::Icon, 760., 520., |w, cx| {
        let search = w.find("icon-search").bounds();
        let next = w.find("icon-next").bounds();
        assert!(!w.find("glyph-SemiIconArticle").visible());
        w.scroll(
            "glyph-SemiIconActivity",
            ScrollDelta::Pixels(point(px(0.), px(-2000.))),
            cx,
        );
        assert!(w.find("glyph-SemiIconArticle").visible());
        assert!(!w.find("glyph-SemiIconActivity").visible());
        assert_eq!(w.find("icon-search").bounds(), search);
        assert_eq!(w.find("icon-next").bounds(), next);
        w.click("icon-next", cx);
        assert!(w.find("glyph-SemiIconAscend").visible());
        let lucide = w.within("icon-tabs").find_by_label("Lucide");
        w.within("icon-tabs")
            .click(lucide.path().last().unwrap().clone(), cx);
        assert!(w.try_find("icon-category").is_none());
        assert_eq!(w.find("icon-prev").disabled(), Some(true));
        w.click("icon-search", cx);
        w.input("list_tree", cx);
        assert!(w.find("glyph-ListTree").visible());
    });
}
