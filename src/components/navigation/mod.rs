//! 侧栏导航项。页面路由、分组和搜索由宿主维护。

use gpui_kit::component::{
    ActiveTheme as _, Icon, Placement, Selectable as _, Sizable as _,
    button::{Button, ButtonCustomVariant, ButtonVariants as _},
    h_flex,
};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use crate::styles::EMPHASIS;

/// 展开时显示图标、标题和可选的辅助文字，折叠时保留图标和完整提示。
/// 通过 [`Self::into_button`] 继续使用 GPUI Kit 的事件、尺寸和焦点 API。
#[derive(IntoElement)]
pub struct NavigationItem {
    id: ElementId,
    icon: Icon,
    label: SharedString,
    suffix: Option<SharedString>,
    selected: bool,
    collapsed: bool,
    show_icon: bool,
}

impl NavigationItem {
    pub fn new(
        id: impl Into<ElementId>,
        icon: impl Into<Icon>,
        label: impl Into<SharedString>,
    ) -> Self {
        Self {
            id: id.into(),
            icon: icon.into(),
            label: label.into(),
            suffix: None,
            selected: false,
            collapsed: false,
            show_icon: true,
        }
    }

    /// 辅助文字也会出现在窄栏提示和无障碍名称里。
    pub fn suffix(mut self, suffix: impl Into<SharedString>) -> Self {
        self.suffix = Some(suffix.into());
        self
    }

    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    pub fn collapsed(mut self, collapsed: bool) -> Self {
        self.collapsed = collapsed;
        self
    }

    /// 控制展开时是否显示前置图标。窄栏始终保留图标和完整的标题提示。
    pub fn show_icon(mut self, show: bool) -> Self {
        self.show_icon = show;
        self
    }

    /// 从渲染时的主题取色。选中项保持选中色，鼠标移入时不再覆盖。
    pub fn into_button(self, cx: &App) -> Button {
        let theme = cx.theme();
        let spacing = theme.spacing_tokens();
        let title = match &self.suffix {
            Some(suffix) => format!("{} {suffix}", self.label).into(),
            None => self.label.clone(),
        };
        let secondary = if self.selected {
            theme.sidebar_primary_foreground
        } else {
            theme.muted_foreground
        };
        let button = Button::new(self.id)
            .custom(
                ButtonCustomVariant::new(cx)
                    .foreground(theme.sidebar_foreground)
                    .hover_foreground(theme.sidebar_accent_foreground)
                    .hover(theme.sidebar_accent)
                    .active(theme.button_active),
            )
            .rounded(theme.radius_lg)
            .selected(self.selected)
            .aria_selected(self.selected)
            .when(self.selected, |button| {
                button.bg(theme.tokens.sidebar_primary.background)
            });
        let icon = self.icon.text_color(secondary);
        if self.collapsed {
            return button
                .px_0()
                .child(icon.with_size(px(18.)))
                .tooltip(title)
                .tooltip_placement(Placement::Right);
        }

        button
            .w_full()
            .px(spacing.sm)
            .accessibility_label(title)
            .child(
                h_flex()
                    .w_full()
                    .gap(spacing.sm)
                    .when(self.show_icon, |row| row.child(icon.with_size(px(16.))))
                    .child(
                        div()
                            .when(self.suffix.is_some(), |label| label.flex_none())
                            .when(self.suffix.is_none(), |label| label.flex_1().min_w_0())
                            .text_ellipsis()
                            .when(self.selected, |label| {
                                label
                                    .font_weight(EMPHASIS)
                                    .text_color(theme.sidebar_primary_foreground)
                            })
                            .child(self.label),
                    )
                    .when_some(self.suffix, |row, suffix| {
                        row.child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .text_right()
                                .text_xs()
                                .text_ellipsis()
                                .text_color(secondary)
                                .child(suffix),
                        )
                    }),
            )
    }
}

impl RenderOnce for NavigationItem {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        self.into_button(cx)
    }
}
