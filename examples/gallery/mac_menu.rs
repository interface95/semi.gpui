//! 系统菜单只属于 macOS 示例应用，主题库不会接管宿主菜单。
use gpui_kit::*;

actions!(semi_gallery, [QuitGallery, HideGallery, ToggleAppearance]);

pub(super) fn install(cx: &mut App) {
    use gpui_kit::component::input;
    cx.on_action(|_: &QuitGallery, cx| cx.quit())
        .on_action(|_: &HideGallery, cx| cx.hide())
        .on_action(|_: &ToggleAppearance, cx| gpui_semi::toggle_mode(cx));
    cx.bind_keys([
        KeyBinding::new("cmd-q", QuitGallery, None),
        KeyBinding::new("cmd-h", HideGallery, None),
        KeyBinding::new("cmd-shift-l", ToggleAppearance, None),
    ]);
    cx.set_menus([
        Menu::new("Semi.GPUI").items([
            MenuItem::os_submenu("服务", SystemMenuType::Services),
            MenuItem::separator(),
            MenuItem::action("隐藏 Semi.GPUI", HideGallery),
            MenuItem::action("退出 Semi.GPUI", QuitGallery),
        ]),
        Menu::new("编辑").items([
            MenuItem::os_action("撤销", input::Undo, OsAction::Undo),
            MenuItem::os_action("重做", input::Redo, OsAction::Redo),
            MenuItem::separator(),
            MenuItem::os_action("剪切", input::Cut, OsAction::Cut),
            MenuItem::os_action("复制", input::Copy, OsAction::Copy),
            MenuItem::os_action("粘贴", input::Paste, OsAction::Paste),
            MenuItem::os_action("全选", input::SelectAll, OsAction::SelectAll),
        ]),
        Menu::new("显示").items([MenuItem::action("切换明暗外观", ToggleAppearance)]),
    ]);
}

#[cfg(test)]
mod tests {
    use gpui_kit::{TestAppContext, component::ActiveTheme as _};
    #[gpui_kit::test]
    fn native_menu_is_installed_and_toggle_retains_the_palette(cx: &mut TestAppContext) {
        cx.update(|cx| {
            gpui_kit::init(cx);
            crate::view::init_theme(true, false, cx);
            super::install(cx);
            let menus = cx.get_menus().unwrap();
            let titles: Vec<_> = menus.iter().map(|m| m.name.as_ref()).collect();
            assert_eq!(titles, ["Semi.GPUI", "编辑", "显示"]);
            assert_eq!(menus[1].items.len(), 7);
            cx.dispatch_action(&super::ToggleAppearance);
        });
        cx.run_until_parked();
        cx.update(|cx| assert_eq!(cx.theme().theme_name(), "One Dark"));
    }
}
