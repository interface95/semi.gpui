//! 输入框、多行文本和组合框的共用外观。

use crate::theme::ControlColors;
use gpui_kit::component::ActiveTheme as _;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

/// 输入类控件的常态外观。聚焦时由内部控件绘制焦点提示。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FieldAppearance {
    /// 填充底色，鼠标悬停时加深。
    #[default]
    Filled,
    /// 显示主题描边，适合与输入框底色接近的容器。
    Bordered,
    /// 常态和悬停时保持透明。
    Plain,
}

/// 原有填充式输入框接口。等同于默认外观的 [`Field`]。
pub type Filled<E> = Field<E>;

/// 为 GPUI Kit 的 Input、Textarea 或 Select 统一外观，保留原控件的编辑和焦点处理。
#[derive(IntoElement)]
pub struct Field<E: Styled + IntoElement + 'static> {
    control: E,
    appearance: FieldAppearance,
    disabled: bool,
    background: Option<Hsla>,
}

impl<E: Styled + IntoElement + 'static> Field<E> {
    /// 包住一个输入类控件。
    pub fn new(control: E) -> Self {
        Self {
            control,
            appearance: FieldAppearance::Filled,
            disabled: false,
            background: None,
        }
    }

    /// 设置输入类控件的外观。
    pub fn appearance(mut self, appearance: FieldAppearance) -> Self {
        self.appearance = appearance;
        self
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

impl<E: Styled + IntoElement + 'static> RenderOnce for Field<E> {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let colors = ControlColors::filled(theme);
        let (background, border) = match self.appearance {
            FieldAppearance::Filled => (colors.background, theme.transparent),
            FieldAppearance::Bordered => (theme.background, theme.input),
            FieldAppearance::Plain => (theme.transparent, theme.transparent),
        };

        div()
            .w_full()
            .rounded(theme.radius)
            // 组件库聚焦时会在描边外侧再画一圈光晕，Semi 没有，裁掉它。
            .overflow_hidden()
            .bg(self.background.unwrap_or(background))
            .when(
                !self.disabled && self.appearance == FieldAppearance::Filled,
                |this| this.hover(|style| style.bg(colors.hover)),
            )
            // 边框交给内部控件绘制，聚焦时仍能换成主色。
            .child(self.control.bg(theme.transparent).border_color(border))
    }
}
