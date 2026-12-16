//! 先按主题逐行对比同一组按钮，再演示禁用状态、尺寸和交互。

use super::{Gallery, demo_group};
use gpui_kit::component::{
    ActiveTheme as _, Disableable as _, Size, StyledExt as _, WindowExt as _,
    button::{Button, ButtonVariants as _, DropdownButton},
    h_flex,
    menu::{DropdownMenu as _, PopupMenu, PopupMenuItem},
    notification::Notification,
    v_flex,
};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use gpui_semi::{ButtonAppearance as Appearance, ButtonKind, SemiButton as _, SemiIcon};

const KINDS: [(ButtonKind, &str); 7] = [
    (ButtonKind::Primary, "Default"),
    (ButtonKind::Primary, "Primary"),
    (ButtonKind::Secondary, "Secondary"),
    (ButtonKind::Tertiary, "Tertiary"),
    (ButtonKind::Success, "Success"),
    (ButtonKind::Warning, "Warning"),
    (ButtonKind::Danger, "Danger"),
];

const THEMES: [Appearance; 4] = [
    Appearance::Light,
    Appearance::Solid,
    Appearance::Outline,
    Appearance::Borderless,
];

fn appearance_name(appearance: Appearance) -> &'static str {
    match appearance {
        Appearance::Light => "Light",
        Appearance::Solid => "Solid",
        Appearance::Outline => "Outline",
        Appearance::Borderless => "Borderless",
    }
}

fn wrap() -> Div {
    h_flex().flex_wrap().gap_4()
}

fn legend(
    title: &'static str,
    labels: impl IntoIterator<Item = &'static str>,
    fill: Background,
    color: Hsla,
) -> Div {
    h_flex()
        .flex_wrap()
        .gap_1()
        .child(div().mr_1().child(title))
        .children(labels.into_iter().map(|label| {
            div()
                .flex_shrink_0()
                .px(px(6.))
                .line_height(px(20.))
                .rounded(px(3.))
                .text_xs()
                .font_medium()
                .bg(fill)
                .text_color(color)
                .child(label)
        }))
}

fn theme_header(cx: &App) -> Div {
    let theme = cx.theme();
    v_flex()
        .gap_2()
        .child("Button/RepeatButton Theme")
        .child(legend(
            "Theme",
            THEMES.map(appearance_name),
            theme.primary.into(),
            theme.primary_foreground,
        ))
        .child(legend(
            "Classes",
            KINDS[1..].iter().map(|&(_, label)| label),
            theme.primary.opacity(0.1).into(),
            theme.primary,
        ))
}

#[derive(Clone, Copy)]
enum Example {
    Button,
    DropDown,
    Split,
}

fn theme_grid(example: Example, cx: &App) -> Div {
    v_flex()
        .gap_4()
        .children(THEMES.into_iter().enumerate().map(|(row, theme)| {
            wrap().children(KINDS.into_iter().enumerate().map(|(index, (kind, label))| {
                let cell = row * KINDS.len() + index;
                let id = match example {
                    Example::Button => (appearance_name(theme), index),
                    Example::DropDown => ("dropdown", cell),
                    Example::Split => ("split-action", cell),
                };
                let button = theme.apply(Button::new(id).label(label), kind, cx);
                match example {
                    Example::Button => button.into_any_element(),
                    Example::DropDown => button
                        .dropdown_caret(true)
                        .dropdown_menu(submit_menu)
                        .into_any_element(),
                    Example::Split => {
                        let action = button.on_click(|_, window, cx| {
                            window.push_notification(Notification::success("已提交当前项"), cx);
                        });
                        split_button(("split", cell), action, theme, kind, cx).into_any_element()
                    }
                }
            }))
        }))
}

fn submit_menu(menu: PopupMenu, _: &mut Window, _: &mut Context<PopupMenu>) -> PopupMenu {
    menu.item(PopupMenuItem::new("Submit All").on_click(|_, window, cx| {
        window.push_notification(Notification::success("已提交全部内容"), cx);
    }))
    .item(
        PopupMenuItem::new("Submit Updated").on_click(|_, window, cx| {
            window.push_notification(Notification::success("已提交修改项"), cx);
        }),
    )
}

