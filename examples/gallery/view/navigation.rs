//! 分类和控件名同时参与过滤。菜单仅列出 Gallery 已有的示例。

use super::Gallery;
use gpui_kit::assets::IconName;
use gpui_kit::component::{
    ActiveTheme as _, Icon, Placement, Sizable as _, Theme, ThemeMode,
    button::{Button, ButtonVariants as _},
    h_flex,
    input::Input,
    kbd::Kbd,
    menu::{DropdownMenu as _, PopupMenuItem},
    scroll::ScrollableElement as _,
    v_flex,
};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use gpui_semi::{
    Filled, NavigationItem,
    styles::{Density, EMPHASIS},
};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Page {
    Palette,
    Button,
    CheckBox,
    RadioButton,
    ToggleSwitch,
    TextBox,
    ComboBox,
    Slider,
    TabControl,
    Tag,
    Badge,
    Avatar,
    Alert,
    ProgressBar,
    Notification,
}

impl Page {
    fn details(self) -> (&'static str, &'static str, IconName) {
        match self {
            Self::Palette => ("调色板", "Palette", IconName::Palette),
            Self::Button => ("按钮", "Button", IconName::MousePointerClick),
            Self::CheckBox => ("复选框", "CheckBox", IconName::SquareCheck),
            Self::RadioButton => ("单选按钮", "RadioButton", IconName::CircleDot),
            Self::ToggleSwitch => ("切换开关", "ToggleSwitch", IconName::ToggleRight),
            Self::TextBox => ("文本框", "TextBox", IconName::TextCursorInput),
            Self::ComboBox => ("组合框", "ComboBox", IconName::SquareChevronDown),
            Self::Slider => ("滑块", "Slider", IconName::SlidersHorizontal),
            Self::TabControl => ("选项卡控件", "TabControl", IconName::PanelTop),
            Self::Tag => ("标签", "Tag", IconName::Tag),
            Self::Badge => ("徽章", "Badge", IconName::BadgeCheck),
            Self::Avatar => ("头像", "Avatar", IconName::CircleUserRound),
            Self::Alert => ("提示", "Alert", IconName::CircleAlert),
            Self::ProgressBar => ("进度条", "ProgressBar", IconName::LoaderCircle),
            Self::Notification => ("通知", "Notification", IconName::Bell),
        }
    }

    pub(super) fn title(self, english: bool) -> SharedString {
        let (name, key, _) = self.details();
        if english {
            return key.into();
        }
        format!("{name} {key}").into()
    }
}

const SECTIONS: &[(&str, &str, &[Page])] = &[
    ("资源浏览器", "Resource Browser", &[Page::Palette]),
    (
        "按钮",
        "Button",
        &[
            Page::Button,
            Page::CheckBox,
            Page::RadioButton,
            Page::ToggleSwitch,
        ],
    ),
    (
        "输入",
        "Input",
        &[Page::TextBox, Page::ComboBox, Page::Slider],
    ),
    ("导航", "Navigation", &[Page::TabControl]),
    ("展示", "Display", &[Page::Tag, Page::Badge, Page::Avatar]),
    (
        "反馈",
        "Feedback",
        &[Page::Alert, Page::Notification, Page::ProgressBar],
    ),
];

pub(super) const SECTION_COUNT: usize = SECTIONS.len();

pub(super) fn search_shortcut(cx: &App) -> Keystroke {
    Keystroke::parse_with_os("secondary-k", cx.platform_info().os).expect("有效的搜索快捷键")
}

fn filtered_sections(
    query: &str,
    english: bool,
) -> impl Iterator<Item = (usize, &'static str, Vec<Page>)> {
    let query = query.trim().to_ascii_lowercase();
    SECTIONS
        .iter()
        .enumerate()
        .filter_map(move |(index, &(name, key, pages))| {
            let show_all = name.contains(&query) || key.to_ascii_lowercase().contains(&query);
            let items: Vec<_> = pages
                .iter()
                .copied()
                .filter(|page| show_all || page.title(false).to_ascii_lowercase().contains(&query))
                .collect();
            (!items.is_empty()).then_some((index, if english { key } else { name }, items))
        })
}

pub(super) fn first_match(query: &str) -> Option<Page> {
    if query.trim().is_empty() {
        return None;
    }
    let (_, _, pages) = filtered_sections(query, false).next()?;
    pages.first().copied()
}

// 窄栏不显示分组标题和搜索条件，始终按原顺序提供全部入口。
fn icon_pages() -> impl Iterator<Item = (Page, bool)> {
    SECTIONS
        .iter()
        .enumerate()
        .flat_map(|(group, &(_, _, pages))| {
            pages
                .iter()
                .enumerate()
                .map(move |(index, &page)| (page, group > 0 && index == 0))
        })
}

