use super::view::{
    Page,
    test_support::{open_gallery, open_page, with_gallery},
};
use gpui_kit::component::ActiveTheme as _;
use gpui_kit::test::{TestAppContextExt as _, TestQueryExt as _, TestWindowExt as _};
use gpui_kit::{AppContext, ScrollDelta, TestAppContext, Window, point, px};
use std::time::Duration;

const MENU_PAGES: [&str; 64] = [
    "Palette",
    "Button",
    "CheckBox",
    "RadioButton",
    "ToggleSwitch",
    "TextBox",
    "ComboBox",
    "Slider",
    "TabControl",
    "Tag",
    "Badge",
    "Avatar",
    "Alert",
    "Notification",
    "ProgressBar",
    "NumericUpDown",
    "AutoCompleteBox",
    "ButtonSpinner",
    "DataValidationErrors",
    "ManagedFileChooser",
    "ColorPicker",
    "TextBlock",
    "SelectableTextBlock",
    "HyperlinkButton",
    "Label",
    "PathIcon",
    "Border",
    "Expander",
    "HeaderedContentControl",
    "GridSplitter",
    "SplitView",
    "ScrollViewer",
    "TabStrip",
    "ContentPage",
    "NavigationPage",
    "TabbedPage",
    "DrawerPage",
    "CarouselPage",
    "Carousel",
    "PipsPager",
    "RefreshContainer",
    "TreeView",
    "ListBox",
    "CommandBar",
    "Menu",
    "Icon",
    "Variables",
    "HighContrastTheme",
    "ThemeVariantScope",
    "WindowCustomizationsPage",
    "Overview",
    "AboutUs",
    "Dialog",
    "Drawer",
    "Popover",
    "Tooltip",
    "DropdownMenu",
    "Flyout",
    "Calendar",
    "CalendarDatePicker",
    "DatePicker",
    "TimePicker",
    "TableView",
    "DataGrid",
];

#[gpui_kit::test]
fn opens_on_button_with_four_themes_and_three_sizes(cx: &mut TestAppContext) {
    with_gallery(cx, 1080., 780., |window, _| {
        let nav = window.find("Button");
        assert_eq!(nav.selected(), Some(true));
        assert!(window.try_find("agreed").is_none());
        let mut previous = px(0.);
        for theme in ["Light", "Solid", "Outline", "Borderless"] {
            let first = window.find((theme, 0usize)).bounds();
            assert!(first.left() > nav.bounds().right());
            assert!(first.top() > previous);
            for (index, label) in [
                "Default",
                "Primary",
                "Secondary",
                "Tertiary",
                "Success",
                "Warning",
                "Danger",
            ]
            .iter()
            .enumerate()
            {
                let button = window.find((theme, index));
                assert_eq!(button.label(), Some(*label));
                assert!(button.visible());
                assert_eq!(button.bounds().top(), first.top());
            }
            previous = first.bottom();
        }
        for (id, height) in [
            ("size-large", 40.),
            ("size-medium", 32.),
            ("size-small", 24.),
        ] {
            assert_eq!(window.find(id).bounds().size.height, px(height));
        }
        assert_eq!(window.find("disabled-solid").disabled(), Some(true));
    });
}

#[test]
fn gallery_startup_accepts_exact_page_names_in_either_language() {
    for key in MENU_PAGES {
        let page = Page::from_key(&key.to_ascii_lowercase()).unwrap();
        assert_eq!(page.title(true).as_ref(), key);
    }
    assert!(Page::from_key(" 通知 ").unwrap() == Page::Notification);
    assert!(Page::from_key("输入").is_err());
    assert!(Page::from_key("").is_err());
}

#[gpui_kit::test]
fn startup_reveals_the_requested_page_in_a_short_sidebar(cx: &mut TestAppContext) {
    let handle = open_page(cx, Page::Notification, 760., 520.);
    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);
        let item = window.find("Notification");
        assert_eq!(item.selected(), Some(true));
        assert!(item.visible());
        assert!(item.bounds().bottom() <= window.find("toggle-mode").bounds().top());
        assert!(window.find("notify-info").visible());
    })
    .unwrap();
}