fn split_button(
    id: (&'static str, usize),
    button: Button,
    theme: Appearance,
    kind: ButtonKind,
    cx: &App,
) -> DropdownButton {
    theme
        .apply_split(DropdownButton::new(id).button(button), kind, cx)
        .flex_shrink_0()
        .menu_accessibility_label("选择提交范围")
        .dropdown_menu(submit_menu)
}

fn disabled_buttons(cx: &App) -> Div {
    let ids = [
        "disabled-light",
        "disabled-solid",
        "disabled-outline",
        "disabled-borderless",
    ];
    wrap().children(THEMES.into_iter().zip(ids).map(|(theme, id)| {
        theme
            .apply_disabled(Button::new(id), ButtonKind::default(), cx)
            .label(appearance_name(theme))
    }))
}

fn sizes(cx: &App) -> Div {
    let sizes = [
        ("size-large", Size::Large, "Large"),
        ("size-medium", Size::Medium, "Default"),
        ("size-small", Size::Small, "Small"),
    ];
    wrap()
        .children(sizes.map(|(id, size, label)| {
            Appearance::Light.apply_sized(
                Button::new(id).label(label),
                ButtonKind::Primary,
                size,
                cx,
            )
        }))
        .children(
            sizes
                .into_iter()
                .rev()
                .enumerate()
                .map(|(i, (_, size, label))| {
                    Appearance::Light.apply_icon(
                        Button::new(("size-icon", i))
                            .icon(SemiIcon::Search)
                            .tooltip(format!("搜索 · {label}")),
                        ButtonKind::Primary,
                        size,
                        cx,
                    )
                }),
        )
}

fn colorful(cx: &App) -> Div {
    let theme = cx.theme();
    let purple = if theme.is_dark() {
        rgb(0xb79aff)
    } else {
        rgb(0x7047eb)
    };
    let gradient = linear_gradient(
        110.,
        linear_color_stop(theme.primary, 0.),
        linear_color_stop(purple, 1.),
    );
    let title = v_flex()
        .gap_2()
        .child("AI style - Colorful Button")
        .child(legend(
            "Theme",
            THEMES.map(appearance_name),
            gradient,
            theme.primary_foreground,
        ))
        .child(legend(
            "Classes",
            ["Colorful Primary", "Colorful Tertiary"],
            gradient.opacity(0.12),
            purple.into(),
        ));
    let rows = v_flex()
        .gap_4()
        .children(THEMES.into_iter().enumerate().map(|(row, style)| {
            let primary = style
                .apply(
                    Button::new(("colorful-primary", row)),
                    ButtonKind::Primary,
                    cx,
                )
                .label("Primary");
            let tertiary = style
                .apply(
                    Button::new(("colorful-tertiary", row)),
                    ButtonKind::Tertiary,
                    cx,
                )
                .label("Tertiary");
            let disabled = style
                .apply_disabled(
                    Button::new(("colorful-disabled", row)),
                    ButtonKind::Primary,
                    cx,
                )
                .label("Disabled");
            wrap()
                .child(match style {
                    Appearance::Solid => primary.bg(gradient),
                    Appearance::Outline => primary.text_color(purple).border_color(purple),
                    _ => primary.text_color(purple),
                })
                .child(tertiary.when(style == Appearance::Solid, |b| {
                    b.bg(gradient.opacity(0.12)).text_color(purple)
                }))
                .child(disabled)
        }));
    demo_group(title, rows, cx)
}

impl Gallery {
    pub(super) fn render_buttons(&self, cx: &Context<Self>) -> Div {
        let theme = cx.theme();
        let size_header = legend(
            "Size Classes",
            ["Large", "Small"],
            theme.primary.opacity(0.1).into(),
            theme.primary,
        );
        v_flex()
            .w_full()
            .gap_2()
            .child(demo_group(
                theme_header(cx),
                theme_grid(Example::Button, cx),
                cx,
            ))
            .child(demo_group("Prohibited Status", disabled_buttons(cx), cx))
            .child(demo_group(size_header, sizes(cx), cx))
            .child(colorful(cx))
            .child(demo_group(
                "DropDownButton",
                theme_grid(Example::DropDown, cx),
                cx,
            ))
            .child(demo_group(
                "SplitButton",
                theme_grid(Example::Split, cx),
                cx,
            ))
            .child(demo_group(
                "ToggleSplitButton",
                self.toggle_rows(true, cx),
                cx,
            ))
            .child(demo_group("ToggleButton", self.toggle_rows(false, cx), cx))
            .child(demo_group("Icon & Loading", self.button_actions(cx), cx))
            .child(demo_group(
                "GPUI Kit",
                wrap()
                    .child(Button::new("native-default").label("默认"))
                    .child(Button::new("native-secondary").secondary().label("次级"))
                    .child(Button::new("native-ghost").ghost().label("幽灵"))
                    .child(Button::new("native-text").text().label("文字"))
                    .child(Button::new("native-link").link().label("链接")),
                cx,
            ))
    }

    fn toggle_rows(&self, split: bool, cx: &Context<Self>) -> Div {
        let row = |row_index, initial| {
            wrap().children((0..KINDS.len()).map(|index| {
                let cell = row_index * KINDS.len() + index;
                self.toggle_button(split, cell, initial, cx)
            }))
        };
        v_flex()
            .gap_4()
            .child(row(0, Some(false)))
            .child(row(1, Some(true)))
            .when(!split, |rows| rows.child(row(2, None)))
    }

    fn toggle_button(
        &self,
        split: bool,
        cell: usize,
        initial: Option<bool>,
        cx: &Context<Self>,
    ) -> AnyElement {
        let id = (if split { "toggle-split" } else { "toggle" }, cell);
        let (kind, label) = KINDS[cell % KINDS.len()];
        let checked = self.toggles.get(&id).copied().unwrap_or(initial);
        let style = match checked {
            Some(false) => Appearance::Light,
            Some(true) => Appearance::Solid,
            None => Appearance::Outline,
        };
        let button = style
            .apply(Button::new(id).label(label), kind, cx)
            .on_click(cx.listener(move |this, _, _, cx| {
                let next = match checked {
                    Some(true) if initial.is_none() => None,
                    Some(false) => Some(true),
                    _ => Some(false),
                };
                this.toggles.insert(id, next);
                cx.notify();
            }));
        let button = match checked {
            Some(value) => button.toggled(value),
            None => button.accessibility_label(format!("{label}，部分选中")),
        };
        if split {
            return split_button(("toggle-menu", cell), button, style, kind, cx).into_any_element();
        }
        button.into_any_element()
    }

    fn button_actions(&self, cx: &Context<Self>) -> Div {
        let icons = wrap()
            .child(
                Button::new("icon-new")
                    .solid(ButtonKind::Primary, cx)
                    .icon(SemiIcon::Plus)
                    .label("新建"),
            )
            .child(
                Button::new("icon-copy")
                    .light(ButtonKind::Primary, cx)
                    .icon(SemiIcon::Copy)
                    .label("复制"),
            )
            .child(
                Button::new("icon-search")
                    .light(ButtonKind::Tertiary, cx)
                    .icon(SemiIcon::Search)
                    .tooltip("搜索"),
            )
            .child(
                Button::new("icon-settings")
                    .borderless(ButtonKind::Tertiary, cx)
                    .icon(SemiIcon::Setting)
                    .tooltip("设置"),
            );
        let loading = wrap()
            .child(
                Button::new("state-loading")
                    .solid(ButtonKind::Primary, cx)
                    .loading(self.loading)
                    .label(if self.loading {
                        "提交中"
                    } else {
                        "点击提交"
                    })
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.loading = true;
                        cx.notify();
                    })),
            )
            .child(
                Button::new("state-reset")
                    .light(ButtonKind::Tertiary, cx)
                    .label("重置")
                    .disabled(!self.loading)
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.loading = false;
                        cx.notify();
                    })),
            );
        v_flex().gap_4().child(icons).child(loading)
    }
}
