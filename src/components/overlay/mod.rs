//! 按钮触发的气泡、文字提示和下拉菜单。弹层定位、焦点及自动关闭由 Kit 管理。
//!
//! ```no_run
//! use gpui_kit::{App, IntoElement, ParentElement as _, component::button::Button};
//! use gpui_semi::{PopupPlacement, SemiOverlay as _};
//!
//! fn details(cx: &App) -> impl IntoElement {
//!     Button::new("details").label("详情")
//!         .semi_popover("details-panel", PopupPlacement::BelowStart, cx)
//!         .child("更改会在下次启动时生效。")
//! }
//! ```

use gpui_kit::component::{
    ActiveTheme as _, Placement,
    button::Button,
    menu::{DropdownMenu as _, PopupMenu},
    popover::Popover,
};
use gpui_kit::{
    Anchor, App, Context, ElementId, IntoElement, SharedString, Styled as _, Window, px,
};
use std::time::Duration;

/// 相对触发按钮的位置。Start 与 End 根据当前文字方向自动镜像。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PopupPlacement {
    AboveStart,
    Above,
    AboveEnd,
    Before,
    After,
    BelowStart,
    #[default]
    Below,
    BelowEnd,
}

impl PopupPlacement {
    /// GPUI 的 Anchor 表示弹层自身的对齐点。
    pub fn anchor(self) -> Anchor {
        match self {
            Self::AboveStart => Anchor::BottomLeft,
            Self::Above => Anchor::BottomCenter,
            Self::AboveEnd => Anchor::BottomRight,
            Self::Before => Anchor::RightCenter,
            Self::After => Anchor::LeftCenter,
            Self::BelowStart => Anchor::TopLeft,
            Self::Below => Anchor::TopCenter,
            Self::BelowEnd => Anchor::TopRight,
        }
    }
}

/// 给已经设置外观和文字的 Kit 按钮添加弹层，保留原生键盘操作。
pub trait SemiOverlay: Sized {
    /// 带箭头的气泡。可继续调用 `content`、`arrow` 或 `on_open_change`。
    fn semi_popover(self, id: impl Into<ElementId>, position: PopupPlacement, cx: &App) -> Popover;

    /// 无箭头的浮出面板，与气泡共用定位、焦点和点击外部关闭行为。
    fn semi_flyout(self, id: impl Into<ElementId>, position: PopupPlacement, cx: &App) -> Popover {
        self.semi_popover(id, position, cx).arrow(false).p_2()
    }

    /// 默认停留 300 毫秒后显示，可用 `tooltip_show_delay` 覆盖。
    fn semi_tooltip(self, text: impl Into<SharedString>, position: Placement) -> Self;

    /// 带下拉标记的菜单。菜单在每次打开时构建，适合读取最新选中状态。
    fn semi_dropdown(
        self,
        position: PopupPlacement,
        build: impl Fn(PopupMenu, &mut Window, &mut Context<PopupMenu>) -> PopupMenu + 'static,
    ) -> impl IntoElement;
}

impl SemiOverlay for Button {
    fn semi_popover(self, id: impl Into<ElementId>, position: PopupPlacement, cx: &App) -> Popover {
        let theme = cx.theme();
        Popover::new(id)
            .trigger(self)
            .anchor(position.anchor())
            .offset(px(6.))
            .arrow(true)
            .bg(theme.popover)
            .text_color(theme.popover_foreground)
            .rounded(theme.radius_lg)
            .p_4()
    }

    fn semi_tooltip(self, text: impl Into<SharedString>, position: Placement) -> Self {
        self.tooltip(text)
            .tooltip_placement(position)
            .tooltip_show_delay(Duration::from_millis(300))
    }

    fn semi_dropdown(
        self,
        position: PopupPlacement,
        build: impl Fn(PopupMenu, &mut Window, &mut Context<PopupMenu>) -> PopupMenu + 'static,
    ) -> impl IntoElement {
        self.dropdown_caret(true).dropdown_menu_with_anchor(
            position.anchor(),
            move |menu, window, cx| {
                let height = px(320.).min(window.viewport_size().height * 0.75);
                build(
                    menu.min_w(px(176.)).max_h(height).scrollable(true),
                    window,
                    cx,
                )
            },
        )
    }
}

#[cfg(test)]
mod tests;
