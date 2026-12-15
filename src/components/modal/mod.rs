//! 对话框与抽屉共用 Semi 的三档尺寸。焦点、键盘、遮罩和关闭逻辑沿用 GPUI Kit。
//!
//! ```no_run
//! use gpui_kit::{App, ParentElement as _, Window};
//! use gpui_kit::component::{Placement, WindowExt as _};
//! use gpui_semi::{ButtonKind, ModalSize, SemiDialog as _, SemiDrawer as _};
//!
//! fn show_dialog(window: &mut Window, cx: &mut App) {
//!     window.open_dialog(cx, |dialog, _, cx| {
//!         dialog.semi_dialog(ModalSize::Small, cx)
//!             .title("保存项目")
//!             .child("保存当前修改吗？")
//!             .semi_actions("取消", "保存", ButtonKind::Primary)
//!             .on_ok(|_, _, _| true)
//!     });
//! }
//!
//! fn show_drawer(window: &mut Window, cx: &mut App) {
//!     window.open_drawer(Placement::Right, ModalSize::Small, cx, |sheet, _, _| {
//!         sheet.title("项目详情").child("最近更新")
//!     });
//! }
//! ```

use crate::{ButtonAppearance, ButtonKind};
use gpui_kit::component::{
    ActiveTheme as _, Placement, WindowExt as _,
    button::Button,
    dialog::{Cancel, Confirm, Dialog, DialogEntrance, DialogFooter},
    sheet::Sheet,
};
use gpui_kit::*;

/// 对话框用该值作为宽度，抽屉根据弹出方向作为宽度或高度。实际大小受窗口限制。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ModalSize {
    #[default]
    Small,
    Medium,
    Large,
}

impl ModalSize {
    pub fn pixels(self) -> Pixels {
        px(match self {
            Self::Small => 448.,
            Self::Medium => 684.,
            Self::Large => 920.,
        })
    }
}

/// 给 `WindowExt::open_dialog` 中的原生对话框设置 Semi 外观。
pub trait SemiDialog: Sized {
    /// 使用居中弹窗和当前主题的浮层色，保留原有遮罩和焦点策略。
    fn semi_dialog(self, size: ModalSize, cx: &App) -> Self;

    /// 在页脚添加取消和确认按钮。确认与取消分别调用原生 `on_ok` 和 `on_cancel`，
    /// 回调返回 `false` 时对话框保持打开。
    fn semi_actions(
        self,
        cancel: impl Into<SharedString>,
        confirm: impl Into<SharedString>,
        kind: ButtonKind,
    ) -> Self;
}

impl SemiDialog for Dialog {
    fn semi_dialog(self, size: ModalSize, cx: &App) -> Self {
        self.centered()
            .entrance(DialogEntrance::FadeSlide)
            .w(size.pixels())
            .px(px(24.))
            .py(px(20.))
            .rounded(cx.theme().radius_lg)
            .bg(cx.theme().popover)
            .text_color(cx.theme().popover_foreground)
            .border_color(cx.theme().border)
    }

    fn semi_actions(
        self,
        cancel: impl Into<SharedString>,
        confirm: impl Into<SharedString>,
        kind: ButtonKind,
    ) -> Self {
        self.footer(Actions {
            cancel: cancel.into(),
            confirm: confirm.into(),
            kind,
        })
    }
}

#[derive(IntoElement)]
struct Actions {
    cancel: SharedString,
    confirm: SharedString,
    kind: ButtonKind,
}

impl RenderOnce for Actions {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        // 按钮所在弹层处理动作，避免当前焦点在别处或嵌套对话框时关闭错误的窗口。
        let mut button = |id: &'static str,
                          label: SharedString,
                          appearance: ButtonAppearance,
                          kind,
                          action: Box<dyn Action>| {
            let focus = window
                .use_keyed_state(id, cx, |_, cx| cx.focus_handle())
                .read(cx)
                .clone();
            appearance
                .apply(Button::new(id), kind, cx)
                .label(label)
                .track_focus(&focus)
                .on_click(move |_, window, cx| focus.dispatch_action(&*action, window, cx))
        };
        DialogFooter::new()
            .child(button(
                "modal-cancel",
                self.cancel,
                ButtonAppearance::Light,
                ButtonKind::Tertiary,
                Box::new(Cancel),
            ))
            .child(button(
                "modal-confirm",
                self.confirm,
                ButtonAppearance::Solid,
                self.kind,
                Box::new(Confirm { secondary: false }),
            ))
    }
}

/// 在窗口中打开原生 Sheet。可在构造闭包里再设置标题、内容、页脚和遮罩行为。
pub trait SemiDrawer {
    /// 左右抽屉按窗口宽度限制，顶部和底部抽屉为标题栏留出空间。
    /// 持久状态应在调用前创建，构造闭包会在弹层打开期间重复执行。
    fn open_drawer(
        &mut self,
        placement: Placement,
        size: ModalSize,
        cx: &mut App,
        build: impl Fn(Sheet, &mut Window, &mut App) -> Sheet + 'static,
    );
}

impl SemiDrawer for Window {
    fn open_drawer(
        &mut self,
        placement: Placement,
        size: ModalSize,
        cx: &mut App,
        build: impl Fn(Sheet, &mut Window, &mut App) -> Sheet + 'static,
    ) {
        self.open_sheet_at(placement, cx, move |sheet, window, cx| {
            let theme = cx.theme();
            let viewport = window.viewport_size();
            let available = if placement.is_horizontal() {
                viewport.width
            } else {
                viewport.height - theme.sheet.margin_top
            };
            let sheet = sheet
                .size(size.pixels().min((available - px(24.)).max(px(0.))))
                // Sheet 把横向内边距同时应用于外框和内容区，正文实际留白为 24 像素。
                .px(px(12.))
                .bg(theme.popover)
                .text_color(theme.popover_foreground)
                .border_color(theme.border);
            build(sheet, window, cx)
        });
    }
}

#[cfg(test)]
mod tests;
