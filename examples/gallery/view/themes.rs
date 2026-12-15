//! 预览各组主题。当前选项直接读取 GPUI Kit 的全局主题，侧栏切换明暗后也保持同步。

use gpui_kit::component::{
    ActiveTheme as _, IconName, Sizable as _, ThemeMode,
    button::{Button, ButtonVariants as _},
    menu::{DropdownMenu as _, PopupMenuItem},
};
use gpui_kit::{Anchor, App, IntoElement};
use gpui_semi::theme;

const SEMI: (&str, &str) = (theme::LIGHT, theme::DARK);
const ONE: (&str, &str) = (theme::ONE_LIGHT, theme::ONE_DARK);

pub(crate) fn init_theme(zed: bool, dark: bool, cx: &mut App) {
    theme::register(cx);
    let pair = if zed { ONE } else { SEMI };
    let mode = if dark {
        ThemeMode::Dark
    } else {
        ThemeMode::Light
    };
    select(pair, mode, cx);
}

fn select((light, dark): (&str, &str), mode: ThemeMode, cx: &mut App) {
    theme::apply_with_mode(light, dark, mode, cx).expect("Gallery 的内嵌主题应当已注册");
}

pub(super) fn picker(cx: &App) -> impl IntoElement {
    let current = cx.theme().theme_name().clone();
    Button::new("theme-picker")
        .ghost()
        .small()
        .icon(IconName::Palette)
        .label(current.clone())
        .dropdown_caret(true)
        .tooltip("切换主题")
        .dropdown_menu_with_anchor(Anchor::TopRight, move |mut menu, _, _| {
            for (group, pair) in [("Semi Design", SEMI), ("Zed", ONE)] {
                menu = menu.label(group);
                for (name, mode) in [(pair.0, ThemeMode::Light), (pair.1, ThemeMode::Dark)] {
                    menu = menu.item(
                        PopupMenuItem::new(name)
                            .checked(current == name)
                            .on_click(move |_, _, cx| select(pair, mode, cx)),
                    );
                }
            }
            menu
        })
}

#[cfg(test)]
#[gpui_kit::test]
fn gallery_and_screenshot_start_with_the_requested_palette(cx: &mut gpui_kit::TestAppContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        for (zed, dark, name) in [
            (false, false, "Semi Light"),
            (true, true, "One Dark"),
            (true, false, "One Light"),
            (false, true, "Semi Dark"),
        ] {
            init_theme(zed, dark, cx);
            assert_eq!(cx.theme().theme_name().as_ref(), name);
            assert_eq!(cx.theme().is_dark(), dark);
        }
    });
}
