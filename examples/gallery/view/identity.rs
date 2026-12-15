//! 头像、头像组与徽章。切换页面或主题后保留未读数量和展开状态。

use super::{Gallery, demo_group};
use gpui_kit::assets::IconName;
use gpui_kit::component::{
    ActiveTheme as _, Disableable as _, Icon, Sizable as _, button::Button, h_flex, v_flex,
};
use gpui_kit::*;
use gpui_semi::{
    ButtonKind, SemanticColor, SemiButton as _,
    components::{
        avatar::{SemiAvatar, SemiAvatarGroup},
        badge::{BadgeAppearance, BadgePosition, SemiBadge},
    },
};

const MEMBERS: [&str; 6] = ["陆遥", "Ada Liu", "苏", "Sam Wong", "王", "Evan Park"];

pub(super) struct Identity {
    unread: usize,
    expanded: bool,
}

impl Default for Identity {
    fn default() -> Self {
        Self {
            unread: 99,
            expanded: false,
        }
    }
}

fn caption(label: impl Into<SharedString>, cx: &App) -> Div {
    div()
        .text_xs()
        .text_color(cx.theme().muted_foreground)
        .child(label.into())
}

fn sample(content: impl IntoElement, label: impl Into<SharedString>, cx: &App) -> Div {
    v_flex()
        .items_center()
        .flex_none()
        .gap_2()
        .child(content)
        .child(caption(label, cx))
}

