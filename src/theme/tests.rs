use super::{DARK, LIGHT, apply, init, register, toggle_mode};
use gpui_kit::component::{ActiveTheme as _, Colorize as _, Theme, ThemeMode, ThemeRegistry};
use gpui_kit::{App, TestAppContext, px};

const LIGHT_PRIMARY: &str = "#0064FA";
const DARK_PRIMARY: &str = "#54A9FF";

fn primary_hex(cx: &App) -> String {
    cx.theme().primary.to_hex().to_uppercase()
}

#[gpui_kit::test]
fn shared_semantic_colors_resolve_at_render_time(cx: &mut TestAppContext) {
    use crate::SemanticColor;

    cx.update(|cx| {
        gpui_kit::init(cx);
        init(cx);
        for (light, dark) in [
            (LIGHT, DARK),
            (super::ONE_LIGHT, super::ONE_DARK),
            (super::CONTRAST_LIGHT, super::CONTRAST_DARK),
        ] {
            apply(light, dark, cx).unwrap();
            for _ in 0..2 {
                let t = cx.theme();
                for (kind, fill) in [
                    (SemanticColor::Neutral, t.secondary),
                    (SemanticColor::Primary, t.primary),
                    (SemanticColor::Info, t.info),
                    (SemanticColor::Success, t.success),
                    (SemanticColor::Warning, t.warning),
                    (SemanticColor::Danger, t.danger),
                ] {
                    assert_eq!(kind.color(t), fill);
                    let ink = kind.text(t);
                    for (fg, bg) in [
                        (ink, t.background),
                        (ink, t.background.blend(fill.opacity(0.14))),
                        (kind.foreground(t), fill),
                    ] {
                        assert!(
                            super::colors::contrast(fg, bg) >= 4.5,
                            "{} {kind:?} {} on {}",
                            t.theme_name(),
                            fg.to_hex(),
                            bg.to_hex()
                        );
                    }
                }
                toggle_mode(cx);
            }
        }
    });
}

#[gpui_kit::test]
fn init_applies_semi_palette(cx: &mut TestAppContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);

        init(cx);

        assert!(!cx.theme().is_dark());
        assert_eq!(primary_hex(cx), LIGHT_PRIMARY);
        assert_eq!(cx.theme().radius, px(3.));
    });
}

#[gpui_kit::test]
fn init_keeps_current_mode(cx: &mut TestAppContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        Theme::change(ThemeMode::Dark, None, cx);

        init(cx);

        assert!(cx.theme().is_dark());
        assert_eq!(primary_hex(cx), DARK_PRIMARY);
    });
}

#[gpui_kit::test]
fn palette_survives_mode_switch(cx: &mut TestAppContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        init(cx);

        toggle_mode(cx);
        assert_eq!(primary_hex(cx), DARK_PRIMARY);
        assert_eq!(cx.theme().tab_active_foreground, cx.theme().primary);

        toggle_mode(cx);
        assert_eq!(primary_hex(cx), LIGHT_PRIMARY);
        assert_eq!(cx.theme().tab_active_foreground, cx.theme().primary);
    });
}

#[gpui_kit::test]
fn registering_themes_keeps_the_hosts_active_theme(cx: &mut TestAppContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        let original = cx.theme().light_theme.name.clone();
        let colors = cx.theme().colors;
        register(cx);
        register(cx);

        let registry = ThemeRegistry::global(cx).themes();
        assert_eq!(registry[LIGHT].mode, ThemeMode::Light);
        assert_eq!(registry[DARK].mode, ThemeMode::Dark);
        assert_eq!(cx.theme().light_theme.name, original);
        assert_eq!(cx.theme().colors, colors);
    });
}

#[gpui_kit::test]
fn invalid_names_or_modes_do_not_partially_apply_a_pair(cx: &mut TestAppContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        register(cx);
        let before = cx.theme().clone();

        for (light, dark) in [
            (LIGHT, "missing"),
            (DARK, LIGHT),
            ("missing", DARK),
            (LIGHT, LIGHT),
        ] {
            let err = apply(light, dark, cx).unwrap_err();
            let expected = if light == LIGHT {
                (dark, ThemeMode::Dark)
            } else {
                (light, ThemeMode::Light)
            };
            assert_eq!((err.name.as_str(), err.mode), expected);
            assert!(err.to_string().contains(expected.0));
            assert_eq!(cx.theme().light_theme.name, before.light_theme.name);
            assert_eq!(cx.theme().dark_theme.name, before.dark_theme.name);
            assert_eq!(cx.theme().colors, before.colors);
        }
    });
}

