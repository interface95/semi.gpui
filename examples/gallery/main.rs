//! Semi 组件展示应用，默认使用 Semi Light。
//!
//! 用 `--zed` 选择 Zed One 配色，`--dark` 切换为暗色。两者可以组合。
//! 可用 `--page` 直接打开指定页面，例如 `cargo run --example gallery -- --page Badge --zed --dark`。

#[cfg(target_os = "macos")]
mod mac_menu;
#[cfg(test)]
mod tests;
mod view;

use gpui_kit::component::TitleBar;
use gpui_kit::*;

use view::{Gallery, Page};

fn main() -> Result<()> {
    let mut args = std::env::args_os().skip(1);
    let page = if args.any(|arg| arg == "--page") {
        Page::from_key(&args.next().unwrap_or_default().to_string_lossy())?
    } else {
        Page::Overview
    };
    application().with_assets(assets::AllAssets).run(move |cx| {
        init(cx);
        #[cfg(target_os = "macos")]
        mac_menu::install(cx);
        let has_flag = |flag: &str| std::env::args_os().skip(1).any(|arg| arg == flag);
        view::init_theme(has_flag("--zed"), has_flag("--dark"), cx);

        // 关掉最后一个窗口时退出进程。
        cx.on_window_closed(|cx, _| {
            if cx.windows().is_empty() {
                cx.quit();
            }
        })
        .detach();

        // 默认宽度让带下拉箭头的七种按钮也能排在同一行。
        let bounds = Bounds::centered(None, size(px(1280.), px(820.)), cx);
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            window_min_size: Some(size(px(760.), px(520.))),
            // 系统标题栏是透明的，这个标题不会画在窗口上，
            // 只出现在调度中心、窗口菜单这些地方。
            titlebar: Some(TitlebarOptions {
                title: Some("Semi Design".into()),
                ..TitleBar::title_bar_options()
            }),
            ..TitleBar::window_options()
        };

        open_window(options, cx, move |window, cx| {
            cx.new(|cx| Gallery::new(page, window, cx))
        })
        .detach_and_log_err(cx);
    });
    Ok(())
}