impl Gallery {
    pub(super) fn render_avatars(&self, cx: &Context<Self>) -> Div {
        let sizes = h_flex().items_end().gap_3().flex_wrap().children(
            [20usize, 24, 32, 40, 48, 72, 128].map(|size| {
                sample(
                    SemiAvatar::new(("avatar-size", size), "林").size(px(size as f32)),
                    format!("{size}"),
                    cx,
                )
            }),
        );
        let names = h_flex()
            .gap_4()
            .flex_wrap()
            .children(
                ["夏", "Ada Liu", "陆遥", "Sam Wong", "苏"]
                    .into_iter()
                    .enumerate()
                    .map(|(i, name)| SemiAvatar::new(("name", i), name)),
            )
            .child(
                SemiAvatar::new("avatar-icon", "访客").icon(IconName::User, SemanticColor::Neutral),
            )
            .child(
                SemiAvatar::new("avatar-code", "开发团队")
                    .icon(IconName::Code, SemanticColor::Primary),
            )
            .child(
                SemiAvatar::new("avatar-design", "设计团队")
                    .icon(IconName::Palette, SemanticColor::Success),
            );

        let states = h_flex().flex_wrap().gap_6().children(
            [
                ("在线", SemanticColor::Success),
                ("离开", SemanticColor::Warning),
                ("忙碌", SemanticColor::Danger),
                ("离线", SemanticColor::Neutral),
            ]
            .into_iter()
            .enumerate()
            .map(|(i, (label, color))| {
                let avatars = h_flex().gap_3().children([false, true].map(|square| {
                    let index = i * 2 + usize::from(square);
                    SemiBadge::dot(("presence", index), label)
                        .color(color)
                        .position(BadgePosition::BottomRight)
                        .inset(px(if square { 2. } else { 6. }))
                        .child(SemiAvatar::new(("status", index), MEMBERS[i]).square(square))
                }));
                sample(avatars, label, cx)
            }),
        );
        let expanded = self.identity.expanded;
        let members = MEMBERS
            .into_iter()
            .enumerate()
            .map(|(i, name)| SemiAvatar::new(("member", i), name));
        let team = h_flex()
            .gap_5()
            .flex_wrap()
            .child(
                SemiAvatarGroup::new("avatar-team", members)
                    .size(px(40.))
                    .limit(if expanded { MEMBERS.len() } else { 3 }),
            )
            .child(
                Button::new("avatar-expand")
                    .small()
                    .light(ButtonKind::Primary, cx)
                    .label(if expanded {
                        "收起"
                    } else {
                        "查看全部成员"
                    })
                    .aria_expanded(expanded)
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.identity.expanded = !this.identity.expanded;
                        cx.notify();
                    })),
            );

        v_flex()
            .w_full()
            .gap_2()
            .child(demo_group("尺寸 · px", sizes, cx))
            .child(demo_group("姓名缩写与图标", names, cx))
            .child(demo_group("圆形、方形与在线状态", states, cx))
            .child(demo_group("头像组", team, cx))
    }

    pub(super) fn render_badges(&self, cx: &Context<Self>) -> Div {
        let count = self.identity.unread;
        let counter = h_flex()
            .gap_6()
            .flex_wrap()
            .px_2()
            .child(
                SemiBadge::count("badge-live", count)
                    .accessibility_label(format!("{count} 条未读消息"))
                    .color(SemanticColor::Danger)
                    .child(
                        h_flex()
                            .size(px(40.))
                            .justify_center()
                            .rounded(cx.theme().radius_lg)
                            .bg(cx.theme().secondary)
                            .child(Icon::new(IconName::Bell).large()),
                    ),
            )
            .child(div().w(px(88.)).child(format!("未读 {count} 条")))
            .child(
                h_flex()
                    .gap_2()
                    .child(
                        Button::new("badge-remove")
                            .small()
                            .light(ButtonKind::Primary, cx)
                            .icon(IconName::Minus)
                            .accessibility_label("减少一条未读消息")
                            .disabled(count == 0)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.identity.unread = this.identity.unread.saturating_sub(1);
                                cx.notify();
                            })),
                    )
                    .child(
                        Button::new("badge-add")
                            .small()
                            .light(ButtonKind::Primary, cx)
                            .icon(IconName::Plus)
                            .accessibility_label("增加一条未读消息")
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.identity.unread = this.identity.unread.saturating_add(1);
                                cx.notify();
                            })),
                    )
                    .child(
                        Button::new("badge-clear")
                            .small()
                            .light(ButtonKind::Tertiary, cx)
                            .label("全部已读")
                            .disabled(count == 0)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.identity.unread = 0;
                                cx.notify();
                            })),
                    )
                    .child(
                        Button::new("badge-reset")
                            .small()
                            .borderless(ButtonKind::Primary, cx)
                            .label("重置")
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.identity.unread = Identity::default().unread;
                                cx.notify();
                            })),
                    ),
            );
        let limits = h_flex()
            .flex_wrap()
            .gap_6()
            .child(sample(
                SemiBadge::count("badge-zero", 0).show_zero(true),
                "显示零值",
                cx,
            ))
            .children([9usize, 99, 999].map(|max| {
                sample(
                    SemiBadge::count(("badge-limit", max), 1200)
                        .max(max)
                        .color(SemanticColor::Danger),
                    format!("上限 {max}"),
                    cx,
                )
            }))
            .child(sample(
                SemiBadge::text("badge-text", "NEW").color(SemanticColor::Success),
                "文字",
                cx,
            ))
            .child(sample(
                SemiBadge::dot("badge-dot", "未读").color(SemanticColor::Danger),
                "圆点",
                cx,
            ));
        let corners = h_flex().flex_wrap().gap_8().px_2().pt_2().children(
            [
                (BadgePosition::TopLeft, "左上"),
                (BadgePosition::TopRight, "右上"),
                (BadgePosition::BottomLeft, "左下"),
                (BadgePosition::BottomRight, "右下"),
            ]
            .into_iter()
            .enumerate()
            .map(|(i, (position, label))| {
                sample(
                    SemiBadge::count(("badge-corner", i), 8)
                        .color(SemanticColor::Danger)
                        .position(position)
                        .child(SemiAvatar::new(("corner", i), MEMBERS[i]).square(true)),
                    label,
                    cx,
                )
            }),
        );
        let kinds = v_flex().gap_3().children(
            [
                ("实色", BadgeAppearance::Solid),
                ("浅色", BadgeAppearance::Light),
                ("反色", BadgeAppearance::Inverted),
            ]
            .into_iter()
            .enumerate()
            .map(|(row, (label, appearance))| {
                h_flex()
                    .gap_6()
                    .flex_wrap()
                    .child(caption(label, cx).w(px(40.)))
                    .children(
                        [
                            SemanticColor::Primary,
                            SemanticColor::Info,
                            SemanticColor::Neutral,
                            SemanticColor::Success,
                            SemanticColor::Warning,
                            SemanticColor::Danger,
                        ]
                        .into_iter()
                        .enumerate()
                        .map(|(col, color)| {
                            SemiBadge::count(("badge-color", row * 6 + col), 12)
                                .color(color)
                                .appearance(appearance)
                        }),
                    )
            }),
        );

        v_flex()
            .w_full()
            .gap_2()
            .child(demo_group("动态计数", counter, cx))
            .child(demo_group("独立徽章与计数上限", limits, cx))
            .child(demo_group("位置", corners, cx))
            .child(demo_group("主题与语义色", kinds, cx))
    }
}

#[cfg(test)]
#[path = "identity/tests.rs"]
mod tests;