#[gpui_kit::test]
fn switching_uses_the_selected_pair_without_leaking_inactive_styles(cx: &mut TestAppContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        init(cx);
        ThemeRegistry::global_mut(cx)
            .load_themes_from_str(r##"{"themes":[
                {"name":"Custom Light","mode":"light","colors":{"primary.background":"#112233"}},
                {"name":"Custom Dark","mode":"dark","radius":12,"colors":{"primary.background":"#ABCDEF"}}
            ]}"##)
            .unwrap();

        apply("Custom Light", "Custom Dark", cx).unwrap();
        assert_eq!(primary_hex(cx), "#112233");
        assert_eq!(cx.theme().radius, px(3.));
        toggle_mode(cx);
        assert_eq!(primary_hex(cx), "#ABCDEF");
        assert_eq!(cx.theme().radius, px(12.));
        apply("Custom Light", "Custom Dark", cx).unwrap();
        toggle_mode(cx);
        assert_eq!(cx.theme().radius, px(3.));
        assert_eq!(primary_hex(cx), "#112233");
        toggle_mode(cx);

        apply(LIGHT, DARK, cx).unwrap();
        assert!(cx.theme().is_dark());
        assert_eq!(primary_hex(cx), DARK_PRIMARY);
        assert_eq!(cx.theme().radius, px(3.));
        Theme::change(ThemeMode::Light, None, cx);
        assert_eq!(primary_hex(cx), LIGHT_PRIMARY);
    });
}

#[gpui_kit::test]
fn one_sided_style_overrides_do_not_change_the_registered_theme(cx: &mut TestAppContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        init(cx);
        let before = cx.theme().clone();
        ThemeRegistry::global_mut(cx)
            .load_themes_from_str(
                r#"{"themes":[
                {"name":"Large","mode":"light","radius.lg":16,"window.radius":20,
                 "font.size":20,"font.family":"Helvetica","mono_font.family":"Monaco",
                 "mono_font.size":18,"shadow":false},
                {"name":"Plain","mode":"dark"}
            ]}"#,
            )
            .unwrap();

        apply("Large", "Plain", cx).unwrap();
        assert_eq!(cx.theme().radius_lg, px(16.));
        assert_eq!(cx.theme().font_size, px(20.));
        assert!(!cx.theme().shadow);

        apply("Large", "Plain", cx).unwrap();
        toggle_mode(cx);
        let current = cx.theme();
        assert_eq!(current.radius_lg, before.radius_lg);
        assert_eq!(current.window_radius, before.window_radius);
        assert_eq!(current.font_size, before.font_size);
        assert_eq!(current.mono_font_size, before.mono_font_size);
        assert_eq!(current.shadow, before.shadow);
        assert_eq!(
            current.dark_theme.font_family.as_ref(),
            Some(&before.font_family)
        );
        assert_eq!(
            current.dark_theme.mono_font_family.as_ref(),
            Some(&before.mono_font_family)
        );
        let registered = &ThemeRegistry::global(cx).themes()["Plain"];
        assert_eq!(registered.radius_lg, None);
        assert_eq!(registered.font_family, None);
    });
}

#[gpui_kit::test]
fn one_preserves_zed_surfaces_and_toggles_independently_of_semi(cx: &mut TestAppContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        init(cx);
        let semi = cx.theme().colors;
        apply("One Light", "One Dark", cx).unwrap();
        let hex = |color: gpui_kit::Hsla| color.to_hex().to_uppercase();

        for (name, background, panel, text, primary, hover, selected) in [
            (
                "One Light",
                "#FAFAFA",
                "#EBEBEC",
                "#242529",
                "#5C78E2",
                "#DFDFE0",
                "#CACACA",
            ),
            (
                "One Dark", "#282C33", "#2F343E", "#DCE0E5", "#74ADE8", "#363C46", "#454A56",
            ),
        ] {
            let theme = cx.theme();
            assert_eq!(theme.theme_name().as_ref(), name);
            assert_eq!(hex(theme.background), background);
            assert_eq!(hex(theme.sidebar), panel);
            assert_eq!(hex(theme.foreground), text);
            assert_eq!(hex(theme.primary), primary);
            assert_eq!(hex(theme.sidebar_accent), hover);
            assert_eq!(hex(theme.sidebar_primary), selected);
            assert_eq!(theme.radius, px(3.));
            assert_ne!(theme.secondary, theme.background);
            assert_ne!(theme.secondary, theme.secondary_hover);
            assert_ne!(theme.button_danger, theme.button_danger_foreground);
            toggle_mode(cx);
        }

        apply(LIGHT, DARK, cx).unwrap();
        assert_eq!(cx.theme().colors, semi);
    });
}

