//! 使用当前主题的标签，支持前置图标、关闭和多选。

use crate::SemanticColor;
use gpui_kit::base::{Button, Checkbox};
use gpui_kit::component::{ActiveTheme as _, Icon, IconName, Sizable as _, Theme, tag::Tag};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

#[cfg(test)]
mod tests;

/// Semi 标签的三种外观。Ghost 使用透明底色和语义色描边。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TagAppearance {
    #[default]
    Light,
    Solid,
    Ghost,
}

impl TagAppearance {
    fn colors(self, color: SemanticColor, theme: &Theme) -> (Hsla, Hsla, Hsla) {
        let neutral = color == SemanticColor::Neutral;
        let base = color.color(theme);
        let ink = color.text(theme);
        match self {
            Self::Light => (
                if neutral { base } else { base.opacity(0.12) },
                ink,
                theme.transparent,
            ),
            Self::Solid if neutral => (theme.muted_foreground, theme.background, theme.transparent),
            Self::Solid => (base, color.foreground(theme), theme.transparent),
            Self::Ghost => (
                theme.transparent,
                ink,
                if neutral {
                    theme.input
                } else {
                    base.opacity(0.6)
                },
            ),
        }
    }
}

/// 默认显示 20 像素高的浅色标签，可直接用作元素。
/// 需要交互时，选择 [`Self::closable`] 或 [`Self::selectable`]，由宿主保存状态。
#[derive(IntoElement)]
pub struct SemiTag {
    label: SharedString,
    color: SemanticColor,
    appearance: TagAppearance,
    large: bool,
    circle: bool,
    icon: Option<Icon>,
}

impl SemiTag {
    pub fn new(label: impl Into<SharedString>) -> Self {
        Self {
            label: label.into(),
            color: SemanticColor::Neutral,
            appearance: TagAppearance::Light,
            large: false,
            circle: false,
            icon: None,
        }
    }

    pub fn color(mut self, color: SemanticColor) -> Self {
        self.color = color;
        self
    }

    pub fn appearance(mut self, appearance: TagAppearance) -> Self {
        self.appearance = appearance;
        self
    }

    /// 使用 24 像素高度。
    pub fn large(mut self) -> Self {
        self.large = true;
        self
    }

    /// 将两端设为半圆形。
    pub fn circle(mut self) -> Self {
        self.circle = true;
        self
    }

    pub fn icon(mut self, icon: impl Into<Icon>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    /// 只有关闭按钮触发回调，点击文字不会移除标签。
    pub fn closable(
        self,
        id: impl Into<ElementId>,
        on_close: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
        cx: &App,
    ) -> Tag {
        let (_, ink, _) = self.appearance.colors(self.color, cx.theme());
        let close = Button::new(id)
            .accessibility_label(format!("移除 {}", self.label))
            .size(px(if self.large { 18. } else { 16. }))
            .rounded(cx.theme().radius)
            .cursor_pointer()
            .hover(|s| s.bg(ink.opacity(0.15)))
            .active(|s| s.bg(ink.opacity(0.24)))
            .focus_visible(|s| s.border_1().border_color(ink))
            .child(Icon::new(IconName::Close).with_size(px(12.)))
            .on_click(on_close);
        self.tag(cx).pr(px(3.)).child(close)
    }

    /// 返回可用空格键切换的复选项。选中时显示实色，未选中时显示浅色或指定的描边。
    pub fn selectable(mut self, id: impl Into<ElementId>, checked: bool, cx: &App) -> Checkbox {
        self.appearance = match (checked, self.appearance) {
            (true, _) => TagAppearance::Solid,
            (false, TagAppearance::Ghost) => TagAppearance::Ghost,
            (false, _) => TagAppearance::Light,
        };
        Checkbox::new(id)
            .accessibility_label(self.label.clone())
            .checked(checked)
            .flex_none()
            .cursor_pointer()
            .hover(|s| s.opacity(0.8))
            .focus_visible(|s| s.underline())
            .child(self.tag(cx))
    }

    fn tag(self, cx: &App) -> Tag {
        let (fill, ink, border) = self.appearance.colors(self.color, cx.theme());
        let height = if self.large { 24. } else { 20. };
        let font = if self.large { 14. } else { 12. };
        Tag::custom(fill, ink, border)
            .rounded(cx.theme().radius)
            .when(self.circle, |tag| tag.rounded_full())
            .flex_none()
            .h(px(height))
            .py_0()
            .px(px(if self.circle { 9. } else { 7. }))
            .gap_1()
            .text_size(px(font))
            .when_some(self.icon, |tag, icon| tag.child(icon.with_size(px(font))))
            .child(self.label)
    }
}

impl RenderOnce for SemiTag {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        self.tag(cx)
    }
}
