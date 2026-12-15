//! Gallery 和截图示例共用的窗口测试环境。
use super::{Gallery, Page};
use gpui_kit::test::TestWindowExt as _;
use gpui_kit::{
    App, AppContext, InputEvent as _, ScrollDelta, ScrollEvent, TestAppContext, Window,
    WindowHandle, base, point, px, size,
};

pub(crate) fn open_gallery(
    cx: &mut TestAppContext,
    width: f32,
    height: f32,
) -> WindowHandle<base::Root> {
    open_page(cx, Page::Button, width, height)
}

pub(crate) fn open_page(
    cx: &mut TestAppContext,
    page: Page,
    width: f32,
    height: f32,
) -> WindowHandle<base::Root> {
    cx.update(|cx| {
        gpui_kit::init(cx);
        gpui_semi::init(cx);
        cx.set_reduce_motion(true);
    });
    cx.open_window(size(px(width), px(height)), |window, cx| {
        let gallery = cx.new(|cx| Gallery::new(page, window, cx));
        base::Root::new(gallery, window, cx)
    })
}

pub(crate) fn with_gallery(
    cx: &mut TestAppContext,
    width: f32,
    height: f32,
    check: impl FnOnce(&mut Window, &mut App),
) {
    with_page(cx, Page::Button, width, height, check);
}

pub(crate) fn with_page(
    cx: &mut TestAppContext,
    page: Page,
    width: f32,
    height: f32,
    check: impl FnOnce(&mut Window, &mut App),
) {
    let handle = open_page(cx, page, width, height);
    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);
        check(window, cx);
    })
    .unwrap();
}

/// 用真实的滚动和点击切换页面，让控件测试不依赖某一组恰好出现在首屏。
pub(crate) fn click_page(window: &mut Window, id: &'static str, cx: &mut App) {
    let top = window
        .try_find("menu-search")
        .unwrap_or_else(|| window.find("menu-search-button"))
        .bounds()
        .bottom();
    let bottom = window.find("docs").bounds().top();
    let row = window.find(id).bounds();
    if row.top() < top + px(8.) || row.bottom() > bottom - px(6.) {
        let middle = (top + bottom) * 0.5;
        window.dispatch_event(
            ScrollEvent {
                position: point(row.center().x, middle),
                delta: ScrollDelta::Pixels(point(px(0.), middle - row.center().y)),
                ..Default::default()
            }
            .to_platform_input(),
            cx,
        );
    }
    window.click(id, cx);
}
