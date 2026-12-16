//! 与触发器关联的轻量弹层。展示页只保存已提交的选择。

use super::{Gallery, demo_group};
use gpui_kit::assets::IconName;
use gpui_kit::component::{
    ActiveTheme as _, Placement, Sizable as _, StyledExt as _,
    button::{Button, ButtonVariants as _},
    h_flex,
    menu::PopupMenuItem,
    v_flex,
};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use gpui_semi::{
    ButtonKind, PopupPlacement, SemiAvatar, SemiButton as _, SemiOverlay as _, ToggleSwitch,
};
use std::time::Duration;

#[cfg(test)]
#[path = "overlays/tests.rs"]
mod tests;

#[derive(Default)]
pub(super) struct Overlays {
    removed: bool,
    hide_arrow: bool,
    starred: bool,
    sort_by_name: bool,
    show_hidden: bool,
    hide_icons: bool,
    destination: Option<&'static str>,
}

fn row() -> Div {
    h_flex().flex_wrap().gap_3()
}

fn muted(label: impl Into<SharedString>, cx: &App) -> Div {
    div()
        .text_sm()
        .text_color(cx.theme().muted_foreground)
        .child(label.into())
}

impl Gallery {
    pub(super) fn render_popovers(&self, window: &Window, cx: &Context<Self>) -> Div {
        let profile = Button::new("pop-profile")
            .light(ButtonKind::Primary, cx)
            .label("成员资料")
            .semi_popover("profile-panel", PopupPlacement::BelowStart, cx)
            .content(|_, _, cx| {
                h_flex()
                    .gap_3()
                    .child(SemiAvatar::new("profile-avatar", "苏晴"))
                    .child(
                        v_flex()
                            .gap_1()
                            .child(div().font_semibold().child("苏晴"))
                            .child(muted("交互设计师 · 设计系统组", cx)),
                    )
            });
        let confirm = if self.overlays.removed {
            Button::new("pop-undo")
                .light(ButtonKind::Primary, cx)
                .label("重新收藏")
                .on_click(cx.listener(|this, _, _, cx| {
                    this.overlays.removed = false;
                    cx.notify();
                }))
                .into_any_element()
        } else {
            let gallery = cx.entity();
            Button::new("pop-remove")
                .light(ButtonKind::Danger, cx)
                .label("移除收藏")
                .semi_popover("remove-panel", PopupPlacement::Below, cx)
                .content(move |_, _, cx| {
                    let gallery = gallery.clone();
                    v_flex()
                        .gap_3()
                        .child(div().font_semibold().child("从收藏夹移除这份文档？"))
                        .child(muted("原文件会保留在项目中。", cx))
                        .child(
                            h_flex()
                                .gap_2()
                                .justify_end()
                                .child(
                                    Button::new("pop-cancel")
                                        .small()
                                        .ghost()
                                        .label("取消")
                                        .on_click(cx.listener(|popup, _, window, cx| {
                                            popup.dismiss(window, cx)
                                        })),
                                )
                                .child(
                                    Button::new("pop-confirm")
                                        .small()
                                        .solid(ButtonKind::Danger, cx)
                                        .label("确认移除")
                                        .on_click(cx.listener(move |popup, _, window, cx| {
                                            popup.dismiss(window, cx);
                                            gallery.update(cx, |this, cx| {
                                                this.overlays.removed = true;
                                                cx.notify();
                                            });
                                        })),
                                ),
                        )
                })
                .into_any_element()
        };

        use PopupPlacement::*;
        let arrow = !self.overlays.hide_arrow;
        // 触发矩阵居中，右侧气泡还需容纳文字、关闭按钮、箭头以及窗口边缘留白。
        let matrix_width = px(104. * 3. + 12. * 2.);
        let right_space =
            (window.viewport_size().width - self.menu_width(window) - matrix_width) / 2.;
        let trigger = |i: usize, placement, label: &'static str| {
            let flip = placement == After && right_space < px(168.);
            let message = if flip {
                "已移至左侧".to_owned()
            } else {
                format!("显示在{label}")
            };
            Button::new(("pop-place", i))
                .w(px(104.))
                .light(ButtonKind::Tertiary, cx)
                .label(label)
                .semi_popover(
                    ("placement-panel", i),
                    if flip { Before } else { placement },
                    cx,
                )
                .arrow(arrow)
                .content(move |_, _, cx| {
                    h_flex().gap_3().child(message.clone()).child(
                        Button::new("pop-dismiss")
                            .ghost()
                            .small()
                            .icon(IconName::X)
                            .accessibility_label("关闭气泡")
                            .on_click(
                                cx.listener(|popup, _, window, cx| popup.dismiss(window, cx)),
                            ),
                    )
                })
        };
        let matrix = v_flex()
            .items_center()
            .gap_3()
            .child(
                row()
                    .child(trigger(0, AboveStart, "上方靠左"))
                    .child(trigger(1, Above, "上方"))
                    .child(trigger(2, AboveEnd, "上方靠右")),
            )
            .child(
                row()
                    .child(trigger(3, Before, "左侧"))
                    .child(div().w(px(104.)).text_center().child(muted("触发位置", cx)))
                    .child(trigger(4, After, "右侧")),
            )
            .child(
                row()
                    .child(trigger(5, BelowStart, "下方靠左"))
                    .child(trigger(6, Below, "下方"))
                    .child(trigger(7, BelowEnd, "下方靠右")),
            );
        let controls = h_flex().justify_between().child("弹出位置").child(
            ToggleSwitch::new("pop-arrow")
                .label("显示箭头")
                .checked(arrow)
                .on_change(cx.listener(|this, next: &bool, _, cx| {
                    this.overlays.hide_arrow = !*next;
                    cx.notify();
                })),
        );
        v_flex()
            .w_full()
            .gap_2()
            .child(demo_group(
                "资料与操作确认",
                row()
                    .child(profile)
                    .child(confirm)
                    .when(self.overlays.removed, |row| {
                        row.child(muted("已从收藏夹移除", cx))
                    }),
                cx,
            ))
            .child(demo_group(controls, matrix, cx))
    }

    pub(super) fn render_tooltips(&self, cx: &Context<Self>) -> Div {
        let starred = self.overlays.starred;
        let action = if starred {
            "取消收藏"
        } else {
            "添加到收藏夹"
        };
        let favorite = Button::new("tip-star")
            .light(
                if starred {
                    ButtonKind::Warning
                } else {
                    ButtonKind::Primary
                },
                cx,
            )
            .icon(IconName::Star)
            .accessibility_label(action)
            .semi_tooltip(action, Placement::Top)
            .on_click(cx.listener(|this, _, _, cx| {
                this.overlays.starred = !this.overlays.starred;
                cx.notify();
            }));
        let directions = [
            ("上方", Placement::Top),
            ("右侧", Placement::Right),
            ("下方", Placement::Bottom),
            ("左侧", Placement::Left),
        ];
        let positions = row()
            .py_4()
            .children(
                directions
                    .into_iter()
                    .enumerate()
                    .map(|(i, (label, position))| {
                        Button::new(("tip-position", i))
                            .light(ButtonKind::Tertiary, cx)
                            .label(label)
                            .semi_tooltip(format!("优先显示在{label}"), position)
                    }),
            );
        let delays = row().children([0u64, 300, 800].into_iter().enumerate().map(|(i, ms)| {
            Button::new(("tip-delay", i))
                .light(ButtonKind::Primary, cx)
                .label(if ms == 0 {
                    "立即显示".to_owned()
                } else {
                    format!("{ms} ms")
                })
                .semi_tooltip("指针移开后自动收起", Placement::Bottom)
                .tooltip_show_delay(Duration::from_millis(ms))
        }));

        v_flex()
            .w_full()
            .gap_2()
            .child(demo_group(
                "图标按钮",
                row().child(favorite).child(muted(
                    if starred {
                        "已收藏 · 点击星标取消"
                    } else {
                        "悬停查看操作，点击星标收藏"
                    },
                    cx,
                )),
                cx,
            ))
            .child(demo_group("提示位置", positions, cx))
            .child(demo_group("悬停延时", delays, cx))
    }

    pub(super) fn render_dropdowns(&self, cx: &Context<Self>) -> Div {
        let by_name = self.overlays.sort_by_name;
        let gallery = cx.entity();
        let sort = Button::new("dropdown-sort")
            .light(ButtonKind::Primary, cx)
            .label(if by_name {
                "按文件名称排序"
            } else {
                "按修改时间排序"
            })
            .semi_dropdown(PopupPlacement::BelowStart, move |mut menu, _, _| {
                for (name, value) in [("修改时间", false), ("文件名称", true)] {
                    let gallery = gallery.clone();
                    menu = menu.item(PopupMenuItem::new(name).checked(by_name == value).on_click(
                        move |_, _, cx| {
                            gallery.update(cx, |this, cx| {
                                this.overlays.sort_by_name = value;
                                cx.notify();
                            })
                        },
                    ));
                }
                menu.separator()
                    .item(PopupMenuItem::new("文件大小").disabled(true))
            });

        let icons = !self.overlays.hide_icons;
        let hidden = self.overlays.show_hidden;
        let gallery = cx.entity();
        let view = Button::new("dropdown-view")
            .light(ButtonKind::Primary, cx)
            .label("显示选项")
            .semi_dropdown(PopupPlacement::BelowStart, move |menu, _, _| {
                let first = gallery.clone();
                let second = gallery.clone();
                menu.item(PopupMenuItem::new("显示图标").checked(icons).on_click(
                    move |_, _, cx| {
                        first.update(cx, |this, cx| {
                            this.overlays.hide_icons = icons;
                            cx.notify();
                        });
                    },
                ))
                .item(
                    PopupMenuItem::new("显示隐藏文件")
                        .checked(hidden)
                        .on_click(move |_, _, cx| {
                            second.update(cx, |this, cx| {
                                this.overlays.show_hidden = !hidden;
                                cx.notify();
                            });
                        }),
                )
            });
        let files = if by_name {
            ["品牌规范.pdf", "应用图标.svg", "组件清单.csv"]
        } else {
            ["组件清单.csv", "应用图标.svg", "品牌规范.pdf"]
        };
        let preview = row().children(files.into_iter().chain(hidden.then_some(".gitignore")).map(
            |file| {
                h_flex()
                    .gap_1()
                    .when(icons, |item| item.child(IconName::File))
                    .child(file)
            },
        ));
        let gallery = cx.entity();
        let folders = Button::new("dropdown-folder")
            .light(ButtonKind::Primary, cx)
            .icon(IconName::Folder)
            .label("选择目录")
            .accessibility_label(format!(
                "选择目录 · {}",
                self.overlays.destination.unwrap_or("尚未选择目录")
            ))
            .semi_dropdown(PopupPlacement::BelowStart, move |mut menu, window, cx| {
                for (folder, items) in [
                    ("设计资源", ["界面图标", "品牌配色", "插画"]),
                    ("项目文档", ["产品需求", "开发指南", "版本记录"]),
                ] {
                    let gallery = gallery.clone();
                    menu = menu.submenu(folder, window, cx, move |mut sub, _, _| {
                        for item in items {
                            let gallery = gallery.clone();
                            sub =
                                sub.item(PopupMenuItem::new(item).icon(IconName::Folder).on_click(
                                    move |_, _, cx| {
                                        gallery.update(cx, |this, cx| {
                                            this.overlays.destination = Some(item);
                                            cx.notify();
                                        })
                                    },
                                ));
                        }
                        sub
                    });
                }
                menu
            });
        v_flex()
            .w_full()
            .gap_2()
            .child(demo_group(
                "排序、勾选与禁用",
                v_flex()
                    .gap_4()
                    .child(row().child(sort).child(view))
                    .child(preview),
                cx,
            ))
            .child(demo_group(
                "多级菜单",
                row().child(folders).child(muted(
                    self.overlays.destination.unwrap_or("尚未选择目录"),
                    cx,
                )),
                cx,
            ))
    }
}
