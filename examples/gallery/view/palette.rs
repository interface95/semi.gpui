//! 只保存选中的主题键，色板、详情与复制内容都从当帧的主题读取。

use super::{Gallery, demo_group};
use gpui_kit::base::{Radio, RadioGroup};
use gpui_kit::component::{
    ActiveTheme as _, Colorize as _, Icon, IconName, Sizable as _,
    button::{Button, ButtonVariants as _},
    clipboard::Clipboard,
    h_flex, v_flex,
};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

pub(super) struct Palette {
    key: &'static str,
    collapsed: bool,
}

impl Default for Palette {
    fn default() -> Self {
        Self {
            key: "primary.background",
            collapsed: false,
        }
    }
}

#[derive(Clone, Copy)]
struct Swatch {
    key: &'static str,
    color: Hsla,
}

impl Swatch {
    fn new(key: &'static str, color: Hsla) -> Self {
        Self { key, color }
    }

    fn rgb(self) -> String {
        let rgb = self.color.to_rgb();
        let [r, g, b] = [rgb.r, rgb.g, rgb.b].map(|v| (v * 255.).round() as u8);
        if rgb.a < 1. {
            format!("rgba({r}, {g}, {b}, {:.3})", rgb.a)
        } else {
            format!("rgb({r}, {g}, {b})")
        }
    }

    fn item(
        self,
        caption: impl Into<SharedString>,
        selected: bool,
        cx: &Context<Gallery>,
    ) -> Radio {
        let theme = cx.theme();
        let gallery = cx.entity();
        let preview = h_flex()
            .h(px(28.))
            .w_full()
            .px_2()
            .justify_end()
            .rounded(theme.radius)
            .border_1()
            .border_color(theme.border)
            .bg(self.color)
            .when(selected, |preview| {
                preview.child(
                    h_flex()
                        .size(px(18.))
                        .justify_center()
                        .rounded_full()
                        .bg(theme.background)
                        .child(Icon::new(IconName::Check).small().text_color(theme.primary)),
                )
            });
        Radio::new(self.key)
            .checked(selected)
            .accessibility_label(format!("{} {}", self.key, self.color.to_hex()))
            .flex()
            .flex_col()
            .flex_1()
            .min_w_0()
            .items_center()
            .gap_1()
            .p_1()
            .rounded(theme.radius_lg)
            .text_xs()
            .cursor_pointer()
            .when(selected, |item| {
                item.bg(theme.primary.opacity(0.1))
                    .text_color(theme.primary)
            })
            .when(!selected, |item| item.hover(|s| s.bg(theme.secondary)))
            .focus_visible(|s| s.underline().text_color(theme.primary))
            .child(preview)
            .child(caption.into())
            .on_change(move |_, _, _, cx| {
                gallery.update(cx, |this, cx| {
                    this.palette.key = self.key;
                    this.palette.collapsed = false;
                    cx.notify();
                });
            })
    }

    fn details(self, compact: bool, cx: &App) -> Div {
        let theme = cx.theme();
        let copy = |id: &'static str, label: &'static str, value: String| {
            let title = format!("复制{label} {value}");
            // 值变化时也重建复制按钮，避免上一种颜色的完成状态挡住下一次复制。
            h_flex()
                .id(SharedString::from(value.clone()))
                .w_full()
                .gap_2()
                .justify_between()
                .child(div().text_sm().child(value.clone()))
                .child(
                    Clipboard::new(id)
                        .small()
                        .value(value)
                        .tooltip(title.clone())
                        .accessibility_label(title),
                )
        };
        let values = v_flex()
            .min_w_0()
            .gap_1()
            .when(compact, |col| col.flex_1())
            .child(copy("copy-key", "主题键名", self.key.to_owned()))
            .child(copy("copy-hex", "HEX 色值", self.color.to_hex()))
            .child(copy("copy-rgb", "RGB 色值", self.rgb()));
        let preview = div()
            .rounded(theme.radius)
            .border_1()
            .border_color(theme.border)
            .bg(self.color);
        if compact {
            h_flex()
                .p_3()
                .gap_4()
                .rounded(theme.radius_lg)
                .border_1()
                .border_color(theme.border)
                .child(preview.size(px(84.)))
                .child(values)
        } else {
            let content = v_flex().gap_3().child(preview.h(px(132.))).child(values);
            demo_group("颜色详情", content, cx).w(px(272.))
        }
    }
}

