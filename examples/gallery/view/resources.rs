//! 资源浏览器直接读取已注册的主题、图标和实际页面目录。
#[path = "resources/icons.rs"]
mod icons;

use super::{Gallery, Page, demo_group, navigation::SECTIONS};
use gpui_kit::assets::IconName;
use gpui_kit::base::TestSupportExt as _;
use gpui_kit::component::{
    ActiveTheme as _, Colorize as _, Icon, Sizable as _, StyledExt as _,
    button::Button,
    clipboard::Clipboard,
    h_flex,
    input::{Input, InputState},
    v_flex,
};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use gpui_semi::{ButtonKind, Filled, SemiButton as _, SemiHyperlinkButton, theme};

pub(super) struct Resources {
    icons: Option<Entity<icons::IconBrowser>>,
    scope: &'static str,
    title: Entity<InputState>,
}

impl Resources {
    pub(super) fn new(window: &mut Window, cx: &mut Context<Gallery>) -> Self {
        Self {
            icons: None,
            scope: theme::ONE_LIGHT,
            title: cx.new(|cx| InputState::new(window, cx).default_value("Semi Design")),
        }
    }

    // 首次进入时才建立图标索引和输入状态，切换页面不丢失筛选条件。
    pub(super) fn icon_browser(&mut self, window: &mut Window, cx: &mut App) -> Div {
        let browser = self
            .icons
            .get_or_insert_with(|| cx.new(|cx| icons::IconBrowser::new(window, cx)));
        div().flex_1().min_h_0().min_w_0().child(browser.clone())
    }
}

fn caption(label: impl Into<SharedString>, cx: &App) -> Div {
    div()
        .text_sm()
        .text_color(cx.theme().muted_foreground)
        .child(label.into())
}

fn swatch_card(id: &'static str, theme_name: &str, cx: &App) -> impl IntoElement {
    let local = theme::preview(theme_name, cx).expect("使用已注册的主题");
    let roles = [
        ("主色", local.primary),
        ("成功", local.success),
        ("警告", local.warning),
        ("错误", local.danger),
    ];
    v_flex()
        .id(id)
        .test_support()
        .role(Role::Group)
        .aria_label(local.theme_name().clone())
        .min_w(px(196.))
        .flex_1()
        .p_4()
        .gap_3()
        .rounded(local.radius_lg)
        .bg(local.background)
        .text_color(local.foreground)
        .border_1()
        .border_color(local.border)
        .child(
            div()
                .text_lg()
                .font_semibold()
                .child(local.theme_name().clone()),
        )
        .child(
            div()
                .text_sm()
                .text_color(local.muted_foreground)
                .child("正文与辅助文字"),
        )
        .child(h_flex().gap_2().children(roles.map(|(name, color)| {
            v_flex()
                .flex_1()
                .gap_1()
                .items_center()
                .child(div().w_full().h(px(28.)).rounded(local.radius).bg(color))
                .child(div().text_xs().child(name))
        })))
        .child(
            div()
                .px_3()
                .py_2()
                .rounded(local.radius)
                .bg(local.secondary)
                .text_color(local.secondary_foreground)
                .child("次级背景"),
        )
}

