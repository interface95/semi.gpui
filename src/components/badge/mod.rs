//! 徽章可以独立展示，也可以叠放于图标、头像等控件的四个角。

use crate::{SemanticColor, styles::EMPHASIS};
use gpui_kit::base::TestSupportExt as _;
use gpui_kit::component::{ActiveTheme as _, h_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
pub enum BadgePosition {
    TopLeft,
    #[default]
    TopRight,
    BottomLeft,
    BottomRight,
}

#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
pub enum BadgeAppearance {
    #[default]
    Solid,
    Light,
    Inverted,
}

enum Content {
    Dot,
    Count(usize),
    Text(SharedString),
}

/// 18 像素计数或文字徽章，也支持 8 像素的状态圆点。
/// 添加子元素后将徽章叠在其角落，不改变子元素的布局尺寸。
#[derive(IntoElement)]
pub struct SemiBadge {
    id: ElementId,
    content: Content,
    color: SemanticColor,
    position: BadgePosition,
    inset: Pixels,
    appearance: BadgeAppearance,
    max: usize,
    show_zero: bool,
    label: Option<SharedString>,
    children: Vec<AnyElement>,
}

impl SemiBadge {
    fn new(id: impl Into<ElementId>, content: Content) -> Self {
        Self {
            id: id.into(),
            content,
            color: SemanticColor::Primary,
            position: BadgePosition::default(),
            inset: px(0.),
            appearance: BadgeAppearance::default(),
            max: 99,
            show_zero: false,
            label: None,
            children: Vec::new(),
        }
    }

    /// 计数默认隐藏零值，超过 99 显示 `99+`，读屏时仍报告真实数值。
    pub fn count(id: impl Into<ElementId>, count: usize) -> Self {
        Self::new(id, Content::Count(count))
    }

    pub fn text(id: impl Into<ElementId>, text: impl Into<SharedString>) -> Self {
        Self::new(id, Content::Text(text.into()))
    }

    /// 圆点的状态名称由宿主提供，确保信息不只通过颜色传达。
    pub fn dot(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self::new(id, Content::Dot).accessibility_label(label)
    }

    pub fn max(mut self, max: usize) -> Self {
        self.max = max;
        self
    }

    pub fn show_zero(mut self, show: bool) -> Self {
        self.show_zero = show;
        self
    }

    pub fn color(mut self, color: SemanticColor) -> Self {
        self.color = color;
        self
    }

    pub fn appearance(mut self, appearance: BadgeAppearance) -> Self {
        self.appearance = appearance;
        self
    }

    pub fn position(mut self, position: BadgePosition) -> Self {
        self.position = position;
        self
    }

    /// 从角点向内偏移，让圆点贴合圆形头像的轮廓。
    pub fn inset(mut self, inset: Pixels) -> Self {
        self.inset = inset;
        self
    }

    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }
}

impl ParentElement for SemiBadge {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for SemiBadge {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let overlay = !self.children.is_empty();
        let host = h_flex().relative().flex_none().children(self.children);
        let mut label = self.label;
        let text = match self.content {
            Content::Dot => None,
            Content::Count(0) if !self.show_zero => return host,
            Content::Count(count) => {
                let raw = SharedString::from(count.to_string());
                label.get_or_insert_with(|| raw.clone());
                Some(if count > self.max {
                    format!("{}+", self.max).into()
                } else {
                    raw
                })
            }
            Content::Text(text) => Some(text),
        };

        let theme = cx.theme();
        let color = self.color.color(theme);
        let (fill, ink) = match self.appearance {
            BadgeAppearance::Solid if self.color == SemanticColor::Neutral => {
                (theme.muted_foreground, theme.background)
            }
            BadgeAppearance::Solid => (color, self.color.foreground(theme)),
            BadgeAppearance::Light => {
                let fill = if self.color == SemanticColor::Neutral {
                    theme.secondary
                } else {
                    theme.background.blend(color.opacity(0.14))
                };
                (fill, self.color.text(theme))
            }
            BadgeAppearance::Inverted => (theme.background, self.color.text(theme)),
        };
        let badge = h_flex()
            .id(self.id)
            .test_support()
            .role(Role::Label)
            .when_some(label, |badge, label| badge.aria_label(label))
            .flex_none()
            .items_center()
            .justify_center()
            .rounded_full()
            .bg(fill)
            .text_color(ink)
            .when(overlay, |badge| {
                badge.border_1().border_color(theme.background)
            })
            .when(self.appearance == BadgeAppearance::Inverted, |badge| {
                badge.border_1().border_color(ink.opacity(0.4))
            })
            .map(|badge| match text {
                None => badge.size(px(8.)),
                Some(value) => badge
                    .h(px(18.))
                    .min_w(px(18.))
                    .px(px(4.))
                    .font_weight(EMPHASIS)
                    .text_size(px(12.))
                    .line_height(px(16.))
                    .aria_value(value.clone())
                    .child(value),
            });
        if !overlay {
            return host.child(badge);
        }
        // 将零尺寸容器的中心对准角点。任意长度的内容都以该点为中心展开。
        let anchor = div()
            .absolute()
            .size(px(0.))
            .flex()
            .items_center()
            .justify_center();
        let anchor = match self.position {
            BadgePosition::TopLeft => anchor.top(self.inset).left(self.inset),
            BadgePosition::TopRight => anchor.top(self.inset).right(self.inset),
            BadgePosition::BottomLeft => anchor.bottom(self.inset).left(self.inset),
            BadgePosition::BottomRight => anchor.bottom(self.inset).right(self.inset),
        };
        host.child(anchor.child(badge))
    }
}

#[cfg(test)]
mod tests;
