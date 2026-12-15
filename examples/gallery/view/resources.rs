//! 资源浏览器直接读取已注册的主题、图标和实际页面目录。
use super::{Gallery, Page, demo_group, navigation::SECTIONS};
use gpui_kit::assets::IconName;
use gpui_kit::base::{Button as BaseButton, TestSupportExt as _};
use gpui_kit::component::{
    ActiveTheme as _, Colorize as _, Disableable as _, Icon, Sizable as _, StyledExt as _,
    button::Button,
    clipboard::Clipboard,
    h_flex,
    input::{Input, InputEvent, InputState},
    v_flex,
};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use gpui_semi::{ButtonKind, Filled, SemiButton as _, SemiHyperlinkButton, theme};
use std::sync::LazyLock;

pub(super) struct Resources {
    query: Entity<InputState>,
    index: usize,
    copied: Option<SharedString>,
    scope: &'static str,
    title: Entity<InputState>,
    _search: Subscription,
}
impl Resources {
    pub(super) fn new(window: &mut Window, cx: &mut Context<Gallery>) -> Self {
        let query = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder("搜索图标名，如 ListTree")
                .clean_on_escape()
        });
        let search = cx.subscribe(&query, |gallery, _, event: &InputEvent, cx| {
            if let InputEvent::Change = event {
                gallery.resources.index = 0;
                gallery.resources.copied = None;
                cx.notify();
            }
        });
        Self {
            query,
            index: 0,
            copied: None,
            scope: theme::ONE_LIGHT,
            title: cx.new(|cx| InputState::new(window, cx).default_value("Semi Design")),
            _search: search,
        }
    }
}

struct Glyph {
    icon: IconName,
    name: SharedString,
    search: String,
}
static ICONS: LazyLock<Vec<Glyph>> = LazyLock::new(|| {
    IconName::ALL
        .iter()
        .map(|&icon| {
            let name = format!("{icon:?}");
            Glyph {
                icon,
                search: name.to_ascii_lowercase(),
                name: name.into(),
            }
        })
        .collect()
});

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
            Page::Icon => self.render_icons(cx),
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

    fn render_icons(&self, cx: &Context<Self>) -> Div {
        const PER_PAGE: usize = 24;
        let state = &self.resources;
        let query = state
            .query
            .read(cx)
            .value()
            .trim()
            .to_ascii_lowercase()
            .replace(['-', '_', ' '], "");
        let icons = ICONS
            .iter()
            .filter(|glyph| glyph.search.contains(&query))
            .collect::<Vec<_>>();
        let pages = icons.len().div_ceil(PER_PAGE).max(1);
        let index = state.index.min(pages - 1);
        let toolbar = h_flex()
            .w_full()
            .flex_wrap()
            .gap_2()
            .child(
                div().w(px(220.)).child(Filled::new(
                    Input::new(&state.query)
                        .id("icon-search")
                        .aria_label("搜索图标")
                        .cleanable(true),
                )),
            )
            .child(caption(format!("{} 个图标", icons.len()), cx))
            .child(
                Button::new("icon-prev")
                    .small()
                    .light(ButtonKind::Tertiary, cx)
                    .icon(IconName::ChevronLeft)
                    .accessibility_label("上一页")
                    .disabled(index == 0)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.resources.index = index.saturating_sub(1);
                        cx.notify();
                    })),
            )
            .child(caption(format!("{} / {pages}", index + 1), cx))
            .child(
                Button::new("icon-next")
                    .small()
                    .light(ButtonKind::Tertiary, cx)
                    .icon(IconName::ChevronRight)
                    .accessibility_label("下一页")
                    .disabled(index + 1 >= pages)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.resources.index = index + 1;
                        cx.notify();
                    })),
            );
        let message = state.copied.as_ref().map_or_else(
            || "点击图标复制名称".to_owned(),
            |name| format!("已复制 {name}"),
        );
        let t = cx.theme();
        let grid = h_flex()
            .w_full()
            .gap_2()
            .flex_wrap()
            .when(icons.is_empty(), |panel| {
                panel.child(caption("未找到匹配图标，请尝试其他关键字。", cx))
            })
            .children(
                icons
                    .into_iter()
                    .skip(index * PER_PAGE)
                    .take(PER_PAGE)
                    .map(|glyph| {
                        let name = glyph.name.clone();
                        BaseButton::new(format!("glyph-{name}"))
                            .w(px(134.))
                            .h(px(80.))
                            .rounded(t.radius_lg)
                            .flex_col()
                            .cursor_pointer()
                            .gap_3()
                            .accessibility_label(name.clone())
                            .bg(t.secondary)
                            .when(state.copied.as_ref() == Some(&name), |b| {
                                b.text_color(t.primary)
                            })
                            .hover(|s| s.bg(t.secondary_hover).text_color(t.primary))
                            .focus_visible(|s| s.border_1().border_color(t.ring))
                            .child(Icon::new(glyph.icon).with_size(px(22.)))
                            .child(
                                div()
                                    .max_w(px(120.))
                                    .text_ellipsis()
                                    .text_xs()
                                    .child(name.clone()),
                            )
                            .on_click(cx.listener(move |this, _, _, cx| {
                                cx.write_to_clipboard(ClipboardItem::new_string(name.to_string()));
                                this.resources.copied = Some(name.clone());
                                cx.notify();
                            }))
                    }),
            );
        v_flex()
            .p_3()
            .gap_3()
            .w_full()
            .child(toolbar)
            .child(
                caption(message.clone(), cx)
                    .id("glyph-status")
                    .test_support()
                    .role(Role::Status)
                    .aria_label(message),
            )
            .child(grid)
    }
}