impl Gallery {
    pub(super) fn render_resources(&self, window: &Window, cx: &Context<Self>) -> Div {
        let t = cx.theme();
        let state = &self.resources;
        let row = || h_flex().w_full().gap_3().flex_wrap();
        let mut content = v_flex().w_full().gap_2();
        match self.page {
            Page::Overview => {
                let total: usize = SECTIONS.iter().map(|(_, _, pages)| pages.len()).sum();
                content = content.child(
                    v_flex()
                        .gap_1()
                        .p_3()
                        .child(div().text_xl().font_semibold().child("Semi.GPUI 组件目录"))
                        .child(caption(
                            format!(
                                "{} 个分类 · {total} 个示例页 · ⌘ K 快速查找",
                                SECTIONS.len()
                            ),
                            cx,
                        )),
                );
                content.children(SECTIONS.iter().map(|&(name, _, pages)| {
                    demo_group(
                        name,
                        row().children(pages.iter().map(|&page| {
                            let (label, key, icon) = page.details();
                            Button::new(("jump", page as usize))
                                .light(ButtonKind::Tertiary, cx)
                                .label(label)
                                .tooltip(key)
                                .icon(icon)
                                .on_click(cx.listener(move |this, _, window, cx| {
                                    this.page = page;
                                    this.menu_search
                                        .update(cx, |s, cx| s.set_value("", window, cx));
                                    this.expand_menu(cx);
                                    cx.notify();
                                }))
                        })),
                        cx,
                    )
                }))
            }
            Page::AboutUs => content.child(demo_group(
                "关于 Semi.GPUI",
                v_flex()
                    .gap_4()
                    .child(
                        row()
                            .child(
                                Icon::new(IconName::Layers)
                                    .with_size(px(40.))
                                    .text_color(t.primary),
                            )
                            .child(
                                div()
                                    .text_xl()
                                    .font_semibold()
                                    .child(format!("gpui-semi  {}", env!("CARGO_PKG_VERSION"))),
                            ),
                    )
                    .child(env!("CARGO_PKG_DESCRIPTION"))
                    .child(caption(
                        "界面参考 Semi.Avalonia。主题包含 Semi、Zed One 及高对比度的亮暗配色。",
                        cx,
                    ))
                    .child(
                        row().children(
                            [
                                ("项目主页", "https://github.com/interface95/semi.gpui"),
                                (
                                    "Semi.Avalonia",
                                    "https://github.com/irihitech/Semi.Avalonia",
                                ),
                                ("GPUI Kit", "https://gpui-kit.com"),
                            ]
                            .into_iter()
                            .enumerate()
                            .map(|(index, (label, url))| {
                                SemiHyperlinkButton::new(("credit", index), label)
                                    .on_click(move |_, _, cx| cx.open_url(url))
                            }),
                        ),
                    ),
                cx,
            )),
            Page::Variables => {
                let colors = [
                    ("background", t.background),
                    ("foreground", t.foreground),
                    ("muted.foreground", t.muted_foreground),
                    ("primary.background", t.primary),
                    ("secondary.background", t.secondary),
                    ("border", t.border),
                    ("ring", t.ring),
                    ("danger.background", t.danger),
                    ("selection.background", t.selection),
                ];
                let size = t.spacing_tokens();
                let lengths = [
                    ("radius", t.radius),
                    ("radius.lg", t.radius_lg),
                    ("font.size", t.font_size),
                    ("spacing.sm", size.sm),
                    ("spacing.md", size.md),
                    ("spacing.lg", size.lg),
                ];
                let value = |key: &'static str, raw: String, color: Option<Hsla>| {
                    h_flex()
                        .w_full()
                        .gap_3()
                        .py_1()
                        .when_some(color, |r, c| {
                            r.child(
                                div()
                                    .size_5()
                                    .rounded(t.radius)
                                    .bg(c)
                                    .border_1()
                                    .border_color(t.border),
                            )
                        })
                        .child(div().min_w_0().flex_1().text_ellipsis().child(key))
                        .child(caption(raw.clone(), cx))
                        .child(
                            Clipboard::new(SharedString::from(format!("{key}-{raw}")))
                                .small()
                                .value(raw)
                                .accessibility_label(format!("复制 {key}")),
                        )
                };
                content
                    .child(demo_group(
                        "尺寸与间距",
                        v_flex().children(
                            lengths.map(|(k, l)| value(k, format!("{} px", f32::from(l)), None)),
                        ),
                        cx,
                    ))
                    .child(demo_group(
                        "主题颜色",
                        v_flex().children(colors.map(|(k, c)| value(k, c.to_hex(), Some(c)))),
                        cx,
                    ))
            }
            Page::HighContrastTheme => {
                let actions = row()
                    .child(
                        Button::new("use-contrast")
                            .solid(ButtonKind::Primary, cx)
                            .label("启用高对比度")
                            .on_click(|_, _, cx| {
                                theme::apply(theme::CONTRAST_LIGHT, theme::CONTRAST_DARK, cx)
                                    .expect("已注册高对比度主题")
                            }),
                    )
                    .child(
                        Button::new("use-standard")
                            .light(ButtonKind::Tertiary, cx)
                            .label("恢复 Semi")
                            .on_click(|_, _, cx| {
                                theme::apply(theme::LIGHT, theme::DARK, cx)
                                    .expect("已注册 Semi 主题")
                            }),
                    );
                content.child(demo_group(
                    "亮暗模式随当前窗口切换",
                    v_flex().gap_4().child(actions).child(
                        row()
                            .items_stretch()
                            .child(swatch_card("contrast-light", theme::CONTRAST_LIGHT, cx))
                            .child(swatch_card("contrast-dark", theme::CONTRAST_DARK, cx)),
                    ),
                    cx,
                ))
            }
            Page::ThemeVariantScope => {
                let choices = row().children(
                    [
                        ("scope-light", theme::ONE_LIGHT),
                        ("scope-dark", theme::ONE_DARK),
                        ("scope-high", theme::CONTRAST_DARK),
                    ]
                    .map(|(id, name)| {
                        Button::new(id)
                            .light(
                                if state.scope == name {
                                    ButtonKind::Primary
                                } else {
                                    ButtonKind::Tertiary
                                },
                                cx,
                            )
                            .label(name)
                            .aria_selected(state.scope == name)
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.resources.scope = name;
                                cx.notify();
                            }))
                    }),
                );
                content.child(demo_group(
                    "局部主题预览",
                    v_flex()
                        .gap_3()
                        .child(choices)
                        .child(caption("左侧跟随应用主题，右侧使用独立配色。", cx))
                        .child(
                            row()
                                .items_stretch()
                                .child(swatch_card("scope-current", t.theme_name(), cx))
                                .child(swatch_card("scope-preview", state.scope, cx)),
                        ),
                    cx,
                ))
            }
            Page::WindowCustomizationsPage => {
                let size = window.viewport_size();
                let edit = row()
                    .child(
                        div().w(px(230.)).child(Filled::new(
                            Input::new(&state.title)
                                .id("window-name")
                                .aria_label("窗口名称"),
                        )),
                    )
                    .child(
                        Button::new("window-set")
                            .solid(ButtonKind::Primary, cx)
                            .label("设置名称")
                            .on_click(cx.listener(|this, _, window, cx| {
                                let name = this.resources.title.read(cx).value();
                                let name = name.trim();
                                window.set_window_title(if name.is_empty() {
                                    "Semi Design"
                                } else {
                                    name
                                });
                            })),
                    );
                let actions = row()
                    .child(
                        Button::new("window-zoom")
                            .light(ButtonKind::Tertiary, cx)
                            .label("缩放窗口")
                            .on_click(|_, w, _| w.zoom_window()),
                    )
                    .child(
                        Button::new("window-full")
                            .light(ButtonKind::Tertiary, cx)
                            .label(if window.is_fullscreen() {
                                "退出全屏"
                            } else {
                                "进入全屏"
                            })
                            .on_click(|_, w, _| w.toggle_fullscreen()),
                    )
                    .child(
                        Button::new("window-sidebar")
                            .light(ButtonKind::Tertiary, cx)
                            .label(if self.menu_expanded {
                                "收起侧栏"
                            } else {
                                "展开侧栏"
                            })
                            .on_click(cx.listener(Self::toggle_menu)),
                    );
                content
                    .child(demo_group(
                        "系统窗口名称",
                        v_flex().gap_3().child(edit).child(caption(
                            "Mac 的名称显示在窗口菜单和调度中心。留空可恢复默认名称。",
                            cx,
                        )),
                        cx,
                    ))
                    .child(demo_group(
                        format!(
                            "当前窗口   {:.0} × {:.0}",
                            f32::from(size.width),
                            f32::from(size.height)
                        ),
                        actions,
                        cx,
                    ))
            }
            _ => unreachable!(),
        }
    }
}
