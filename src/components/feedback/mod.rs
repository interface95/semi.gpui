//! 语义色提示条与窗口内通知。按钮与显示时长仍由 GPUI Kit 的原生控件管理。

use crate::theme::SemanticColor;
use gpui_kit::component::{
    ActiveTheme as _, Icon, IconName, Sizable as _, StyledExt as _,
    alert::{Alert, AlertVariant},
    h_flex,
    notification::{Notification, NotificationDelivery},
    text::Text,
    v_flex,
};
use gpui_kit::*;

/// 普通、成功、警告与错误提示共用的语义和图标。
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum FeedbackKind {
    #[default]
    Info,
    Success,
    Warning,
    Error,
}

impl FeedbackKind {
    fn appearance(self) -> (SemanticColor, IconName, AlertVariant) {
        match self {
            Self::Info => (SemanticColor::Info, IconName::Info, AlertVariant::Info),
            Self::Success => (
                SemanticColor::Success,
                IconName::CircleCheck,
                AlertVariant::Success,
            ),
            Self::Warning => (
                SemanticColor::Warning,
                IconName::TriangleAlert,
                AlertVariant::Warning,
            ),
            Self::Error => (
                SemanticColor::Danger,
                IconName::CircleX,
                AlertVariant::Error,
            ),
        }
    }

    /// 返回可继续设置标题、关闭回调或横幅样式的原生提示条。
    pub fn alert(self, id: impl Into<ElementId>, message: impl Into<Text>, cx: &App) -> Alert {
        let (color, icon, variant) = self.appearance();
        let accent = color.color(cx.theme());
        Alert::new(id, message)
            .with_variant(variant)
            .icon(Icon::new(icon).text_color(accent))
            .border_0()
            .bg(accent.opacity(0.1))
            .text_color(cx.theme().foreground)
    }

    /// 带状态图标的窗口内通知。调用方可用 `placement` 和 `autohide` 调整行为。
    pub fn notification(
        self,
        title: impl Into<SharedString>,
        message: impl Into<SharedString>,
    ) -> Notification {
        self.card(title.into(), message.into(), false)
    }

    /// 用语义色的边框与浅色背景突出状态。卡片显示期间也会跟随主题切换。
    pub fn light_notification(
        self,
        title: impl Into<SharedString>,
        message: impl Into<SharedString>,
    ) -> Notification {
        self.card(title.into(), message.into(), true)
    }

    fn card(self, title: SharedString, message: SharedString, light: bool) -> Notification {
        let (color, icon, _) = self.appearance();
        Notification::new()
            .delivery(NotificationDelivery::InApp)
            .p_0()
            .border_0()
            .content(move |_, _, cx| {
                let theme = cx.theme();
                let accent = color.color(theme);
                let (background, border) = if light {
                    (theme.background.blend(accent.opacity(0.1)), accent)
                } else {
                    (theme.popover, theme.border)
                };
                // 文本节点显式提供给读屏器，保留 Kit 的提醒语义、悬停暂停和关闭操作。
                let label = |id: &'static str, value: &SharedString| {
                    div()
                        .id(id)
                        .role(Role::Label)
                        .aria_value(value.clone())
                        .child(value.clone())
                };
                h_flex()
                    .items_start()
                    .w_full()
                    .pl_5()
                    .pr_7()
                    .py_4()
                    .gap_3()
                    .bg(background)
                    .border_1()
                    .border_color(border)
                    .rounded(theme.radius_lg)
                    .text_color(theme.foreground)
                    .child(
                        Icon::new(icon.clone())
                            .with_size(px(20.))
                            .text_color(accent),
                    )
                    .child(
                        v_flex()
                            .flex_1()
                            .min_w_0()
                            .gap_1()
                            .child(label("title", &title).font_semibold())
                            .child(label("message", &message).text_sm()),
                    )
                    .into_any_element()
            })
    }
}

#[cfg(test)]
mod tests;
