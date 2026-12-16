//! Semi 风格的选择卡片与分段单选项，保留 GPUI Base 的焦点、键盘和无障碍语义。

use crate::styles::EMPHASIS;
use gpui_kit::base::{Checkbox, Radio};
use gpui_kit::component::{ActiveTheme as _, Icon, IconName, Sizable as _, Size};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    App, BoxShadow, ElementId, InteractiveElement as _, IntoElement, ParentElement, SharedString,
    StatefulInteractiveElement, Styled, div, px,
};

fn focus_outline(cx: &App) -> Vec<BoxShadow> {
    vec![BoxShadow {
        spread_radius: px(2.),
        color: cx.theme().ring,
        offset: Default::default(),
        blur_radius: px(0.),
        inset: false,
    }]
}

/// 受控选择项。每次渲染时传入选中状态，再给返回的控件绑定 `on_change`。
/// 单选项应放在 [`gpui_kit::base::RadioGroup`] 中，由组处理方向键和 Tab 顺序。
pub struct ChoiceItem {
    id: ElementId,
    label: SharedString,
    checked: bool,
    disabled: bool,
    indicator: bool,
}

impl ChoiceItem {
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            checked: false,
            disabled: false,
            indicator: true,
        }
    }

    pub fn checked(mut self, checked: bool) -> Self {
        self.checked = checked;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// 设为 `false` 时使用纯文字卡片，选中状态通过底色和边框呈现。
    pub fn indicator(mut self, visible: bool) -> Self {
        self.indicator = visible;
        self
    }

    /// 带方形勾选标记的复选卡片。
    pub fn checkbox_card(self, cx: &App) -> Checkbox {
        let item = Checkbox::new(self.id.clone())
            .accessibility_label(self.label.clone())
            .checked(self.checked)
            .disabled(self.disabled);
        self.card(item, false, cx)
    }

    /// 传统单选项使用 16 像素外圆和 6 像素圆点。
    pub fn radio(self, cx: &App) -> Radio {
        let theme = cx.theme();
        self.base_radio()
            .group("semi-choice")
            .flex()
            .items_center()
            .gap(theme.spacing_tokens().sm)
            .text_sm()
            .line_height(px(20.))
            .when(self.disabled, |item| {
                item.text_color(theme.muted_foreground)
            })
            .when(!self.disabled, |item| {
                item.cursor_pointer()
                    .rounded(theme.radius)
                    .focus_visible(|s| s.shadow(focus_outline(cx)))
            })
            .child(self.mark(true, cx))
            .child(self.label)
    }

    /// 带圆点标记的单选卡片。
    pub fn radio_card(self, cx: &App) -> Radio {
        let item = self.base_radio();
        self.card(item, true, cx)
    }

    /// 分段按钮中的一个单选项。外层组可用 `theme.secondary` 作底色。
    pub fn segment(self, size: Size, cx: &App) -> Radio {
        let theme = cx.theme();
        let (x, y, font) = match size {
            Size::Small | Size::XSmall => (16., 2., 12.),
            Size::Large => (24., 6., 14.),
            _ => (16., 4., 12.),
        };
        self.base_radio()
            .flex_none()
            .flex()
            .items_center()
            .justify_center()
            .px(px(x))
            .py(px(y))
            .text_size(px(font))
            .line_height(px(18.))
            .rounded(theme.radius)
            .font_weight(EMPHASIS)
            .text_color(theme.muted_foreground)
            .when(self.checked, |item| {
                item.bg(if theme.is_dark() {
                    theme.popover
                } else {
                    theme.background
                })
                .text_color(theme.primary)
            })
            .when(self.disabled, |item| {
                item.text_color(theme.muted_foreground.opacity(0.55))
            })
            .when(!self.disabled, |item| {
                item.cursor_pointer()
                    .focus_visible(|s| s.shadow(focus_outline(cx)))
                    .when(!self.checked, |item| {
                        item.hover(|s| s.bg(theme.secondary_hover))
                    })
            })
            .child(self.label)
    }

    fn base_radio(&self) -> Radio {
        Radio::new(self.id.clone())
            .accessibility_label(self.label.clone())
            .checked(self.checked)
            .disabled(self.disabled)
    }

    fn card<T>(self, item: T, radio: bool, cx: &App) -> T
    where
        T: StatefulInteractiveElement + Styled + ParentElement + IntoElement,
    {
        let theme = cx.theme();
        let spacing = theme.spacing_tokens();
        item.flex_none()
            .group("semi-choice")
            .flex()
            .items_center()
            .gap(spacing.sm)
            .px(spacing.lg)
            .py(spacing.md)
            .rounded(theme.radius)
            .text_sm()
            .line_height(px(20.))
            .border_1()
            .border_color(theme.border)
            .when(self.checked, |item| {
                item.bg(theme.primary.opacity(0.1))
                    .border_color(theme.primary)
            })
            .when(self.disabled, |item| {
                item.text_color(theme.muted_foreground)
                    .when(self.checked, |item| {
                        item.border_color(theme.primary.opacity(0.4))
                    })
            })
            .when(!self.disabled, |item| {
                item.cursor_pointer()
                    .focus_visible(|s| s.shadow(focus_outline(cx)))
                    .when(self.checked, |item| {
                        item.hover(|s| s.border_color(theme.primary_hover))
                            .active(|s| s.border_color(theme.primary_active))
                    })
                    .when(!self.checked, |item| {
                        item.hover(|s| s.bg(theme.secondary))
                            .active(|s| s.bg(theme.secondary_hover))
                    })
            })
            .when(self.indicator, |item| item.child(self.mark(radio, cx)))
            .child(self.label)
    }

    fn mark(&self, radio: bool, cx: &App) -> impl IntoElement + use<> {
        let theme = cx.theme();
        div()
            .id("indicator")
            .size(px(16.))
            .flex_none()
            .flex()
            .items_center()
            .justify_center()
            .border_1()
            .border_color(theme.muted_foreground)
            .rounded(if radio {
                px(8.)
            } else {
                theme.radius.min(px(4.))
            })
            .when(self.disabled, |mark| mark.opacity(0.45))
            .when(!self.disabled, |mark| {
                mark.group_hover("semi-choice", |s| {
                    s.border_color(theme.primary_hover).bg(if self.checked {
                        theme.primary_hover
                    } else {
                        theme.secondary
                    })
                })
                .group_active("semi-choice", |s| {
                    s.border_color(theme.primary_active).bg(if self.checked {
                        theme.primary_active
                    } else {
                        theme.secondary_hover
                    })
                })
            })
            .when(self.checked, |mark| {
                mark.bg(theme.primary)
                    .border_color(theme.primary)
                    .when(radio, |mark| {
                        mark.child(
                            div()
                                .size(px(6.))
                                .rounded(px(3.))
                                .bg(theme.primary_foreground),
                        )
                    })
                    .when(!radio, |mark| {
                        mark.child(
                            Icon::new(IconName::Check)
                                .with_size(px(14.))
                                .text_color(theme.primary_foreground),
                        )
                    })
            })
    }
}

#[cfg(test)]
mod tests;
