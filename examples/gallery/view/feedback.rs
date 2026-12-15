//! 提示与通知的示例状态由当前窗口持有。

use super::{Gallery, demo_group, navigation::search_shortcut};
use gpui_kit::base::RadioGroup;
use gpui_kit::component::{Sizable as _, WindowExt as _, button::Button, h_flex, kbd::Kbd, v_flex};
use gpui_kit::*;
use gpui_semi::{
    ButtonAppearance, ButtonKind, ChoiceItem, ToggleSwitch, components::feedback::FeedbackKind,
};

const POSITIONS: [(Anchor, &str); 6] = [
    (Anchor::TopLeft, "左上"),
    (Anchor::TopCenter, "顶部居中"),
    (Anchor::TopRight, "右上"),
    (Anchor::BottomLeft, "左下"),
    (Anchor::BottomCenter, "底部居中"),
    (Anchor::BottomRight, "右下"),
];

pub(super) struct Feedback {
    closed: bool,
    restored: bool,
    position: Anchor,
    autohide: bool,
    next_slot: usize,
}

impl Default for Feedback {
    fn default() -> Self {
        Self {
            closed: false,
            restored: false,
            position: Anchor::TopRight,
            autohide: true,
            next_slot: 0,
        }
    }
}

impl Gallery {
    pub(super) fn render_alerts(&self, cx: &Context<Self>) -> Div {
        let types = v_flex().gap_3().children(
            [
                FeedbackKind::Info.alert("alert-news", "有 3 条新的评论等待处理。", cx),
                FeedbackKind::Success.alert("alert-success", "配置已保存并生效。", cx),
                FeedbackKind::Warning.alert("alert-warning", "磁盘剩余空间不足 10%。", cx),
                FeedbackKind::Error.alert("alert-error", "连接服务器失败，请稍后重试。", cx),
            ]
            .map(|alert| alert.small().banner()),
        );

        let detail = if self.feedback.closed {
            ButtonAppearance::Light
                .apply(Button::new("alert-restore"), ButtonKind::Primary, cx)
                .label("重新显示提示")
                .on_click(cx.listener(|this, _, _, cx| {
                    this.feedback.closed = false;
                    cx.notify();
                }))
                .into_any_element()
        } else {
            FeedbackKind::Info
                .alert(
                    "alert-info",
                    format!(
                        "按 {} 即可搜索控件，收起侧栏后也能使用。",
                        Kbd::format(&search_shortcut(cx))
                    ),
                    cx,
                )
                .title("快速定位控件")
                .on_close(cx.listener(|this, _, _, cx| {
                    this.feedback.closed = true;
                    cx.notify();
                }))
                .into_any_element()
        };

        let (kind, text, id, action) = if self.feedback.restored {
            (
                FeedbackKind::Success,
                "「设计规范」已恢复到收藏夹。",
                "alert-remove",
                "移除收藏",
            )
        } else {
            (
                FeedbackKind::Warning,
                "「设计规范」已从收藏夹移除。",
                "alert-undo",
                "撤销",
            )
        };
        let undo = h_flex()
            .gap_3()
            .items_center()
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .child(kind.alert("alert-action", text, cx)),
            )
            .child(
                ButtonAppearance::Light
                    .apply(Button::new(id), ButtonKind::Primary, cx)
                    .label(action)
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.feedback.restored = !this.feedback.restored;
                        cx.notify();
                    })),
            );

        v_flex()
            .w_full()
            .gap_2()
            .child(demo_group("横幅提示", types, cx))
            .child(demo_group("标题与关闭", detail, cx))
            .child(demo_group("可撤销操作", undo, cx))
    }

    pub(super) fn render_notifications(&self, cx: &Context<Self>) -> Div {
        let positions = RadioGroup::new("notify-positions")
            .aria_label("通知位置")
            .axis(Axis::Horizontal)
            .flex()
            .flex_wrap()
            .gap_2()
            .w(px(412.))
            .max_w_full()
            .children(
                POSITIONS
                    .into_iter()
                    .enumerate()
                    .map(|(i, (anchor, label))| {
                        let gallery = cx.entity();
                        ChoiceItem::new(("notify-position", i), label)
                            .checked(self.feedback.position == anchor)
                            .indicator(false)
                            .radio_card(cx)
                            .w(px(132.))
                            .justify_center()
                            .set_position(i + 1, POSITIONS.len())
                            .on_change(move |_, _, _, cx| {
                                gallery.update(cx, |this, cx| {
                                    this.feedback.position = anchor;
                                    cx.notify();
                                })
                            })
                    }),
            );
        let options = h_flex()
            .flex_wrap()
            .items_center()
            .gap_6()
            .child(
                ToggleSwitch::new("notify-autohide")
                    .label("5 秒后自动关闭")
                    .checked(self.feedback.autohide)
                    .on_change(cx.listener(|this, checked: &bool, _, cx| {
                        this.feedback.autohide = *checked;
                        cx.notify();
                    })),
            )
            .child(
                ButtonAppearance::Light
                    .apply(Button::new("notify-clear"), ButtonKind::Tertiary, cx)
                    .label("清除通知")
                    .on_click(|_, window, cx| window.remove_notification::<Feedback>(cx)),
            );
        let controls = v_flex().gap_4().child(positions).child(options);
        v_flex()
            .w_full()
            .gap_2()
            .child(demo_group("弹出位置与停留时间", controls, cx))
            .child(demo_group(
                "常规通知",
                self.notification_buttons(false, cx),
                cx,
            ))
            .child(demo_group(
                "浅色通知 Light",
                self.notification_buttons(true, cx),
                cx,
            ))
    }

    fn notification_buttons(&self, light: bool, cx: &Context<Self>) -> Div {
        let appearance = if light {
            ButtonAppearance::Solid
        } else {
            ButtonAppearance::Light
        };
        let cases = [
            (
                FeedbackKind::Info,
                ButtonKind::Primary,
                "info",
                "普通通知",
                "新消息",
                "有 3 条新的评论等待处理。",
            ),
            (
                FeedbackKind::Success,
                ButtonKind::Success,
                "success",
                "成功通知",
                "保存成功",
                "修改已保存并同步。",
            ),
            (
                FeedbackKind::Warning,
                ButtonKind::Warning,
                "warning",
                "警告通知",
                "空间不足",
                "请清理不再使用的文件。",
            ),
            (
                FeedbackKind::Error,
                ButtonKind::Danger,
                "error",
                "失败通知",
                "保存失败",
                "请检查网络后重试。",
            ),
        ];
        h_flex().flex_wrap().gap_3().children(cases.map(
            |(kind, color, key, label, title, message)| {
                let id = if light {
                    format!("notify-light-{key}")
                } else {
                    format!("notify-{key}")
                };
                appearance
                    .apply(Button::new(SharedString::from(id)), color, cx)
                    .label(label)
                    .accessibility_label(format!(
                        "{} · {label}",
                        if light { "浅色" } else { "常规" }
                    ))
                    .on_click(cx.listener(move |this, _, window, cx| {
                        let state = &mut this.feedback;
                        let note = if light {
                            kind.light_notification(title, message)
                        } else {
                            kind.notification(title, message)
                        };
                        // 轮换三个示例位置，保持窗口中其他来源的通知及其设置不变。
                        window.push_notification(
                            note.id1::<Feedback>(("demo", state.next_slot))
                                .placement(state.position)
                                .autohide(state.autohide),
                            cx,
                        );
                        state.next_slot = (state.next_slot + 1) % 3;
                    }))
            },
        ))
    }
}

#[cfg(test)]
#[path = "feedback/tests.rs"]
mod tests;
