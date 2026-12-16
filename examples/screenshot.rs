//! 在 macOS 上把展示页离屏渲染成图片，不依赖屏幕录制权限，用来核对外观。
//!
//! 用法：`cargo run --example screenshot -- [输出文件] [选项]`，默认输出到 `target/screenshots/gallery.png`。
//!
//! - `--zed` 选择 Zed One 配色，默认使用 Semi 配色
//! - `--dark` 切换为暗色，可与 `--zed` 组合使用
//! - `--page <控件名>`：打开指定页面，例如 `--page Notification`，默认打开 Overview
//! - `--size <宽>x<高>`：设置窗口大小，例如 `760x520`
//! - `--scroll <距离>`：先向下滚动这么多
//! - `--click <x>,<y>`、`--double-click <x>,<y>`：按顺序执行，支持先选分组再双击编辑
//! - `--hover <x>,<y>`：最后把鼠标停在这个位置
//!
//! 坐标和距离都是窗口内的逻辑像素；截图是 2 倍图时要先除以 2。

#[cfg(any(target_os = "macos", test))]
#[path = "gallery/view.rs"]
mod view;

#[cfg(not(target_os = "macos"))]
fn main() -> Result<(), &'static str> {
    Err("GPUI 0.3 的离屏截图仅支持 macOS。可用 cargo run --example gallery 打开展示页。")
}

#[cfg(target_os = "macos")]
use {
    gpui_kit::*,
    std::{path::PathBuf, sync::Arc, time::Duration},
    view::{Gallery, Page},
};

#[cfg(target_os = "macos")]
struct Options {
    page: Page,
    output: PathBuf,
    size: Size<Pixels>,
    zed: bool,
    dark: bool,
    scroll: f32,
    clicks: Vec<(Point<Pixels>, bool)>,
    hover: Option<Point<Pixels>>,
}

#[cfg(target_os = "macos")]
fn main() -> Result<()> {
    let options = parse_args()?;
    if let Some(dir) = options.output.parent() {
        std::fs::create_dir_all(dir)?;
    }

    let mut cx = VisualTestAppContext::with_asset_source(
        platform::current_platform(false),
        Arc::new(assets::AllAssets),
    );
    cx.update(|cx| {
        init(cx);
        view::init_theme(options.zed, options.dark, cx);
    });

    // 系统会把窗口高度限制在屏幕以内，所以靠 `--scroll` 分段截。
    let window: AnyWindowHandle = cx
        .open_offscreen_window(options.size, |window, cx| {
            let gallery = cx.new(|cx| Gallery::new(options.page, window, cx));
            cx.new(|cx| base::Root::new(gallery, window, cx))
        })?
        .into();
    draw(&mut cx, window)?;

    if options.scroll != 0. {
        let viewport = cx.update_window(window, |_, window, _| window.viewport_size())?;
        cx.simulate_event(
            window,
            ScrollEvent {
                position: point(viewport.width * 0.5, viewport.height * 0.5),
                delta: ScrollDelta::Pixels(point(px(0.), px(-options.scroll))),
                ..Default::default()
            },
        );
        draw(&mut cx, window)?;
    }

    for (position, double) in options.clicks {
        cx.simulate_click(window, position, Modifiers::default());
        if double {
            cx.run_until_parked();
            cx.simulate_event(
                window,
                MouseDownEvent {
                    position,
                    button: MouseButton::Left,
                    click_count: 2,
                    ..Default::default()
                },
            );
            cx.simulate_event(
                window,
                MouseUpEvent {
                    position,
                    button: MouseButton::Left,
                    click_count: 2,
                    ..Default::default()
                },
            );
        }
        draw(&mut cx, window)?;
    }

    if let Some(position) = options.hover {
        cx.simulate_mouse_move(window, position, None, Modifiers::default());
        // 先命中目标，再推进悬停计时器，让延时提示和二级菜单也能出现在截图中。
        draw(&mut cx, window)?;
        cx.advance_clock(Duration::from_millis(850));
        draw(&mut cx, window)?;
    }

    cx.capture_screenshot(window)?.save(&options.output)?;
    println!("已保存 {}", options.output.display());

    Ok(())
}

/// 连着画几帧，让弹层定位和过渡动画走完。
#[cfg(target_os = "macos")]
fn draw(cx: &mut VisualTestAppContext, window: AnyWindowHandle) -> Result<()> {
    for _ in 0..4 {
        cx.run_until_parked();
        cx.update_window(window, |_, window, cx| {
            window.draw(cx).clear(cx);
        })?;

        // 动画按真实时间走，定时器按测试时钟走，两边都推进一下。
        std::thread::sleep(Duration::from_millis(80));
        cx.advance_clock(Duration::from_millis(80));
    }

    cx.run_until_parked();

    Ok(())
}

#[cfg(target_os = "macos")]
fn parse_args() -> Result<Options> {
    let mut options = Options {
        page: Page::Overview,
        output: PathBuf::from("target/screenshots/gallery.png"),
        size: size(px(1080.), px(960.)),
        zed: false,
        dark: false,
        scroll: 0.,
        clicks: Vec::new(),
        hover: None,
    };

    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        let mut value = || args.next().unwrap_or_else(|| panic!("{arg} 后面缺少参数"));

        match arg.as_str() {
            "--page" => options.page = Page::from_key(&args.next().unwrap_or_default())?,
            "--zed" => options.zed = true,
            "--dark" => options.dark = true,
            "--size" => {
                let dimensions = value();
                let (width, height) = dimensions.split_once('x').expect("窗口大小格式为 宽x高");
                let width = width.parse::<u16>().expect("宽度应为整数");
                let height = height.parse::<u16>().expect("高度应为整数");
                assert!(width > 0 && height > 0, "窗口大小必须为正数");
                options.size = size(px(width.into()), px(height.into()));
            }
            "--scroll" => options.scroll = parse_number(&value()),
            "--click" | "--double-click" => options
                .clicks
                .push((parse_point(&value()), arg == "--double-click")),
            "--hover" => options.hover = Some(parse_point(&value())),
            _ => options.output = PathBuf::from(&arg),
        }
    }

    Ok(options)
}

#[cfg(target_os = "macos")]
fn parse_number(text: &str) -> f32 {
    text.trim()
        .parse()
        .unwrap_or_else(|_| panic!("无法解析数字：{text}"))
}

#[cfg(target_os = "macos")]
fn parse_point(text: &str) -> Point<Pixels> {
    let (x, y) = text
        .split_once(',')
        .unwrap_or_else(|| panic!("坐标要写成 x,y：{text}"));

    point(px(parse_number(x)), px(parse_number(y)))
}