#[gpui_kit::test]
fn navigation_repaints_from_the_active_sidebar_colors(cx: &mut TestAppContext) {
    use gpui_kit::component::Theme;
    use gpui_kit::{Background, rgb};

    with_gallery(cx, 1280., 820., |window, cx| {
        let assert_fill = |window: &Window, item: &'static str, fill: Background| {
            let bounds = window.find(item).bounds().scale(window.scale_factor());
            assert!(
                window
                    .painted_quads()
                    .iter()
                    .any(|quad| { quad.bounds == bounds && quad.background == fill }),
                "{item} 没有使用当前主题的背景"
            );
        };

        for collapsed in [false, true] {
            if collapsed {
                window.click("menu-toggle", cx);
                window.click("toggle-mode", cx);
            }
            assert_fill(
                window,
                "Button",
                cx.theme().tokens.sidebar_primary.background,
            );

            Theme::update(cx, |theme| {
                theme.sidebar_primary = rgb(0x176E62).into();
                theme.sidebar_accent = rgb(0xE3EAFE).into();
            });
            window.render_frame(cx);
            window.hover("Button", cx);
            assert_fill(
                window,
                "Button",
                cx.theme().tokens.sidebar_primary.background,
            );
            window.hover("CheckBox", cx);
            assert_fill(
                window,
                "CheckBox",
                cx.theme().tokens.sidebar_accent.background,
            );
        }
    });
}

#[gpui_kit::test]
fn standard_window_scrolls_all_sidebar_items_above_the_footer(cx: &mut TestAppContext) {
    with_gallery(cx, 1280., 820., |window, cx| {
        let mut previous_bottom = window.find("menu-search").bounds().bottom() + px(4.);
        let limit = window.find("menu-settings").bounds().top() - px(4.);
        for (index, name) in MENU_PAGES.into_iter().enumerate() {
            if window.find(name).bounds().bottom() > limit {
                let delta = window.find("menu-search").bounds().bottom() + px(10.)
                    - window.find(name).bounds().top();
                window.scroll(
                    MENU_PAGES[index - 1],
                    ScrollDelta::Pixels(point(px(0.), delta)),
                    cx,
                );
                previous_bottom = window.find("menu-search").bounds().bottom() + px(4.);
            }
            let item = window.find(name);
            let bounds = item.bounds();
            assert!(bounds.top() >= previous_bottom, "{name}");
            assert!(
                bounds.bottom() <= limit,
                "{name} bottom {:?} exceeds {limit:?}",
                bounds.bottom()
            );
            assert!(item.visible(), "{name}");
            assert!(
                item.label().is_some_and(|label| label.contains(name)),
                "{name}"
            );
            assert_eq!(item.selected(), Some(name == "Button"), "{name}");
            previous_bottom = bounds.bottom();
        }
        assert!(window.find("Button").bounds().size.width < px(270.));
    });
}

#[gpui_kit::test]
fn search_temporarily_reveals_collapsed_menu_items(cx: &mut TestAppContext) {
    with_gallery(cx, 1280., 820., |window, cx| {
        let section = ("menu-section", 1usize);
        assert_eq!(window.find(section).expanded(), Some(true));
        window.click(section, cx);
        assert_eq!(window.find(section).expanded(), Some(false));
        assert!(window.try_find("Button").is_none());
        assert!(window.try_find("CheckBox").is_none());
        assert!(window.find("TextBox").visible());
        assert!(window.find("size-large").visible());

        window.click("menu-search", cx);
        window.input("checkbox", cx);
        assert!(window.find("CheckBox").visible());
        window.press("escape", cx);
        assert_eq!(window.find(section).expanded(), Some(false));
        assert!(window.try_find("CheckBox").is_none());

        window.click(section, cx);
        assert_eq!(window.find("Button").selected(), Some(true));
        assert_eq!(
            window.find("ToggleSwitch").label(),
            Some("切换开关 ToggleSwitch")
        );
    });
}

#[gpui_kit::test]
fn menu_switches_pages_and_retains_control_state(cx: &mut TestAppContext) {
    with_gallery(cx, 1080., 780., |window, cx| {
        window.click("CheckBox", cx);
        assert_eq!(window.find("CheckBox").selected(), Some(true));
        assert_eq!(window.find("Button").selected(), Some(false));
        assert!(window.try_find("size-large").is_none());
        window.click("agreed", cx);
        window.click("Button", cx);
        assert!(window.find("size-large").visible());
        window.click("CheckBox", cx);
        assert_eq!(window.find("agreed").checked(), Some(false));
    });
}