#[gpui_kit::test]
fn table_selection_survives_the_kit_alpha_limit(cx: &mut TestAppContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        init(cx);
        for name in [LIGHT, DARK, super::CONTRAST_LIGHT, super::CONTRAST_DARK] {
            let t = super::preview(name, cx).unwrap();
            let selected = t.table.blend(t.table_active);
            let hover = t.table.blend(t.table_hover);
            assert_eq!(t.table_active, t.list_active);
            // 暗色的悬停底比选中底更亮，选中态通过蓝色而非亮度顺序区分。
            assert!(
                super::colors::contrast(t.table, selected) >= if t.is_dark() { 1.3 } else { 1.1 },
                "{name} 选中态过淡"
            );
            assert!(
                selected.to_rgb().b - selected.to_rgb().r
                    > hover.to_rgb().b - hover.to_rgb().r + 0.05,
                "{name} 选中态应与悬停态区分"
            );
            assert!(super::colors::contrast(t.foreground, selected) > 4.5);
        }
    });
}

#[gpui_kit::test]
fn semantic_states_are_consistent_across_dark_controls(cx: &mut TestAppContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        init(cx);
        for name in [DARK, super::CONTRAST_DARK] {
            let t = super::preview(name, cx).unwrap();
            assert_eq!(t.info_hover, t.button_info_hover);
            assert_eq!(t.info_active, t.button_info_active);
            assert_eq!(t.success_hover, t.button_success_hover);
            assert_eq!(t.success_active, t.button_success_active);
            assert_eq!(t.warning_hover, t.button_warning_hover);
            assert_eq!(t.warning_active, t.button_warning_active);
            assert_eq!(t.danger_hover, t.button_danger_hover);
            assert_eq!(t.danger_active, t.button_danger_active);
            assert_ne!(t.popover, t.background);
            assert!(super::colors::contrast(t.popover, t.popover_foreground) >= 4.5);
        }
    });
}

#[gpui_kit::test]
fn table_surfaces_share_list_selection_and_theme_chrome(cx: &mut TestAppContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        init(cx);
        for (light, dark) in [(LIGHT, DARK), (super::ONE_LIGHT, super::ONE_DARK)] {
            apply(light, dark, cx).unwrap();
            for _ in 0..2 {
                let theme = cx.theme();
                assert_eq!(theme.table, theme.background);
                if light == LIGHT {
                    assert_eq!(theme.table_head, theme.table);
                    assert_eq!(theme.table_head_foreground, theme.muted_foreground);
                    assert_ne!(theme.table_even, theme.table_hover);
                    assert_ne!(theme.table_even, theme.table);
                } else {
                    assert_eq!(theme.table_head, theme.secondary);
                    assert_eq!(theme.table_head_foreground, theme.foreground);
                    assert_eq!(theme.table_even, theme.muted);
                }
                assert_eq!(theme.table_foot, theme.secondary);
                assert_eq!(theme.table_foot_foreground, theme.foreground);
                assert_eq!(theme.table_row_border, theme.border);
                assert_eq!(theme.table_active, theme.list_active);
                assert_eq!(theme.table_active_border, theme.list_active_border);
                assert_eq!(theme.table_hover, theme.list_hover);
                toggle_mode(cx);
            }
        }
    });
}

#[gpui_kit::test]
fn contrast_pair_has_readable_text_and_independent_preview(cx: &mut TestAppContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        init(cx);
        assert!(super::preview("not-registered", cx).is_none());
        let preview = super::preview(super::CONTRAST_DARK, cx).unwrap();
        assert!(preview.is_dark());
        assert!(!cx.theme().is_dark());
        for (name, mode) in [
            ("Contrast Light", ThemeMode::Light),
            ("Contrast Dark", ThemeMode::Dark),
        ] {
            assert!(
                ThemeRegistry::global(cx).themes().contains_key(name),
                "missing {name}"
            );
            super::apply_with_mode("Contrast Light", "Contrast Dark", mode, cx).unwrap();
            let t = cx.theme();
            assert_eq!(t.theme_name(), name);
            for (ink, background) in [
                (t.foreground, t.background),
                (t.muted_foreground, t.background),
                (t.primary_foreground, t.primary),
                (t.sidebar_primary_foreground, t.sidebar_primary),
            ] {
                assert!(
                    super::colors::contrast(ink, background) >= 7.0,
                    "{name}: {} on {}",
                    ink.to_hex(),
                    background.to_hex()
                );
            }
        }
        toggle_mode(cx);
        assert_eq!(cx.theme().theme_name(), "Contrast Light");
    });
}
