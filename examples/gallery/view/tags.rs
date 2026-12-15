//! 各组可选择和可关闭的标签独立保存状态。

use super::{Gallery, demo_group};
use gpui_kit::base::CheckboxState;
use gpui_kit::component::{
    ActiveTheme as _, Disableable as _, IconName, Sizable as _, button::Button, h_flex, v_flex,
};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use gpui_semi::{
    ButtonKind, SemanticColor, SemiButton as _,
    components::tag::{SemiTag, TagAppearance},
};

const COLORS: [(&str, SemanticColor); 6] = [
    ("默认", SemanticColor::Neutral),
    ("主要", SemanticColor::Primary),
    ("信息", SemanticColor::Info),
    ("成功", SemanticColor::Success),
    ("警告", SemanticColor::Warning),
    ("危险", SemanticColor::Danger),
];
const TOPICS: [&str; 4] = ["设计", "开发", "测试", "文档"];
const LABELS: [&str; 6] = ["Rust", "GPUI", "Semi", "macOS", "Linux", "Windows"];
const LIMIT: usize = 3;

pub(super) struct Tags {
    selected: [bool; TOPICS.len()],
    removed: [bool; LABELS.len()],
    expanded: bool,
}

impl Default for Tags {
    fn default() -> Self {
        Self {
            selected: [true, false, true, false],
            removed: [false; LABELS.len()],
            expanded: false,
        }
    }
}

fn row() -> Div {
    h_flex().w_full().items_center().flex_wrap().gap_3()
}

fn variants(cx: &App) -> Div {
    let styles = [
        ("浅色 Light", TagAppearance::Light),
        ("实色 Solid", TagAppearance::Solid),
        ("描边 Ghost", TagAppearance::Ghost),
    ];
    v_flex().gap_3().children(styles.map(|(label, appearance)| {
        row()
            .child(
                div()
                    .flex_none()
                    .w(px(88.))
                    .text_color(cx.theme().muted_foreground)
                    .child(label),
            )
            .children(
                COLORS.map(|(text, color)| SemiTag::new(text).color(color).appearance(appearance)),
            )
    }))
}

fn sizes() -> Div {
    row()
        .child(SemiTag::new("小尺寸").color(SemanticColor::Info))
        .child(SemiTag::new("大尺寸").color(SemanticColor::Info).large())
        .child(
            SemiTag::new("圆角标签")
                .color(SemanticColor::Warning)
                .circle(),
        )
        .child(
            SemiTag::new("已完成")
                .color(SemanticColor::Success)
                .icon(IconName::Check)
                .large()
                .circle(),
        )
        .child(
            SemiTag::new("GitHub")
                .appearance(TagAppearance::Ghost)
                .icon(IconName::Github)
                .large()
                .circle(),
        )
}

impl Gallery {
    pub(super) fn render_tags(&self, cx: &Context<Self>) -> Div {
        let filters = row().children(TOPICS.into_iter().enumerate().map(|(i, text)| {
            let gallery = cx.entity();
            SemiTag::new(text)
                .large()
                .color(SemanticColor::Primary)
                .selectable(("tag-filter", i), self.tags.selected[i], cx)
                .on_change(move |state, _, _, cx| {
                    gallery.update(cx, |this, cx| {
                        this.tags.selected[i] = state == CheckboxState::Checked;
                        cx.notify();
                    })
                })
        }));
        v_flex()
            .w_full()
            .gap_2()
            .child(demo_group("语义色与样式", variants(cx), cx))
            .child(demo_group("尺寸、形状与图标", sizes(), cx))
            .child(demo_group("多选标签 · 关注主题", filters, cx))
            .child(demo_group("关闭与折叠 · 标签组", self.tag_group(cx), cx))
    }

    fn tag_group(&self, cx: &Context<Self>) -> Div {
        let remaining = self
            .tags
            .removed
            .iter()
            .filter(|removed| !**removed)
            .count();
        let expanded = self.tags.expanded;
        let limit = if expanded { LABELS.len() } else { LIMIT };
        let tags = LABELS
            .into_iter()
            .enumerate()
            .filter(|(i, _)| !self.tags.removed[*i])
            .take(limit)
            .map(|(i, text)| {
                SemiTag::new(text)
                    .color(SemanticColor::Primary)
                    .large()
                    .closable(
                        ("tag-close", i),
                        cx.listener(move |this, _, _, cx| {
                            this.tags.removed[i] = true;
                            cx.notify();
                        }),
                        cx,
                    )
            });
        row()
            .children(tags)
            .when(remaining > LIMIT, |row| {
                let label = if expanded {
                    "收起".to_string()
                } else {
                    format!("+{}", remaining - LIMIT)
                };
                row.child(
                    Button::new("tag-expand")
                        .small()
                        .light(ButtonKind::Tertiary, cx)
                        .label(label)
                        .aria_expanded(expanded)
                        .accessibility_label(if expanded {
                            "收起标签"
                        } else {
                            "展开剩余标签"
                        })
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.tags.expanded = !this.tags.expanded;
                            cx.notify();
                        })),
                )
            })
            .when(remaining == 0, |row| {
                row.child(
                    div()
                        .text_color(cx.theme().muted_foreground)
                        .child("暂无标签"),
                )
            })
            .child(
                Button::new("tag-restore")
                    .small()
                    .borderless(ButtonKind::Primary, cx)
                    .label("恢复全部")
                    .disabled(remaining == LABELS.len())
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.tags.removed.fill(false);
                        this.tags.expanded = false;
                        cx.notify();
                    })),
            )
    }
}

#[cfg(test)]
#[path = "tags/tests.rs"]
mod tests;
