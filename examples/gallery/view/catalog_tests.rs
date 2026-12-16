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
fn sidebar_results_can_be_entered_from_search_without_clicking_a_row(cx: &mut TestAppContext) {
    with_page(cx, Page::Button, 760., 520., |w, cx| {
        w.click("menu-search", cx);
        w.input("calendar", cx);
        w.press("down", cx);
        assert_eq!(w.find("Calendar").selected(), Some(true));
        w.press("down", cx);
        assert_eq!(w.find("CalendarDatePicker").selected(), Some(true));
        w.press("up", cx);
        assert_eq!(w.find("Calendar").selected(), Some(true));
        w.click("menu-search", cx);
        w.press("escape", cx);
        w.input("missing-123", cx);
        w.press("down", cx);
        assert_eq!(w.find("menu-search").focused(), Some(true));
        w.press("escape", cx);
        w.input("calendar", cx);
        w.press("up", cx);
        assert_eq!(w.find("CalendarDatePicker").selected(), Some(true));
    });
}

#[gpui_kit::test]
fn hidden_selection_still_leaves_a_keyboard_stop_in_filtered_menu(cx: &mut TestAppContext) {
    with_page(cx, Page::Button, 1280., 820., |w, cx| {
        w.click("menu-search", cx);
        w.input("calendar", cx);
        w.press("tab", cx);
        assert_eq!(w.find("Calendar").focused(), Some(true));
        assert_eq!(w.find("Calendar").selected(), Some(false));
        w.press("down", cx);
        assert_eq!(w.find("CalendarDatePicker").selected(), Some(true));
    });
}