#[gpui_kit::test]
fn search_matches_items_and_categories_without_replacing_the_page(cx: &mut TestAppContext) {
    with_gallery(cx, 1080., 780., |window, cx| {
        window.click("menu-search", cx);
        window.input(" cHeCk ", cx);
        assert!(window.find("CheckBox").visible());
        assert!(window.try_find("RadioButton").is_none());
        assert!(window.find("size-large").visible());
        window.press("escape", cx);
        window.input("输入", cx);
        assert!(window.find("TextBox").visible());
        assert!(window.find("Slider").visible());
        window.input("xyz", cx);
        assert!(window.try_find("Slider").is_none());
        window.press("escape", cx);
        window.input("按钮 Button", cx);
        assert!(window.find("Button").visible());
        assert!(window.try_find("RadioButton").is_none());
        window.press("escape", cx);
        assert_eq!(window.find("Button").selected(), Some(true));
    });
}

#[gpui_kit::test]
fn narrow_layout_wraps_and_can_collapse_the_menu(cx: &mut TestAppContext) {
    with_gallery(cx, 760., 520., |window, cx| {
        let first = window.find(("Light", 0usize)).bounds();
        let last = window.find(("Light", 6usize)).bounds();
        assert!(last.top() > first.top());
        assert!(last.right() < px(760.));
        let tabs = window.find("TabControl");
        let limit = window.find("menu-settings").bounds().top() - px(8.);
        assert!(tabs.visible());
        assert!(
            tabs.bounds().bottom() <= limit,
            "TabControl bottom {:?} exceeds {limit:?}",
            tabs.bounds().bottom()
        );
        window.click("menu-toggle", cx);
        assert!(window.try_find("menu-search").is_none());
        assert!(window.find(("Light", 0usize)).bounds().left() < first.left());
        window.click("menu-toggle", cx);
        window.click("toggle-mode", cx);
        assert!(cx.theme().is_dark());
        assert_eq!(window.find("Button").selected(), Some(true));
    });
}

#[gpui_kit::test]
fn icon_rail_keeps_all_pages_accessible_and_selectable(cx: &mut TestAppContext) {
    with_gallery(cx, 1280., 820., |window, cx| {
        let labels = MENU_PAGES.map(|name| window.find(name));
        assert_eq!(window.find("menu-toggle").expanded(), Some(true));
        window.click("menu-toggle", cx);

        let toggle = window.find("menu-toggle");
        assert_eq!(toggle.expanded(), Some(false));
        assert!(window.try_find("menu-search").is_none());
        assert!(window.try_find(("menu-section", 1usize)).is_none());
        let mut bottom = window.find("menu-search-button").bounds().bottom();
        let limit = window.find("docs").bounds().top();
        for (index, (name, full)) in MENU_PAGES.into_iter().zip(labels).enumerate() {
            if window.find(name).bounds().bottom() > limit {
                let delta = window.find("menu-search-button").bounds().bottom() + px(10.)
                    - window.find(name).bounds().top();
                window.scroll(
                    MENU_PAGES[index - 1],
                    ScrollDelta::Pixels(point(px(0.), delta)),
                    cx,
                );
                bottom = window.find("menu-search-button").bounds().bottom();
            }
            let item = window.find(name);
            let bounds = item.bounds();
            assert!(item.visible(), "{name}");
            assert_eq!(item.label(), full.label(), "{name}");
            assert_eq!(item.selected(), Some(name == "Button"), "{name}");
            assert!(bounds.size.width < full.bounds().size.width * 0.5, "{name}");
            assert!(bounds.right() <= toggle.bounds().left(), "{name}");
            assert!(bounds.top() >= bottom, "{name}");
            bottom = bounds.bottom();
        }
        for id in ["docs", "github", "toggle-mode", "menu-settings"] {
            let tool = window.find(id);
            assert!(tool.visible(), "{id}");
            assert!(tool.bounds().top() >= bottom, "{id}");
            assert!(tool.bounds().right() <= toggle.bounds().left(), "{id}");
            bottom = tool.bounds().bottom();
        }

        window.scroll(
            "DataGrid",
            ScrollDelta::Pixels(point(px(0.), px(5000.))),
            cx,
        );
        window.click("CheckBox", cx);
        assert!(window.find("agreed").visible());
        assert_eq!(window.find("CheckBox").selected(), Some(true));
        assert_eq!(window.find("menu-toggle").expanded(), Some(false));
        window.click("menu-toggle", cx);
        assert_eq!(window.find("CheckBox").selected(), Some(true));
        assert_eq!(window.find("menu-toggle").expanded(), Some(true));
    });
}

