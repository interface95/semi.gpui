//! 使用 Kit 的数字输入状态处理步长、小数精度、输入法和键盘。

use crate::FieldAppearance;
use gpui_kit::base::{Button, NumberInput};
use gpui_kit::component::{
    ActiveTheme as _, Icon, IconName, Sizable, Size, StyleSized as _,
    input::{Input, InputState},
};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

/// 数字步进框。步长及边界由外部 `InputState` 保存，允许页面和表格共享步进规则。
///
/// ```no_run
/// use gpui_kit::{App, AppContext as _, Window, component::input::InputState};
/// use gpui_semi::NumericUpDown;
///
/// fn quantity(window: &mut Window, cx: &mut App) -> NumericUpDown {
///     let state = cx.new(|cx| InputState::new(window, cx)
///         .default_value("4").step(1.).min(1.).max(99.));
///     NumericUpDown::new("quantity", &state).accessibility_label("件数")
/// }
/// ```
#[derive(IntoElement)]
pub struct NumericUpDown {
    id: ElementId,
    state: Entity<InputState>,
    label: SharedString,
    size: Size,
    appearance: FieldAppearance,
    split: bool,
    stepper: bool,
    disabled: bool,
    prefix: Option<AnyElement>,
    suffix: Option<AnyElement>,
}

impl NumericUpDown {
    pub fn new(id: impl Into<ElementId>, state: &Entity<InputState>) -> Self {
        Self {
            id: id.into(),
            state: state.clone(),
            label: "数值".into(),
            size: Size::Medium,
            appearance: FieldAppearance::Filled,
            split: false,
            stepper: true,
            disabled: false,
            prefix: None,
            suffix: None,
        }
    }

    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }

    pub fn appearance(mut self, appearance: FieldAppearance) -> Self {
        self.appearance = appearance;
        self
    }

    /// 将加减按钮放在数值两侧，默认在右侧上下排列。
    pub fn split(mut self, split: bool) -> Self {
        self.split = split;
        self
    }

    /// 隐藏按钮时仍可用上下键调整数值。
    pub fn stepper(mut self, stepper: bool) -> Self {
        self.stepper = stepper;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn prefix(mut self, prefix: impl IntoElement) -> Self {
        self.prefix = Some(prefix.into_any_element());
        self
    }

    pub fn suffix(mut self, suffix: impl IntoElement) -> Self {
        self.suffix = Some(suffix.into_any_element());
        self
    }
}

impl Sizable for NumericUpDown {
    fn with_size(mut self, size: impl Into<Size>) -> Self {
        self.size = size.into();
        self
    }
}

impl RenderOnce for NumericUpDown {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let split = self.split;
        let hover = theme.foreground.opacity(0.07);
        let active = theme.foreground.opacity(0.13);
        let decorate = move |button: Button, increment: bool| {
            let icon = match (split, increment) {
                (true, true) => IconName::Plus,
                (true, false) => IconName::Minus,
                (false, true) => IconName::ChevronUp,
                (false, false) => IconName::ChevronDown,
            };
            button
                .accessibility_label(if increment { "增加" } else { "减少" })
                .flex()
                .items_center()
                .justify_center()
                .w(px(if split { 28. } else { 22. }))
                .when(split, |step| step.h_full())
                .hover(move |step| step.bg(hover))
                .active(move |step| step.bg(active))
                .styles(|styles| styles.disabled(|style| style.opacity(0.4)))
                .child(Icon::new(icon).with_size(px(if split { 14. } else { 11. })))
        };
        let focused = self.state.focus_handle(cx).is_focused(window) && !self.disabled;
        let (fill, border) = match self.appearance {
            FieldAppearance::Filled => (theme.secondary, theme.transparent),
            FieldAppearance::Bordered => (theme.background, theme.input),
            FieldAppearance::Plain => (theme.transparent, theme.transparent),
        };
        let input = Input::new(&self.state)
            .id(self.id)
            .aria_label(self.label.clone())
            .with_size(self.size)
            .disabled(self.disabled)
            .appearance(false)
            .focus_bordered(false)
            .h_full()
            .when(split, |input| input.text_align(TextAlign::Center))
            .when_some(self.prefix, |input, prefix| input.prefix(prefix))
            .when_some(self.suffix, |input, suffix| input.suffix(suffix));
        div()
            .w_full()
            .min_w_0()
            .input_h(self.size)
            .overflow_hidden()
            .rounded(theme.radius)
            .bg(fill)
            .when(self.appearance != FieldAppearance::Plain, |frame| {
                frame
                    .border_1()
                    .border_color(if focused { theme.ring } else { border })
            })
            .when(self.disabled, |frame| frame.opacity(0.5))
            .when(
                !self.disabled && self.appearance == FieldAppearance::Filled,
                |frame| frame.hover(|frame| frame.bg(theme.secondary_hover)),
            )
            .child(
                NumberInput::new(&self.state)
                    .accessibility_label(format!("{}步进", self.label))
                    .size_full()
                    .stepper(self.stepper)
                    .disabled(self.disabled)
                    .when(!split, |number| number.controls_right())
                    .increment_button(move |button| decorate(button, true))
                    .decrement_button(move |button| decorate(button, false))
                    .input(input),
            )
    }
}