#[gpui_kit::test]
fn search_and_page_toolbar_stay_aligned_in_both_menu_modes(cx: &mut TestAppContext) {
    for (width, height) in [(1280., 820.), (760., 520.)] {
        with_page(
            cx,
            Page::WindowCustomizationsPage,
            width,
            height,
            |w, cx| {
                for search in ["menu-search", "menu-search-button"] {
                    let center = w.find(search).bounds().center().y;
                    let picker = w.find("theme-picker").bounds();
                    assert_eq!(center, w.find("menu-toggle").bounds().center().y);
                    assert_eq!(center, picker.center().y);
                    assert!(w.find("page-title").bounds().right() <= picker.left());
                    assert!(picker.right() <= px(width - 8.));
                    w.click("menu-toggle", cx);
                }
            },
        );
    }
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
fn overview_playground_links_progress_and_keeps_state(cx: &mut TestAppContext) {
    use gpui_kit::component::ActiveTheme as _;
    use gpui_kit::point;

    with_page(cx, Page::Overview, 1280., 820., |w, cx| {
        let slider = w.find_by_label("概览进度");
        w.click_at(
            slider.path().last().unwrap().clone(),
            point(slider.bounds().size.width * 0.79, px(12.)),
            cx,
        );
        for id in ["overview-bar", "overview-ring"] {
            assert_eq!(w.find(id).numeric_value(), Some(80.));
        }
        w.click(("overview-tone", 3usize), cx);
        assert_eq!(w.find(("overview-tone", 0usize)).checked(), Some(false));
        assert_eq!(w.find(("overview-tone", 3usize)).checked(), Some(true));
        let bar = w.find("overview-bar").bounds().scale(w.scale_factor());
        assert!(w.painted_quads().iter().any(|q| {
            q.bounds.left() == bar.left()
                && q.bounds.center().y == bar.center().y
                && q.background == cx.theme().success.into()
        }));
        w.click("overview-loading", cx);
        assert_eq!(w.find("overview-bar").numeric_value(), None);
        assert_eq!(w.find("overview-ring").numeric_value(), None);
        w.click("overview-loading", cx);
        w.click(("overview-platform", 1usize), cx);
        w.click("overview-domain", cx);
        w.input("semi", cx);
        w.click("toggle-mode", cx);
        w.click(("jump", Page::Palette as usize), cx);
        w.click("Overview", cx);
        assert_eq!(w.find("overview-domain").value(), Some("semi"));
        assert_eq!(w.find(("overview-platform", 1usize)).checked(), Some(false));
        assert_eq!(w.find("overview-ring").numeric_value(), Some(80.));
    });
}

#[gpui_kit::test]
fn overview_keyboard_jump_reopens_the_group_and_focuses_its_destination(cx: &mut TestAppContext) {
    with_page(cx, Page::Overview, 1280., 820., |w, cx| {
        w.click(("menu-section", 1usize), cx);
        assert!(w.try_find("Palette").is_none());
        let jump = ("jump", Page::Palette as usize);
        for _ in 0..40 {
            if w.find(jump).focused() == Some(true) {
                break;
            }
            w.focus_next(cx);
            w.render_frame(cx);
        }
        assert_eq!(w.find(jump).focused(), Some(true));
        w.press("enter", cx);
        assert_eq!(w.find("Palette").focused(), Some(true));
        assert_eq!(w.find("Palette").selected(), Some(true));
        w.press("down", cx);
        assert_eq!(w.find("HighContrastTheme").selected(), Some(true));
    });
}

#[gpui_kit::test]
fn switching_the_sidebar_restores_focus_only_for_its_own_controls(cx: &mut TestAppContext) {
    with_page(cx, Page::Overview, 1280., 820., |w, cx| {
        w.click("menu-search", cx);
        w.press("tab", cx);
        assert_eq!(w.find(("menu-section", 0usize)).focused(), Some(true));
        w.click("menu-toggle", cx);
        assert_eq!(w.find("Overview").focused(), Some(true));
        w.press("shift-tab", cx);
        assert_eq!(w.find("menu-search-button").focused(), Some(true));
        w.click("menu-toggle", cx);
        assert_eq!(w.find("menu-search").focused(), Some(true));
        w.input("no-match-in-the-menu", cx);
        w.click("menu-toggle", cx);
        assert_eq!(w.find("Overview").focused(), Some(true));
        w.click("menu-toggle", cx);
        assert_eq!(w.find("menu-search").focused(), Some(true));
        assert_eq!(w.find("menu-search").value(), Some("no-match-in-the-menu"));
        w.click("overview-domain", cx);
        w.click("menu-toggle", cx);
        assert_eq!(w.find("overview-domain").focused(), Some(true));
    });
}

#[gpui_kit::test]
fn overview_wraps_at_minimum_width_and_has_a_usable_palette_link(cx: &mut TestAppContext) {
    with_page(cx, Page::Overview, 760., 520., |w, cx| {
        let palette = w.find(("jump", Page::Palette as usize));
        assert!(palette.visible());
        let preview = w.find("overview-domain").bounds();
        assert!(preview.left() > px(224.) && preview.right() <= px(752.));
        assert!(preview.top() > w.find(("overview-tone", 5usize)).bounds().bottom());
        w.click("menu-toggle", cx);
        assert!(w.find("overview-domain").bounds().right() <= px(752.));
        w.click(("jump", Page::Palette as usize), cx);
        assert_eq!(w.find("menu-toggle").expanded(), Some(false));
        assert_eq!(w.find("Palette").selected(), Some(true));
        assert!(w.find("Palette").visible());
    });
}

#[gpui_kit::test]
fn buttons_and_single_line_fields_share_the_three_semi_heights(cx: &mut TestAppContext) {
    let heights = [24., 32., 40.];
    with_page(cx, Page::TextBox, 1280., 820., |w, ax| {
        for (index, height) in heights.into_iter().enumerate() {
            assert_eq!(
                w.find(("text-size", index)).bounds().size.height,
                px(height)
            );
        }
        w.click("ComboBox", ax);
        for (id, height) in ["combo-small", "combo-medium", "combo-large"]
            .into_iter()
            .zip(heights)
        {
            assert_eq!(w.find(id).bounds().size.height, px(height));
        }
        w.click("Button", ax);
        for (i, (id, height)) in ["size-small", "size-medium", "size-large"]
            .into_iter()
            .zip(heights)
            .enumerate()
        {
            assert_eq!(w.find(id).bounds().size.height, px(height));
            assert_eq!(
                w.find(("size-icon", i)).bounds().size,
                gpui_kit::size(px(height), px(height))
            );
        }
    });
}

#[gpui_kit::test]
fn semantic_outlines_retain_their_color_on_hover(cx: &mut TestAppContext) {
    use gpui_kit::component::ActiveTheme as _;
    with_page(cx, Page::Button, 1280., 820., |w, cx| {
        for _ in 0..2 {
            for (i, border) in [
                (1usize, cx.theme().border),
                (4, cx.theme().success),
                (5, cx.theme().warning),
                (6, cx.theme().danger),
            ] {
                let id = ("Outline", i);
                w.hover(id, cx);
                let bounds = w.find(id).bounds().scale(w.scale_factor());
                assert!(
                    w.painted_quads()
                        .iter()
                        .any(|q| q.bounds == bounds && q.border_color == border),
                    "outline {i}"
                );
            }
            w.click("toggle-mode", cx);
        }
    });
}

#[gpui_kit::test]
fn gallery_group_uses_the_demo_padding_and_button_rhythm(cx: &mut TestAppContext) {
    with_page(cx, Page::Button, 1280., 820., |w, _| {
        let light = w.find(("Light", 0usize)).bounds();
        let solid = w.find(("Solid", 0usize)).bounds();
        assert_eq!(
            light.left() - w.find("menu-toggle").bounds().left(),
            px(25.)
        );
        assert_eq!(light.size.height, px(32.));
        assert_eq!(solid.top() - light.bottom(), px(16.));
        assert_eq!(w.find("size-large").bounds().size.height, px(40.));
        assert_eq!(w.find("size-small").bounds().size.height, px(24.));
    });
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