#[gpui_kit::test]
fn icon_rail_bypasses_filters_and_restores_them_on_search(cx: &mut TestAppContext) {
    with_gallery(cx, 1280., 820., |window, cx| {
        let section = ("menu-section", 1usize);
        window.click(section, cx);
        window.click("menu-search", cx);
        window.input("slider", cx);
        assert!(window.try_find("Button").is_none());

        window.click("menu-toggle", cx);
        assert!(window.find("Button").visible());
        assert!(window.find("Avatar").visible());
        window.click("menu-search-button", cx);

        let search = window.find("menu-search");
        assert_eq!(search.focused(), Some(true));
        assert_eq!(search.value(), Some("slider"));
        assert!(window.try_find("Avatar").is_none());
        window.press("escape", cx);
        assert_eq!(window.find(section).expanded(), Some(false));
    });
}

#[gpui_kit::test]
fn short_icon_rail_scrolls_between_fixed_search_and_tools(cx: &mut TestAppContext) {
    with_gallery(cx, 760., 520., |window, cx| {
        window.click("menu-toggle", cx);
        let search = window.find("menu-search-button").bounds();
        let footer = window.find("docs").bounds();
        let content = window.find(("Light", 0usize)).bounds();
        window.scroll("Button", ScrollDelta::Pixels(point(px(0.), px(-5000.))), cx);

        assert_eq!(window.find("menu-search-button").bounds(), search);
        assert_eq!(window.find("docs").bounds(), footer);
        assert_eq!(window.find(("Light", 0usize)).bounds(), content);
        assert!(window.find("DataGrid").bounds().bottom() <= footer.top());
        window.click("DataGrid", cx);
        window.click("toggle-mode", cx);
        assert!(cx.theme().is_dark());
        assert_eq!(window.find("DataGrid").selected(), Some(true));
        assert_eq!(window.find("menu-toggle").expanded(), Some(false));

        window.click("menu-toggle", cx);
        let selected = window.find("DataGrid");
        assert_eq!(selected.selected(), Some(true));
        assert!(selected.visible());
        assert!(selected.bounds().top() >= window.find("menu-search").bounds().bottom());
        assert!(selected.bounds().bottom() <= window.find("docs").bounds().top());
    });
}

#[gpui_kit::test]
async fn search_shortcut_reopens_the_menu_and_accepts_typing(cx: &mut TestAppContext) {
    let handle = open_gallery(cx, 760., 520.);
    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);
        window.click("menu-toggle", cx);
        assert!(window.try_find("menu-search").is_none());
        window.press("secondary-k", cx);
    })
    .unwrap();

    cx.wait_for(handle.into(), Duration::from_secs(1), |window, _| {
        window
            .try_find("menu-search")
            .is_some_and(|field| field.focused() == Some(true))
    })
    .await;
    cx.update_window(handle.into(), |_, window, cx| {
        window.input("checkbox", cx);
        assert!(window.find("CheckBox").visible());
        assert!(window.try_find("RadioButton").is_none());
    })
    .unwrap();
}

#[gpui_kit::test]
fn search_and_enter_reach_each_demo(cx: &mut TestAppContext) {
    let handle = open_gallery(cx, 760., 520.);
    for name in MENU_PAGES {
        cx.update_window(handle.into(), |_, window, cx| {
            window.render_frame(cx);
            window.click("menu-search", cx);
            window.press("escape", cx);
            window.input(name, cx);
            window.press("enter", cx);
        })
        .unwrap();

        cx.run_until_parked();
        cx.update_window(handle.into(), |_, window, cx| {
            window.render_frame(cx);
            assert_eq!(window.find(name).selected(), Some(true), "{name}");
            assert_eq!(
                window.try_find(("Light", 0usize)).is_some(),
                name == "Button"
            );
        })
        .unwrap();
    }
}