impl Gallery {
    fn expand_menu(&mut self, cx: &App) {
        self.menu_expanded = true;
        // 完整菜单按分组滚动。保留原来的过滤和折叠状态，只定位可见的分组。
        let query = self.menu_search.read(cx).value();
        if let Some(index) = filtered_sections(&query, self.english_menu)
            .position(|(_, _, pages)| pages.contains(&self.page))
        {
            self.menu_scroll.scroll_to_item(index);
        }
    }

    pub(super) fn focus_menu_search(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.expand_menu(cx);
        self.menu_search.update(cx, |state, cx| {
            state.focus(window, cx);
            state.select_all(window, cx);
        });
        cx.notify();
    }

    pub(super) fn toggle_menu(
        &mut self,
        _: &ClickEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.menu_expanded {
            self.menu_expanded = false;
            if let Some(index) = icon_pages().position(|(page, _)| page == self.page) {
                self.icon_scroll.scroll_to_item(index);
            }
        } else {
            self.expand_menu(cx);
        }
        window.blur(cx);
        cx.notify();
    }

    pub(super) fn render_menu(&self, window: &Window, cx: &Context<Self>) -> Div {
        if !self.menu_expanded {
            return self.icon_menu(cx);
        }

        // 窗口较矮时只收紧行高和组间距，文字和图标大小保持不变。
        let density = if window.viewport_size().height < px(812.) {
            Density::Compact
        } else {
            Density::Regular
        };
        let query = self.menu_search.read(cx).value();
        let searching = !query.trim().is_empty();
        let mut sections = filtered_sections(&query, self.english_menu).peekable();
        let empty = sections.peek().is_none();
        let theme = cx.theme();
        let muted = theme.muted_foreground;
        let search = Input::new(&self.menu_search)
            .id("menu-search")
            .aria_label("搜索组件或分类")
            .prefix(Icon::new(IconName::Search).small().text_color(muted))
            .cleanable(true)
            .when(query.is_empty(), |input| {
                input.suffix(Kbd::new(search_shortcut(cx)).outline().rounded(px(4.)))
            });
        let list = v_flex()
            .size_full()
            .py_1()
            .gap(density.section_gap())
            .id("menu-items")
            .overflow_y_scroll()
            .track_scroll(&self.menu_scroll)
            .when(empty, |list| {
                list.child(
                    v_flex()
                        .items_center()
                        .gap_2()
                        .py_6()
                        .text_color(muted)
                        .child(Icon::new(IconName::SearchX).with_size(px(20.)))
                        .child("未找到匹配的组件")
                        .child(div().text_xs().child("按 Esc 清空搜索")),
                )
            })
            .children(sections.map(|(index, title, pages)| {
                // 搜索时临时展开匹配的分组，不改变用户原来的折叠状态。
                let expanded = searching || !self.collapsed_sections[index];
                let current = pages.contains(&self.page);
                v_flex()
                    .flex_shrink_0()
                    .px(px(10.))
                    .child(self.section_header(index, title, searching, current, cx))
                    .when(expanded, |group| {
                        group.children(
                            pages
                                .into_iter()
                                .map(|page| self.menu_item(page, cx).h(density.row_height())),
                        )
                    })
            }));

        v_flex()
            .w(relative(0.26))
            .max_w(px(264.))
            .min_w(px(216.))
            .flex_shrink_0()
            .mb_2()
            .border_r_1()
            .border_color(cx.theme().sidebar_border)
            .child(div().flex_shrink_0().px(px(10.)).py_1().child(
                Filled::new(search).when(theme.sidebar != theme.background, |field| {
                    field.background(theme.background)
                }),
            ))
            .child(
                div()
                    .relative()
                    .flex_1()
                    .min_h_0()
                    .mb(density.section_gap())
                    .child(list)
                    .vertical_scrollbar(&self.menu_scroll),
            )
            .child(self.menu_footer(cx))
    }

    fn icon_menu(&self, cx: &Context<Self>) -> Div {
        let search = Button::new("menu-search-button")
            .ghost()
            .icon(IconName::Search)
            .tooltip(format!(
                "搜索组件或分类  {}",
                Kbd::format(&search_shortcut(cx))
            ))
            .tooltip_placement(Placement::Right)
            .on_click(cx.listener(|this, _, window, cx| this.focus_menu_search(window, cx)));

        // 每个直接子项对应一个页面，分隔线随该组的第一项滚动。
        let icons = v_flex()
            .id("menu-icons")
            .size_full()
            .overflow_y_scroll()
            .track_scroll(&self.icon_scroll)
            .children(icon_pages().map(|(page, separator)| {
                v_flex()
                    .flex_shrink_0()
                    .items_center()
                    .py(px(1.))
                    .when(separator, |row| {
                        row.child(div().my_1().w_5().h(px(1.)).bg(cx.theme().sidebar_border))
                    })
                    .child(self.menu_item(page, cx).w_9().h_8())
            }));
        v_flex()
            .w(px(56.))
            .flex_shrink_0()
            .mb_2()
            .border_r_1()
            .border_color(cx.theme().sidebar_border)
            .child(
                h_flex()
                    .h(px(40.))
                    .flex_shrink_0()
                    .justify_center()
                    .child(search),
            )
            .child(
                div()
                    .relative()
                    .flex_1()
                    .min_h_0()
                    .mt_0p5()
                    .mb_1()
                    .child(icons)
                    .vertical_scrollbar(&self.icon_scroll),
            )
            .child(self.menu_footer(cx))
    }

