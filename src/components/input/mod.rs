//! Semi 的填充式输入外观。

use crate::theme::ControlColors;
use gpui_kit::component::ActiveTheme as _;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

/// 把输入类控件（`Input`、`Textarea`、`Select`）包成 Semi 的填充式外观：
/// 浅灰底、无边框，悬停时加深，聚焦时出现主色描边。
///
/// 组件库的输入框在亮色下固定用页面背景色做底，主题配置改不了，
/// 所以这里清掉控件自己的底色和描边，由外层容器来画。
#[derive(IntoElement)]
pub struct Filled<E: Styled + IntoElement + 'static> {
    control: E,
    disabled: bool,
    background: Option<Hsla>,
}

impl<E: Styled + IntoElement + 'static> Filled<E> {
    /// 包住一个输入类控件。
    pub fn new(control: E) -> Self {
        Self {
            control,
            disabled: false,
            background: None,
        }
    }

    /// 面板与控件底色相近时可指定常态背景，悬停仍使用当前主题的颜色。
    pub fn background(mut self, color: Hsla) -> Self {
        self.background = Some(color);
        self
    }

    /// 禁用后不再响应悬停。控件自身的禁用状态仍要在控件上单独设置。
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

impl<E: Styled + IntoElement + 'static> RenderOnce for Filled<E> {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let colors = ControlColors::filled(theme);
        let transparent = theme.transparent;

        div()
            .w_full()
            .rounded(theme.radius)
            // 组件库聚焦时会在描边外侧再画一圈光晕，Semi 没有，裁掉它。
            .overflow_hidden()
            .bg(self.background.unwrap_or(colors.background))
            .when(!self.disabled, |this| {
                this.hover(|style| style.bg(colors.hover))
            })
            // 只清掉常态的底色和描边；聚焦时控件仍会把描边换成主色。
            .child(self.control.bg(transparent).border_color(transparent))
    }
}