#[gpui_kit::test]
fn scrolling_a_page_keeps_navigation_fixed_and_loading_can_be_reset(cx: &mut TestAppContext) {
    with_gallery(cx, 1080., 780., |window, cx| {
        let nav = window.find("Button").bounds();
        let footer = window.find("toggle-mode").bounds();
        window.scroll(
            ("Light", 0usize),
            ScrollDelta::Pixels(point(px(0.), px(-5000.))),
            cx,
        );
        assert_eq!(window.find("Button").bounds(), nav);
        assert_eq!(window.find("toggle-mode").bounds(), footer);
        assert!(!window.find(("Light", 0usize)).visible());
        window.click("state-loading", cx);
        assert_eq!(window.find("state-loading").label(), Some("提交中"));
        window.click("state-reset", cx);
        assert_eq!(window.find("state-reset").disabled(), Some(true));
        window.click("CheckBox", cx);
        assert!(window.find("agreed").visible());
        window.click("Button", cx);
        assert!(window.find(("Light", 0usize)).visible());
    });
}

#[gpui_kit::test]
async fn dropdown_and_toggle_examples_respond_to_input(cx: &mut TestAppContext) {
    let handle = open_gallery(cx, 1080., 960.);
    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);
        let distance = window.find(("dropdown", 0usize)).bounds().top() - px(180.);
        window.scroll(
            ("Light", 0usize),
            ScrollDelta::Pixels(point(px(0.), -distance)),
            cx,
        );
        window.click(("dropdown", 0usize), cx);
        assert!(window.find_by_label("Submit All").visible());
        window.press("escape", cx);
    })
    .unwrap();
    cx.wait_for(handle.into(), Duration::from_secs(1), |window, _| {
        window.try_find_by_label("Submit All").is_none()
    })
    .await;

    cx.update_window(handle.into(), |_, window, cx| {
        window.scroll(
            ("dropdown", 0usize),
            ScrollDelta::Pixels(point(px(0.), px(-5000.))),
            cx,
        );
        let id = ("toggle", 0usize);
        assert_eq!(window.find(id).checked(), Some(false));
        window.click(id, cx);
        assert_eq!(window.find(id).checked(), Some(true));
        assert_eq!(window.find(("toggle", 1usize)).checked(), Some(false));

        let mixed = ("toggle", 14usize);
        assert_eq!(window.find(mixed).label(), Some("Default，部分选中"));
        window.click(mixed, cx);
        assert_eq!(window.find(mixed).checked(), Some(false));
        window.click(mixed, cx);
        assert_eq!(window.find(mixed).checked(), Some(true));
        window.click(mixed, cx);
        assert_eq!(window.find(mixed).label(), Some("Default，部分选中"));
    })
    .unwrap();
}

#[gpui_kit::test]
fn menu_scroll_does_not_displace_footer_or_content(cx: &mut TestAppContext) {
    with_gallery(cx, 760., 520., |window, cx| {
        let footer = window.find("menu-settings").bounds();
        let title = window.find("menu-search").bounds();
        let button = window.find(("Solid", 0usize)).bounds();

        window.scroll("Button", ScrollDelta::Pixels(point(px(0.), px(-5000.))), cx);

        assert_eq!(window.find("menu-settings").bounds(), footer);
        assert_eq!(window.find("menu-search").bounds(), title);
        assert_eq!(window.find(("Solid", 0usize)).bounds(), button);
        assert!(!window.find("Button").visible());
        window.click("DataGrid", cx);
        assert_eq!(window.find("DataGrid").selected(), Some(true));
        window.click("toggle-mode", cx);
        assert!(cx.theme().is_dark());
        assert_eq!(window.find("DataGrid").selected(), Some(true));

        window.click("menu-toggle", cx);
        let selected = window.find("DataGrid");
        assert_eq!(selected.selected(), Some(true));
        assert!(selected.visible());
        assert!(selected.bounds().top() >= window.find("menu-search-button").bounds().bottom());
        assert!(selected.bounds().bottom() <= window.find("docs").bounds().top());
    });
}

