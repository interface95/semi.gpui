//! 可用于任意内容的受控步进器，不绑定具体数据结构。

use gpui_kit::base::{Button, TestSupportExt as _};
use gpui_kit::component::{
    ActiveTheme as _, Icon, IconName, Sizable, Size, StyleSized as _, h_flex, v_flex,
};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use std::rc::Rc;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SpinDirection {
    Decrease,
    Increase,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum SpinnerPlacement {
    Left,
    #[default]
    Right,
    Split,
}

type SpinHandler = Rc<dyn Fn(&SpinDirection, &mut Window, &mut App)>;

/// 由宿主在 `on_spin` 中更新内容和边界。左右分列模式可用于图片、月份或预设项。
#[derive(IntoElement)]
pub struct ButtonSpinner {
    id: ElementId,
    label: SharedString,
    value: SharedString,
    size: Size,
    placement: SpinnerPlacement,
    visible: bool,
    disabled: bool,
    content: Vec<AnyElement>,
    on_spin: Option<SpinHandler>,
}

impl ButtonSpinner {
    pub fn new(id: impl Into<ElementId>, value: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: "切换内容".into(),
            value: value.into(),
            size: Size::Medium,
            placement: SpinnerPlacement::default(),
            visible: true,
            disabled: false,
            content: Vec::new(),
            on_spin: None,
        }
    }

    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }

    pub fn placement(mut self, placement: SpinnerPlacement) -> Self {
        self.placement = placement;
        self
    }

    pub fn show_buttons(mut self, visible: bool) -> Self {
        self.visible = visible;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn on_spin(
        mut self,
        handler: impl Fn(&SpinDirection, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_spin = Some(Rc::new(handler));
        self
    }
}

impl ParentElement for ButtonSpinner {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.content.extend(elements);
    }
}

impl Sizable for ButtonSpinner {
    fn with_size(mut self, size: impl Into<Size>) -> Self {
        self.size = size.into();
        self
    }
}

impl RenderOnce for ButtonSpinner {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let split = self.placement == SpinnerPlacement::Split;
        let theme = cx.theme();
        let disabled = self.disabled || self.on_spin.is_none();
        let button = |direction| {
            let (id, label, icon) = match direction {
                SpinDirection::Increase => (
                    "spin-up",
                    "下一项",
                    if split {
                        IconName::ChevronRight
                    } else {
                        IconName::ChevronUp
                    },
                ),
                SpinDirection::Decrease => (
                    "spin-down",
                    "上一项",
                    if split {
                        IconName::ChevronLeft
                    } else {
                        IconName::ChevronDown
                    },
                ),
            };
            Button::new(id)
                .accessibility_label(format!("{}，{label}", self.label))
                .disabled(disabled)
                .flex()
                .items_center()
                .justify_center()
                .when(split, |button| button.w_8().h_full())
                .when(!split, |button| button.w_6().flex_1().min_h_0())
                .hover(|button| button.bg(theme.secondary_hover))
                .active(|button| button.bg(theme.secondary_active))
                .focus_visible(|button| button.text_color(theme.primary).bg(theme.secondary_hover))
                .when_some(self.on_spin.clone(), |button, spin| {
                    button.on_click(move |_, window, cx| spin(&direction, window, cx))
                })
                .child(Icon::new(icon).with_size(px(if split { 14. } else { 11. })))
        };
        let up = SpinDirection::Increase;
        let down = SpinDirection::Decrease;
        let stack = || v_flex().h_full().child(button(up)).child(button(down));
        let mut content = h_flex()
            .flex_1()
            .min_w_0()
            .gap_2()
            .justify_center()
            .px_2()
            .text_ellipsis();
        content = if self.content.is_empty() {
            content.child(self.value.clone())
        } else {
            content.children(self.content)
        };
        h_flex()
            .id(self.id)
            .test_support()
            .role(Role::Group)
            .aria_label(self.label.clone())
            .aria_value(self.value)
            .w_full()
            .input_h(self.size)
            .input_text_size(self.size)
            .bg(theme.secondary)
            .rounded(theme.radius)
            .overflow_hidden()
            .when(disabled, |frame| frame.opacity(0.5))
            .when(
                self.visible && self.placement == SpinnerPlacement::Left,
                |frame| frame.child(stack()),
            )
            .when(self.visible && split, |frame| frame.child(button(down)))
            .child(content)
            .when(self.visible && split, |frame| frame.child(button(up)))
            .when(
                self.visible && self.placement == SpinnerPlacement::Right,
                |frame| frame.child(stack()),
            )
    }
}
