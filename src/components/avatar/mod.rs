//! 头像复用 GPUI Kit 的首字母配色、图片裁切和失败回退。组合时按人数计算剩余数量。

use crate::{SemanticColor, styles::EMPHASIS};
use gpui_kit::base::{LogicalStyledExt as _, TestSupportExt as _};
use gpui_kit::component::{ActiveTheme as _, Icon, Sizable as _, avatar::Avatar, h_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

/// 默认使用 40 像素的圆形头像。名称同时用于首字母和屏幕阅读器。
/// 如果名称为空，显示装饰性的访客图标，不朗读空白名称。
#[derive(IntoElement)]
pub struct SemiAvatar {
    id: ElementId,
    name: SharedString,
    avatar: Avatar,
    size: Pixels,
    square: bool,
    color: Option<SemanticColor>,
}

impl SemiAvatar {
    pub fn new(id: impl Into<ElementId>, name: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            avatar: Avatar::new(),
            size: px(40.),
            square: false,
            color: None,
        }
    }

    /// 图片加载失败时仍显示姓名缩写或设置的图标。
    pub fn src(mut self, src: impl Into<ImageSource>) -> Self {
        self.avatar = self.avatar.src(src);
        self
    }

    /// 用图标替代首字母，保留完整的无障碍名称。
    pub fn icon(mut self, icon: impl Into<Icon>, color: SemanticColor) -> Self {
        self.avatar = self.avatar.placeholder(icon);
        self.color = Some(color);
        self
    }

    pub fn size(mut self, size: Pixels) -> Self {
        self.size = size;
        self
    }

    pub fn square(mut self, square: bool) -> Self {
        self.square = square;
        self
    }
}

impl RenderOnce for SemiAvatar {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let mut avatar = self.avatar.with_size(self.size).border_0();
        let named = !self.name.trim().is_empty();
        if let Some(color) = self.color {
            avatar = avatar
                .bg(color.color(theme))
                .text_color(color.foreground(theme));
        } else if named {
            avatar = avatar.name(self.name.clone());
        } else {
            avatar = avatar.text_color(theme.muted_foreground);
        }
        div()
            .id(self.id)
            .test_support()
            .when(named, |view| view.role(Role::Image).aria_label(self.name))
            .flex_none()
            .size(self.size)
            .child(avatar.when(self.square, |avatar| avatar.rounded(theme.radius_lg)))
    }
}

/// 重叠排列头像。超出上限的人数以独立的 `+N` 圆形标记展示，不占用成员名额。
#[derive(IntoElement)]
pub struct SemiAvatarGroup {
    id: ElementId,
    members: Vec<SemiAvatar>,
    size: Pixels,
    limit: usize,
}

impl SemiAvatarGroup {
    pub fn new(id: impl Into<ElementId>, members: impl IntoIterator<Item = SemiAvatar>) -> Self {
        Self {
            id: id.into(),
            members: members.into_iter().collect(),
            size: px(40.),
            limit: usize::MAX,
        }
    }

    pub fn limit(mut self, limit: usize) -> Self {
        self.limit = limit;
        self
    }

    /// 组内的头像与人数标记统一使用这个直径。
    pub fn size(mut self, size: Pixels) -> Self {
        self.size = size;
        self
    }
}

impl RenderOnce for SemiAvatarGroup {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let extra = self.members.len().saturating_sub(self.limit);
        let width = self.size;
        let inset = if width <= px(24.) {
            px(1.)
        } else if width >= px(72.) {
            px(3.)
        } else {
            px(2.)
        };
        let inner = width - 2. * inset;
        let item = |i, square| {
            div()
                .flex_none()
                .size(width)
                .when(i > 0, |el| el.ms(-width * 0.3, cx))
                .rounded(if square {
                    theme.radius_lg + inset
                } else {
                    width * 0.5
                })
                .bg(theme.background)
                .p(inset)
        };
        h_flex()
            .id(self.id)
            .test_support()
            .role(Role::Group)
            .flex_none()
            .children(
                self.members
                    .into_iter()
                    .take(self.limit)
                    .enumerate()
                    .map(|(i, avatar)| item(i, avatar.square).child(avatar.size(inner))),
            )
            .when(extra > 0, |row| {
                let count = format!("+{extra}");
                row.child(
                    item(self.limit, false).child(
                        h_flex()
                            .id("avatar-more")
                            .test_support()
                            .role(Role::Label)
                            .aria_value(count.clone())
                            .size_full()
                            .justify_center()
                            .rounded_full()
                            .bg(theme.secondary)
                            .text_color(theme.foreground)
                            .font_weight(EMPHASIS)
                            .text_size((inner * 0.38).min(inner / count.len() as f32))
                            .line_height(inner)
                            .child(count),
                    ),
                )
            })
    }
}

#[cfg(test)]
mod tests;