#[gpui_kit::test]
async fn settings_can_switch_menu_labels_without_changing_page(cx: &mut TestAppContext) {
    let handle = open_gallery(cx, 1080., 780.);
    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);
        window.click("menu-settings", cx);
        let option = window.find_by_label("仅显示英文名称");
        let id = option.path().last().unwrap().clone();
        window.within("popup-menu").click(id, cx);
    })
    .unwrap();
    cx.wait_for(handle.into(), Duration::from_secs(1), |window, _| {
        window.try_find("popup-menu").is_none()
    })
    .await;
    cx.update_window(handle.into(), |_, window, _| {
        assert_eq!(window.find("Button").label(), Some("Button"));
        assert_eq!(window.find("Button").selected(), Some(true));
        assert_eq!(window.find_by_label("Button").selected(), Some(true));
        assert_eq!(window.find_by_label("Button group").expanded(), Some(true));
        assert!(window.find("size-large").visible());
    })
    .unwrap();
}

#[gpui_kit::test]
async fn theme_picker_preserves_rail_page_and_toggles_within_each_pair(cx: &mut TestAppContext) {
    let handle = open_gallery(cx, 760., 520.);
    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);
        assert_eq!(window.find("theme-picker").label(), Some("Semi Light"));
        window.click("menu-toggle", cx);
        window.click("CheckBox", cx);
        window.click("agreed", cx);
    })
    .unwrap();

    for (choice, opposite, dark) in [
        ("One Dark", "One Light", true),
        ("Semi Dark", "Semi Light", true),
        ("One Light", "One Dark", false),
        ("Semi Light", "Semi Dark", false),
    ] {
        cx.update_window(handle.into(), |_, window, cx| {
            window.click("theme-picker", cx);
            let option = window.find_by_label(choice);
            assert!(option.visible(), "{choice}");
            let id = option.path().last().unwrap().clone();
            window.within("popup-menu").click(id, cx);
        })
        .unwrap();
        cx.wait_for(handle.into(), Duration::from_secs(1), |window, _| {
            window.try_find("popup-menu").is_none()
        })
        .await;

        cx.update_window(handle.into(), |_, window, cx| {
            assert_eq!(window.find("theme-picker").label(), Some(choice));
            assert_eq!(cx.theme().is_dark(), dark);
            window.click("toggle-mode", cx);
            assert_eq!(window.find("theme-picker").label(), Some(opposite));
            assert_eq!(cx.theme().is_dark(), !dark);
            assert_eq!(window.find("menu-toggle").expanded(), Some(false));
            assert_eq!(window.find("CheckBox").selected(), Some(true));
            assert_eq!(window.find("agreed").checked(), Some(false));
        })
        .unwrap();
    }
}

#[gpui_kit::test]
fn sidebar_search_uses_a_distinct_fill_and_preserves_hover(cx: &mut TestAppContext) {
    use gpui_kit::component::ThemeMode;
    use gpui_semi::theme::{DARK, LIGHT, ONE_DARK, ONE_LIGHT, apply_with_mode};

    with_gallery(cx, 1280., 820., |window, cx| {
        for (light, dark) in [(LIGHT, DARK), (ONE_LIGHT, ONE_DARK)] {
            for mode in [ThemeMode::Light, ThemeMode::Dark] {
                apply_with_mode(light, dark, mode, cx).unwrap();
                window.render_frame(cx);
                let theme = cx.theme();
                let idle = if light == ONE_LIGHT {
                    theme.background
                } else {
                    theme.secondary
                };
                let name = if mode.is_dark() { dark } else { light };
                assert_ne!(idle, theme.sidebar, "{name}");

                for (target, fill) in [("Button", idle), ("menu-search", theme.secondary_hover)] {
                    window.hover(target, cx);
                    let bounds = window
                        .find("menu-search")
                        .bounds()
                        .scale(window.scale_factor());
                    assert!(
                        window.painted_quads().iter().any(|quad| {
                            quad.bounds == bounds && quad.background == fill.into()
                        }),
                        "{name} 指针位于 {target} 时搜索框底色不符合预期"
                    );
                }
            }
        }
    });
}

