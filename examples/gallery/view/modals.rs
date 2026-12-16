//! 弹层的草稿独立于已保存的内容。只有确认操作才会将结果写回 Gallery。

use super::{Gallery, demo_group};
use gpui_kit::component::{
    ActiveTheme as _, Icon, IconName, Placement, Sizable as _, StyledExt as _, WindowExt as _,
    button::Button,
    h_flex,
    input::{Input, InputEvent, InputState},
    v_flex,
};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use gpui_semi::{
    ButtonAppearance, ButtonKind, Filled, ModalSize, SemiDialog as _, SemiDrawer as _, ToggleSwitch,
};

const SIZES: [(ModalSize, &str); 3] = [
    (ModalSize::Small, "小尺寸"),
    (ModalSize::Medium, "中尺寸"),
    (ModalSize::Large, "大尺寸"),
];

const PREFERENCES: [(&str, &str); 3] = [
    ("drawer-sync", "自动同步"),
    ("drawer-reminders", "更新提醒"),
    ("drawer-preview", "显示消息预览"),
];

pub(super) struct Modals {
    name: SharedString,
    editor: Entity<NameEditor>,
    favorite: bool,
    dismiss_dialog: bool,
    dismiss_drawer: bool,
    overlay: bool,
    preferences: Preferences,
}

impl Modals {
    pub(super) fn new(window: &mut Window, cx: &mut Context<Gallery>) -> Self {
        let field = cx.new(|cx| InputState::new(window, cx).placeholder("输入项目名称"));
        let editor = cx.new(|cx| {
            let changes = cx.subscribe(&field, |_, _, event: &InputEvent, cx| {
                if matches!(event, InputEvent::Change) {
                    cx.notify();
                }
            });
            NameEditor {
                field,
                _changes: changes,
            }
        });
        Self {
            name: "Semi Design".into(),
            editor,
            favorite: true,
            dismiss_dialog: true,
            dismiss_drawer: true,
            overlay: true,
            preferences: Preferences([true, false, true]),
        }
    }
}

struct NameEditor {
    field: Entity<InputState>,
    _changes: Subscription,
}

impl Render for NameEditor {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let empty = self.field.read(cx).value().trim().is_empty();
        v_flex()
            .gap_2()
            .child("项目名称")
            .child(Filled::new(
                Input::new(&self.field)
                    .id("dialog-name")
                    .aria_label("项目名称")
                    .cleanable(true),
            ))
            .child(
                div()
                    .text_xs()
                    .text_color(if empty {
                        cx.theme().danger
                    } else {
                        cx.theme().muted_foreground
                    })
                    .child(if empty {
                        "项目名称不能为空。"
                    } else {
                        "按回车保存，按 Esc 取消。"
                    }),
            )
    }
}

#[derive(Clone, Copy)]
struct Preferences([bool; 3]);

impl Render for Preferences {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        v_flex()
            .gap_5()
            .py_4()
            .child(
                div()
                    .text_sm()
                    .text_color(cx.theme().muted_foreground)
                    .child("更改将在点击「应用」后生效。"),
            )
            .children(
                PREFERENCES
                    .into_iter()
                    .enumerate()
                    .map(|(index, (id, label))| {
                        ToggleSwitch::new(id)
                            .label(label)
                            .checked(self.0[index])
                            .on_change(cx.listener(move |this, value: &bool, _, cx| {
                                this.0[index] = *value;
                                cx.notify();
                            }))
                    }),
            )
    }
}

fn row() -> Div {
    h_flex().flex_wrap().items_center().gap_3()
}