    fn section_header(
        &self,
        index: usize,
        title: &'static str,
        searching: bool,
        current: bool,
        cx: &Context<Self>,
    ) -> AnyElement {
        let collapsed = self.collapsed_sections[index];
        let label = h_flex()
            .w_full()
            .h(px(24.))
            .px_2()
            .justify_between()
            .text_xs()
            .font_weight(EMPHASIS)
            .text_color(cx.theme().muted_foreground)
            .child(title);
        if searching {
            return label.into_any_element();
        }

        let chevron = if collapsed {
            IconName::ChevronRight
        } else {
            IconName::ChevronDown
        };
        Button::new(("menu-section", index))
            .ghost()
            .w_full()
            .h(px(24.))
            .px_0()
            .rounded(cx.theme().radius_lg)
            .aria_expanded(!collapsed)
            .accessibility_label(if self.english_menu {
                format!("{title} group")
            } else {
                format!("{title}分组")
            })
            .child(
                label
                    .when(collapsed && current, |label| {
                        label.text_color(cx.theme().primary)
                    })
                    .child(Icon::new(chevron).with_size(px(14.))),
            )
            .on_click(cx.listener(move |this, _, _, cx| {
                this.collapsed_sections[index] = !this.collapsed_sections[index];
                cx.notify();
            }))
            .into_any_element()
    }

    fn menu_item(&self, page: Page, cx: &Context<Self>) -> Button {
        let (name, key, icon) = page.details();
        let label = if self.english_menu { key } else { name };
        NavigationItem::new(key, icon, label)
            .when(!self.english_menu, |item| item.suffix(key))
            .selected(page == self.page)
            .collapsed(!self.menu_expanded)
            .into_button(cx)
            .on_click(cx.listener(move |this, _, _, cx| {
                this.page = page;
                cx.notify();
            }))
    }

    fn menu_footer(&self, cx: &Context<Self>) -> Div {
        let dark = cx.theme().is_dark();
        let english = self.english_menu;
        let gallery = cx.entity();
        let anchor = if self.menu_expanded {
            Anchor::BottomRight
        } else {
            Anchor::BottomLeft
        };

        let footer = if self.menu_expanded {
            h_flex().mx(px(10.)).py_2().gap_1()
        } else {
            v_flex().items_center().mx_2().py_1()
        };
        let tool = |id: &'static str, icon: IconName| {
            Button::new(id)
                .ghost()
                .icon(icon)
                .when(!self.menu_expanded, |button| {
                    button.tooltip_placement(Placement::Right)
                })
        };
        footer
            .flex_shrink_0()
            .border_t_1()
            .border_color(cx.theme().sidebar_border)
            .text_color(cx.theme().muted_foreground)
            .child(
                tool("docs", IconName::BookOpen)
                    .tooltip("Semi.Avalonia 文档")
                    .on_click(|_, _, cx| cx.open_url("https://docs.irihi.tech/semi")),
            )
            .child(
                tool("github", IconName::Github)
                    .tooltip("Semi.Avalonia 示例源码")
                    .on_click(|_, _, cx| cx.open_url("https://github.com/irihitech/Semi.Avalonia/tree/main/demo/Semi.Avalonia.Demo")),
            )
            .when(self.menu_expanded, |footer| footer.child(div().flex_1()))
            .child(
                tool("toggle-mode", if dark { IconName::Moon } else { IconName::Sun })
                    .tooltip(if dark { "切换到亮色" } else { "切换到暗色" })
                    .on_click(|_, _, cx| gpui_semi::toggle_mode(cx)),
            )
            .child(
                tool("menu-settings", IconName::Settings)
                    .tooltip("主题与菜单语言")
                    .dropdown_menu_with_anchor(anchor, move |menu, _, _| {
                        let gallery = gallery.clone();
                        menu.label("明暗模式")
                            .item(PopupMenuItem::new("亮色").checked(!dark)
                                .on_click(|_, _, cx| Theme::change(ThemeMode::Light, None, cx)))
                            .item(PopupMenuItem::new("暗色").checked(dark)
                                .on_click(|_, _, cx| Theme::change(ThemeMode::Dark, None, cx)))
                            .separator()
                            .item(PopupMenuItem::new("仅显示英文名称").checked(english)
                                .on_click(move |_, _, cx| gallery.update(cx, |this, cx| {
                                    this.english_menu = !this.english_menu;
                                    cx.notify();
                                })))
                    }),
            )
    }
}