#[gpui_kit::test]
fn input_variants_keep_their_own_values_and_password_visibility(cx: &mut TestAppContext) {
    with_gallery(cx, 1280., 820., |window, cx| {
        window.click("TextBox", cx);
        let disabled = window.find("text-disabled");
        assert_eq!(disabled.value(), Some("不可编辑"));
        window.click("text-disabled", cx);
        assert_ne!(window.find("text-disabled").focused(), Some(true));
        let name = window.find("text-name");
        let search = window.find("text-search");
        assert_eq!(name.bounds().top(), search.bounds().top());
        window.click("text-domain", cx);
        window.input("example", cx);
        let toggle_label = window.find("toggle-mask").label().unwrap().to_owned();
        window.click("toggle-mask", cx);
        assert_ne!(
            window.find("toggle-mask").label(),
            Some(toggle_label.as_str())
        );
        window.click("toggle-mask", cx);
        assert_eq!(
            window.find("toggle-mask").label(),
            Some(toggle_label.as_str())
        );
        window.click("toggle-mode", cx);
        window.click("ComboBox", cx);
        window.click("TextBox", cx);
        assert_eq!(window.find("text-domain").value(), Some("example"));
        assert_eq!(window.find("text-name").value().unwrap_or_default(), "");
    });
}

#[gpui_kit::test]
fn combo_variants_keep_their_selection_and_disabled_state(cx: &mut TestAppContext) {
    let handle = open_gallery(cx, 1280., 820.);
    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);
        window.click("ComboBox", cx);
        assert_eq!(window.find("combo-clear").value(), Some("Rust"));
        assert_eq!(window.find("combo-disabled").disabled(), Some(true));
        window.click("combo-disabled", cx);
        assert_ne!(window.find("combo-disabled").expanded(), Some(true));
        let heights = ["combo-small", "combo-medium", "combo-large"]
            .map(|id| window.find(id).bounds().size.height);
        assert!(heights[0] < heights[1] && heights[1] < heights[2]);
        window.click("combo-clear", cx);
        window.render_frame(cx);
        let option = window.find_by_label("TypeScript");
        let id = option.path().last().unwrap().clone();
        window.click(id, cx);
    })
    .unwrap();
    cx.run_until_parked();
    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);
        assert_eq!(window.find("combo-clear").value(), Some("TypeScript"));
        window.click("Button", cx);
        window.click("ComboBox", cx);
        assert_eq!(window.find("combo-clear").value(), Some("TypeScript"));
    })
    .unwrap();
}

#[gpui_kit::test]
async fn searchable_combo_filters_and_clears_without_resetting_other_fields(
    cx: &mut TestAppContext,
) {
    let handle = open_gallery(cx, 1280., 820.);
    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);
        window.click("ComboBox", cx);
        window.click("combo-search", cx);
    })
    .unwrap();
    cx.run_until_parked();
    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);
        assert!(window.find_by_label("TypeScript").visible());
        window.input("kotl", cx);
    })
    .unwrap();
    cx.wait_for(handle.into(), Duration::from_secs(1), |window, _| {
        window.try_find_by_label("TypeScript").is_none()
            && window.try_find_by_label("Kotlin").is_some()
    })
    .await;
    cx.update_window(handle.into(), |_, window, cx| {
        window.press("enter", cx);
    })
    .unwrap();
    cx.run_until_parked();
    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);
        assert_eq!(window.find("combo-search").value(), Some("Kotlin"));
        window.within("combo-search").click("clean", cx);
        assert_ne!(window.find("combo-search").value(), Some("Kotlin"));
        assert_eq!(window.find("combo-clear").value(), Some("Rust"));
    })
    .unwrap();
}

#[gpui_kit::test]
fn tab_styles_preserve_selection_and_skip_disabled_items(cx: &mut TestAppContext) {
    with_gallery(cx, 1280., 820., |window, cx| {
        window.click("TabControl", cx);
        for bar in ["tabs-line", "tabs-card", "tabs-button"] {
            let mut tabs = window.within(bar);
            let disabled = tabs.find_by_label("无效");
            assert_eq!(disabled.disabled(), Some(true));
            let start = tabs.find_by_label("快速起步");
            assert!(
                start.bounds().size.width > tabs.find_by_label("文档").bounds().size.width,
                "{bar} 应根据可见标题的长度分配宽度"
            );
            tabs.click(start.path().last().unwrap().clone(), cx);
            assert_eq!(tabs.find_by_label("快速起步").selected(), Some(true));
            tabs.click(disabled.path().last().unwrap().clone(), cx);
            assert_eq!(tabs.find_by_label("快速起步").selected(), Some(true));
        }
        window.click("toggle-mode", cx);
        assert_eq!(
            window
                .within("tabs-line")
                .find_by_label("快速起步")
                .selected(),
            Some(true)
        );
    });
}