impl Gallery {
    pub(super) fn render_dialogs(&self, cx: &Context<Self>) -> Div {
        let sizes = row().children(SIZES.into_iter().enumerate().map(|(index, (size, label))| {
            ButtonAppearance::Light
                .apply(Button::new(("open-dialog", index)), ButtonKind::Primary, cx)
                .label(format!("{label} · {}", f32::from(size.pixels())))
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.show_project(size, window, cx);
                }))
        }));
        let options = h_flex()
            .justify_between()
            .child("基础对话框 · 宽度与遮罩")
            .child(
                ToggleSwitch::new("dialog-backdrop")
                    .label("点击遮罩关闭")
                    .checked(self.modals.dismiss_dialog)
                    .on_change(cx.listener(|this, value: &bool, _, cx| {
                        this.modals.dismiss_dialog = *value;
                        cx.notify();
                    })),
            );
        let edit = row()
            .child(
                ButtonAppearance::Solid
                    .apply(Button::new("dialog-edit"), ButtonKind::Primary, cx)
                    .label("重命名项目")
                    .on_click(cx.listener(Self::edit_name)),
            )
            .child(
                div()
                    .text_color(cx.theme().muted_foreground)
                    .child("当前名称"),
            )
            .child(
                div()
                    .font_semibold()
                    .max_w(px(320.))
                    .truncate()
                    .child(self.modals.name.clone()),
            );
        let favorite = self.modals.favorite;
        let danger = row()
            .child(if favorite {
                ButtonAppearance::Light
                    .apply(Button::new("dialog-remove"), ButtonKind::Danger, cx)
                    .label("移除收藏")
                    .on_click(cx.listener(Self::confirm_remove))
            } else {
                ButtonAppearance::Light
                    .apply(Button::new("dialog-restore"), ButtonKind::Primary, cx)
                    .label("重新收藏")
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.modals.favorite = true;
                        cx.notify();
                    }))
            })
            .child(
                div()
                    .text_color(cx.theme().muted_foreground)
                    .child(if favorite {
                        "项目已收藏"
                    } else {
                        "已从收藏夹移除"
                    }),
            );
        v_flex()
            .w_full()
            .gap_2()
            .child(demo_group(options, sizes, cx))
            .child(demo_group("表单与校验", edit, cx))
            .child(demo_group("二次确认", danger, cx))
    }

    fn show_project(&self, size: ModalSize, window: &mut Window, cx: &mut Context<Self>) {
        let dismiss = self.modals.dismiss_dialog;
        let name = self.modals.name.clone();
        let status = if self.modals.favorite {
            "已收藏"
        } else {
            "未收藏"
        };
        window.open_dialog(cx, move |dialog, _, cx| {
            let value = name.clone();
            let theme = cx.theme();
            let details = h_flex()
                .gap_3()
                .p_4()
                .bg(theme.secondary)
                .rounded(theme.radius_lg)
                .child(
                    Icon::new(gpui_kit::assets::IconName::Folder)
                        .large()
                        .text_color(theme.primary),
                )
                .child(
                    v_flex()
                        .flex_1()
                        .min_w_0()
                        .child(
                            div()
                                .text_sm()
                                .font_semibold()
                                .truncate()
                                .child(name.clone()),
                        )
                        .child(
                            div()
                                .text_xs()
                                .text_color(theme.muted_foreground)
                                .child(status),
                        ),
                );
            dialog
                .semi_dialog(size, cx)
                .title("项目详情")
                .overlay_closable(dismiss)
                .child(details)
                .semi_actions("关闭", "复制名称", ButtonKind::Primary)
                .on_ok(move |_, window, cx| {
                    cx.write_to_clipboard(ClipboardItem::new_string(value.to_string()));
                    window.push_notification(
                        gpui_semi::FeedbackKind::Success
                            .notification("已复制", "项目名称已复制到剪贴板。"),
                        cx,
                    );
                    true
                })
        });
    }

    fn edit_name(&mut self, _: &ClickEvent, window: &mut Window, cx: &mut Context<Self>) {
        let editor = self.modals.editor.clone();
        let field = editor.read(cx).field.clone();
        field.update(cx, |input, cx| {
            input.set_value(self.modals.name.clone(), window, cx);
            input.select_all(window, cx);
        });
        let gallery = cx.entity();
        window.open_dialog(cx, move |dialog, _, cx| {
            let field = field.clone();
            let gallery = gallery.clone();
            dialog
                .semi_dialog(ModalSize::Small, cx)
                .title("重命名项目")
                .overlay_closable(false)
                .child(editor.clone())
                .semi_actions("取消", "保存", ButtonKind::Primary)
                .on_ok(move |_, window, cx| {
                    let value = field.read(cx).value();
                    let trimmed = value.trim();
                    if trimmed.is_empty() {
                        field.update(cx, |input, cx| {
                            input.focus(window, cx);
                            input.select_all(window, cx);
                        });
                        return false;
                    }
                    gallery.update(cx, |this, cx| {
                        this.modals.name = trimmed.to_owned().into();
                        cx.notify();
                    });
                    true
                })
        });
    }

    fn confirm_remove(&mut self, _: &ClickEvent, window: &mut Window, cx: &mut Context<Self>) {
        let gallery = cx.entity();
        window.open_dialog(cx, move |dialog, _, cx| {
            let gallery = gallery.clone();
            dialog
                .semi_dialog(ModalSize::Small, cx)
                .title("从收藏夹移除项目？")
                .overlay_closable(false)
                .child(
                    h_flex()
                        .gap_2()
                        .child(
                            Icon::new(IconName::TriangleAlert)
                                .small()
                                .text_color(cx.theme().warning),
                        )
                        .child("移除后仍可在项目列表中找到它。"),
                )
                .semi_actions("取消", "移除", ButtonKind::Danger)
                .on_ok(move |_, _, cx| {
                    gallery.update(cx, |this, cx| {
                        this.modals.favorite = false;
                        cx.notify();
                    });
                    true
                })
        });
    }

    pub(super) fn render_drawers(&self, cx: &Context<Self>) -> Div {
        let directions = row().children(
            [
                ("drawer-left", "左侧", Placement::Left),
                ("drawer-right", "右侧", Placement::Right),
                ("drawer-top", "顶部", Placement::Top),
                ("drawer-bottom", "底部", Placement::Bottom),
            ]
            .map(|(id, label, placement)| {
                ButtonAppearance::Light
                    .apply(Button::new(id), ButtonKind::Primary, cx)
                    .label(format!("从{label}打开"))
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.open_preferences(placement, ModalSize::Small, window, cx);
                    }))
            }),
        );
        let options = row()
            .gap_6()
            .child(
                ToggleSwitch::new("drawer-overlay")
                    .label("显示遮罩")
                    .checked(self.modals.overlay)
                    .on_change(cx.listener(|this, value: &bool, _, cx| {
                        this.modals.overlay = *value;
                        cx.notify();
                    })),
            )
            .child(
                ToggleSwitch::new("drawer-backdrop")
                    .label("点击遮罩关闭")
                    .disabled(!self.modals.overlay)
                    .checked(self.modals.overlay && self.modals.dismiss_drawer)
                    .on_change(cx.listener(|this, value: &bool, _, cx| {
                        this.modals.dismiss_drawer = *value;
                        cx.notify();
                    })),
            );
        let sizes = row().children(SIZES.into_iter().enumerate().map(|(index, (size, label))| {
            ButtonAppearance::Light
                .apply(Button::new(("drawer-size", index)), ButtonKind::Primary, cx)
                .label(format!("{label} · {}", f32::from(size.pixels())))
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.open_preferences(Placement::Right, size, window, cx);
                }))
        }));
        let current =
            row()
                .gap_6()
                .children(PREFERENCES.into_iter().zip(self.modals.preferences.0).map(
                    |((_, name), enabled)| {
                        h_flex().gap_2().child(name).child(
                            div()
                                .text_color(if enabled {
                                    gpui_semi::SemanticColor::Success.text(cx.theme())
                                } else {
                                    cx.theme().muted_foreground
                                })
                                .child(if enabled { "已开启" } else { "已关闭" }),
                        )
                    },
                ));
        v_flex()
            .w_full()
            .gap_2()
            .child(demo_group(
                "弹出方向",
                v_flex().gap_4().child(directions).child(options),
                cx,
            ))
            .child(demo_group("抽屉宽度 · px", sizes, cx))
            .child(demo_group("已应用的偏好设置", current, cx))
    }

    fn open_preferences(
        &mut self,
        placement: Placement,
        size: ModalSize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let draft = cx.new(|_| self.modals.preferences);
        let gallery = cx.entity();
        let overlay = self.modals.overlay;
        let dismiss = self.modals.dismiss_drawer;
        window.open_drawer(placement, size, cx, move |sheet, _, cx| {
            let gallery = gallery.clone();
            let settings = draft.clone();
            let actions = h_flex()
                .w_full()
                .justify_end()
                .gap_2()
                .child(
                    ButtonAppearance::Light
                        .apply(Button::new("drawer-cancel"), ButtonKind::Tertiary, cx)
                        .label("取消")
                        .on_click(|_, window, cx| window.close_sheet(cx)),
                )
                .child(
                    ButtonAppearance::Solid
                        .apply(Button::new("drawer-apply"), ButtonKind::Primary, cx)
                        .label("应用")
                        .on_click(move |_, window, cx| {
                            gallery.update(cx, |this, cx| {
                                this.modals.preferences = *settings.read(cx);
                                cx.notify();
                            });
                            window.close_sheet(cx);
                        }),
                );
            sheet
                .title("偏好设置")
                .when(!placement.is_horizontal(), |sheet| sheet.size(px(300.)))
                .overlay(overlay)
                .overlay_closable(dismiss)
                .child(draft.clone())
                .footer(actions)
        });
    }
}

#[cfg(test)]
#[path = "modals/tests.rs"]
mod tests;