impl Gallery {
    pub(super) fn render_palette(&self, window: &Window, cx: &Context<Self>) -> Div {
        let theme = cx.theme();
        let compact =
            window.viewport_size().width < px(if self.menu_expanded { 1100. } else { 900. });
        let semantic = [
            (
                "主要",
                [
                    Swatch::new("primary.background", theme.primary),
                    Swatch::new("primary.hover.background", theme.primary_hover),
                    Swatch::new("primary.active.background", theme.primary_active),
                    Swatch::new("primary.foreground", theme.primary_foreground),
                ],
            ),
            (
                "中性",
                [
                    Swatch::new("secondary.background", theme.secondary),
                    Swatch::new("secondary.hover.background", theme.secondary_hover),
                    Swatch::new("secondary.active.background", theme.secondary_active),
                    Swatch::new("secondary.foreground", theme.secondary_foreground),
                ],
            ),
            (
                "信息",
                [
                    Swatch::new("info.background", theme.info),
                    Swatch::new("info.hover.background", theme.info_hover),
                    Swatch::new("info.active.background", theme.info_active),
                    Swatch::new("info.foreground", theme.info_foreground),
                ],
            ),
            (
                "成功",
                [
                    Swatch::new("success.background", theme.success),
                    Swatch::new("success.hover.background", theme.success_hover),
                    Swatch::new("success.active.background", theme.success_active),
                    Swatch::new("success.foreground", theme.success_foreground),
                ],
            ),
            (
                "警告",
                [
                    Swatch::new("warning.background", theme.warning),
                    Swatch::new("warning.hover.background", theme.warning_hover),
                    Swatch::new("warning.active.background", theme.warning_active),
                    Swatch::new("warning.foreground", theme.warning_foreground),
                ],
            ),
            (
                "危险",
                [
                    Swatch::new("danger.background", theme.danger),
                    Swatch::new("danger.hover.background", theme.danger_hover),
                    Swatch::new("danger.active.background", theme.danger_active),
                    Swatch::new("danger.foreground", theme.danger_foreground),
                ],
            ),
        ];
        let surfaces = [
            ("正文", Swatch::new("foreground", theme.foreground)),
            (
                "次要文字",
                Swatch::new("muted.foreground", theme.muted_foreground),
            ),
            ("链接", Swatch::new("link", theme.link)),
            ("输入框边框", Swatch::new("input.border", theme.input)),
            ("页面背景", Swatch::new("background", theme.background)),
            ("填充", Swatch::new("muted.background", theme.muted)),
            ("浮层", Swatch::new("popover.background", theme.popover)),
            ("边框", Swatch::new("border", theme.border)),
        ];
        let selected = semantic
            .iter()
            .flat_map(|(_, row)| row.iter())
            .chain(surfaces.iter().map(|(_, swatch)| swatch))
            .find(|swatch| swatch.key == self.palette.key)
            .copied()
            .unwrap_or(semantic[0].1[0]);
        let open = !self.palette.collapsed;
        let header = h_flex().justify_between().child("语义色").child(
            Button::new("palette-toggle")
                .ghost()
                .small()
                .icon(if open {
                    IconName::PanelRightClose
                } else {
                    IconName::PanelRightOpen
                })
                .label(if open { "收起详情" } else { "展开详情" })
                .aria_expanded(open)
                .on_click(cx.listener(|this, _, _, cx| {
                    this.palette.collapsed = !this.palette.collapsed;
                    cx.notify();
                })),
        );
        let label = |name: &'static str| div().w(px(48.)).flex_none().child(name);
        let headings = h_flex()
            .gap_2()
            .text_xs()
            .text_color(theme.muted_foreground)
            .child(label(""))
            .children(
                ["默认", "悬停", "按下", "前景"]
                    .map(|text| div().flex_1().text_center().child(text)),
            );
        let matrix = v_flex()
            .gap_1()
            .child(headings)
            .children(semantic.map(|(name, colors)| {
                h_flex()
                    .gap_2()
                    .child(label(name))
                    .children(colors.map(|swatch| {
                        swatch.item(swatch.color.to_hex(), swatch.key == selected.key, cx)
                    }))
            }));
        let neutral = v_flex().gap_1().children(surfaces.chunks(4).map(|row| {
            h_flex().gap_2().children(
                row.iter()
                    .map(|(name, swatch)| swatch.item(*name, swatch.key == selected.key, cx)),
            )
        }));
        let grid = RadioGroup::new("palette-colors")
            .aria_label("主题颜色")
            .flex()
            .flex_col()
            .gap_2()
            .w_full()
            .flex_none()
            .child(demo_group(header, matrix, cx))
            .child(demo_group("文字与界面", neutral, cx));

        // 只滚动色板。浏览下方的颜色时，详情与复制按钮保持可见。
        div()
            .flex()
            .flex_1()
            .min_h_0()
            .w_full()
            .when(compact, |row| row.flex_col())
            .when(!compact, |row| row.items_start())
            .when(open && compact, |row| {
                row.child(
                    div()
                        .px_2()
                        .pr_4()
                        .pt_2()
                        .flex_none()
                        .child(selected.details(true, cx)),
                )
            })
            .child(self.scroll_page(grid).when(!compact, |col| col.h_full()))
            .when(open && !compact, |row| {
                row.child(
                    div()
                        .pr_2()
                        .pt_2()
                        .flex_none()
                        .child(selected.details(false, cx)),
                )
            })
    }
}

#[cfg(test)]
#[path = "palette/tests.rs"]
mod tests;
