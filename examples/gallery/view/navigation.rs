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
    scroll::{Scrollbar, ScrollbarAxis},
    v_flex,
};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use gpui_semi::{
    Filled, NavigationItem, SemiIcon,
    styles::{Density, EMPHASIS},
};
use std::rc::Rc;

const MENU_INSET: Pixels = px(6.);
const ROW_PADDING: Pixels = px(12.);
const LABEL_SIZE: Pixels = px(14.);

// 每个条目同时生成路由、双语名称和窄栏图标，目录顺序与两种侧栏一致。
macro_rules! catalog {
    ($(($section:literal, $english:literal) => [$( $page:ident : $label:literal, $icon:ident $(, $alias:literal)?; )+])+) => {
        #[derive(Clone, Copy, PartialEq, Eq, Debug)]
        #[expect(clippy::enum_variant_names, reason = "保留上游 ContentPage、DrawerPage 等公开名称作为启动参数")]
        pub(crate) enum Page { $($( $page, )+)+ }

        impl Page {
            pub(crate) fn details(self) -> (&'static str, &'static str, IconName) {
                match self {
                    $($( Self::$page => ($label, stringify!($page), IconName::$icon), )+)+
                }
            }

            // 改名后仍可用原来的中文名称搜索或通过 --page 打开。
            fn matches_name(self, name: &str) -> bool {
                match self {
                    $($( Self::$page => matches!(name, $label $(| $alias)?), )+)+
                }
            }
        }

        pub(super) const SECTIONS: &[(&str, &str, &[Page])] = &[
            $(($section, $english, &[$( Page::$page, )+]),)+
        ];
    };
}

// 前 11 组与 Semi.Avalonia Demo 同序，额外示例集中在末尾。
catalog! {
    ("概览", "Overview") => [
        Overview: "概览", LayoutDashboard;
        AboutUs: "关于我们", Info, "关于";
    ]
    ("资源浏览器", "Resource Browser") => [
        Palette: "调色板", Palette;
        HighContrastTheme: "高对比度主题", Contrast, "高对比度";
        Variables: "变量", Variable, "主题变量";
        Icon: "图标", Shapes, "图标库";
    ]
    ("独立包", "Separate Pack") => [
        ColorPicker: "颜色选择器", Pipette;
        DataGrid: "数据表格", Table;
    ]
    ("基础", "Basic") => [
        TextBlock: "文本块", Type, "文本";
        SelectableTextBlock: "可选择文本块", ScanText, "可选文本";
        Border: "边框", SquareDashed, "边框容器";
        PathIcon: "路径图标", PenTool;
    ]
    ("按钮", "Button") => [
        Button: "按钮", MousePointerClick;
        HyperlinkButton: "超链接按钮", Link;
        CheckBox: "复选框", SquareCheck;
        RadioButton: "单选按钮", CircleDot;
        ToggleSwitch: "切换开关", ToggleRight;
    ]
    ("输入", "Input") => [
        TextBox: "文本框", TextCursorInput;
        AutoCompleteBox: "自动完成框", TextSearch, "自动补全";
        ComboBox: "组合框", SquareChevronDown;
        ButtonSpinner: "按钮微调器", ChevronsUpDown, "内容步进";
        NumericUpDown: "数字上下调节", ListOrdered, "数字输入";
        Slider: "滑块", SlidersHorizontal;
        ManagedFileChooser: "托管文件选择器", FolderOpen, "文件选择";
    ]
    ("日期/时间", "Date/Time") => [
        Calendar: "日历", Calendar, "内嵌日历";
        CalendarDatePicker: "日历日期选择器", CalendarRange, "日历输入";
        DatePicker: "日期选择器", CalendarDays;
        TimePicker: "时间选择器", Clock;
    ]
    ("导航", "Navigation") => [
        ContentPage: "内容页", FileText, "内容页面";
        CarouselPage: "轮播页", GalleryVerticalEnd, "轮播页面";
        DrawerPage: "抽屉页", PanelRightOpen, "抽屉布局";
        NavigationPage: "导航页", Route, "导航页面";
        TabbedPage: "选项卡页", PanelsTopLeft, "标签页面";
        TabControl: "选项卡控件", PanelTop;
        TabStrip: "选项卡条", GalleryHorizontal, "标签栏";
        TreeView: "树形视图", ListTree;
    ]
    ("展示", "Show") => [
        Carousel: "轮播", GalleryHorizontalEnd;
        PipsPager: "页码器", Ellipsis, "圆点分页";
        Expander: "展开器", PanelTopOpen, "折叠面板";
        Flyout: "弹出层", PanelBottomOpen, "浮出面板";
        HeaderedContentControl: "标题内容控件", PanelTopDashed, "标题容器";
        Label: "标签文本", Captions;
        ListBox: "列表框", List, "列表选择";
        SplitView: "分割视图", PanelLeft, "分栏";
        Tooltip: "工具提示", MessageCircle, "文字提示";
        TableView: "表格视图", TableProperties, "轻量表格";
    ]
    ("反馈", "Feedback") => [
        DataValidationErrors: "数据验证错误", ShieldAlert, "表单校验";
        Notification: "通知", Bell;
        ProgressBar: "进度条", LoaderCircle;
        RefreshContainer: "刷新容器", RefreshCw, "下拉刷新";
    ]
    ("其他", "Other") => [
        CommandBar: "命令栏", Command;
        GridSplitter: "网格分割器", Columns2, "分隔条";
        Menu: "菜单", Menu;
        ScrollViewer: "滚动视图", ScrollText, "滚动容器";
        ThemeVariantScope: "主题变体范围", Blend, "局部主题";
        WindowCustomizationsPage: "窗口自定义页", AppWindowMac, "窗口定制";
    ]
    ("GPUI 扩展", "GPUI Extensions") => [
        Tag: "标签", Tag;
        Badge: "徽章", BadgeCheck;
        Avatar: "头像", CircleUserRound;
        Alert: "提示", CircleAlert;
        Dialog: "对话框", AppWindow;
        Drawer: "抽屉", PanelRight;
        Popover: "气泡卡片", MessageSquare;
        DropdownMenu: "下拉菜单", SquareMenu;
    ]
}

impl Page {
    /// 启动参数按控件名精确匹配，避免把分类或搜索结果的第一项当作指定页面。
    pub(crate) fn from_key(key: &str) -> std::io::Result<Self> {
        let key = normalized(key);
        SECTIONS
            .iter()
            .flat_map(|(_, _, pages)| pages.iter().copied())
            .find(|page| page.matches_name(&key) || page.details().1.eq_ignore_ascii_case(&key))
            .ok_or_else(|| {
                std::io::Error::new(
                    std::io::ErrorKind::InvalidInput,
                    format!("--page 需要完整控件名，例如 Badge 或 徽章，收到「{key}」"),
                )
            })
    }

    pub(crate) fn title(self, english: bool) -> SharedString {
        let (name, key, _) = self.details();
        // 显示名称沿用 Demo 的拼写，路由名仍保持稳定。
        let key = match self {
            Self::AboutUs => "About Us",
            Self::Tooltip => "ToolTip",
            _ => key,
        };
        if english {
            return key.into();
        }
        // Label 和 Tag 都显示为「标签」，保留原启动参数「标签文本」和「标签」来区分。
        let name = if self == Self::Label { "标签" } else { name };
        format!("{name} {key}").into()
    }
}

pub(super) const SECTION_COUNT: usize = SECTIONS.len();

// 上游部分英文名称带空格，例如 About Us。搜索和启动参数接受两种拼写。
fn normalized(text: &str) -> String {
    text.split_whitespace()
        .collect::<String>()
        .to_ascii_lowercase()
}

pub(super) fn search_shortcut(cx: &App) -> Keystroke {
    Keystroke::parse_with_os("secondary-k", cx.platform_info().os).expect("有效的搜索快捷键")
}

fn filtered_sections(
    query: &str,
    english: bool,
) -> impl Iterator<Item = (usize, &'static str, Vec<Page>)> {
    let query = normalized(query);
    SECTIONS
        .iter()
        .enumerate()
        .filter_map(move |(index, &(name, key, pages))| {
            let show_all = query.is_empty()
                || normalized(name).contains(&query)
                || normalized(key).contains(&query);
            let items: Vec<_> = pages
                .iter()
                .copied()
                .filter(|page| {
                    show_all
                        || page.matches_name(&query)
                        || normalized(&page.title(false)).contains(&query)
                })
                .collect();
            (!items.is_empty()).then_some((index, if english { key } else { name }, items))
        })
}

pub(super) fn first_match(query: &str) -> Option<Page> {
    if query.trim().is_empty() {
        return None;
    }
    if let Ok(page) = Page::from_key(query) {
        return Some(page);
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

// 保留键盘焦点自动滚入视口的行为，滚动条只占选中行右侧的留白。
fn menu_list(content: impl IntoElement, handle: &ScrollHandle) -> Div {
    let list = div().relative().flex_1().min_h_0().child(content);
    Scrollbar::bind_scroll_parent(list, Rc::new(handle.clone()), ScrollbarAxis::Vertical).child(
        Scrollbar::vertical(handle).styles(|styles| {
            styles
                .track(|track| {
                    track
                        .width(px(8.))
                        .bg(transparent_black())
                        .border_color(transparent_black())
                })
                .thumb(|thumb| thumb.width(px(4.)).inset(px(1.)))
        }),
    )
}

impl Gallery {
    pub(super) fn menu_width(&self, window: &Window) -> Pixels {
        if self.menu_expanded {
            (window.viewport_size().width * 0.28).clamp(px(216.), px(300.))
        } else {
            px(56.)
        }
    }

    fn expanded_pages(&self, cx: &App) -> Vec<Page> {
        let query = self.menu_search.read(cx).value();
        let searching = !query.trim().is_empty();
        filtered_sections(&query, self.english_menu)
            .filter(|(i, _, _)| searching || !self.collapsed_sections[*i])
            .flat_map(|(_, _, pages)| pages)
            .collect()
    }

    /// 整个目录共用一个页面焦点，Tab 可直接离开目录。方向键按当前过滤结果移动。
    pub(super) fn navigate_menu(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let key = &event.keystroke;
        if key.modifiers.modified() || !matches!(key.key.as_str(), "up" | "down" | "home" | "end") {
            return;
        }
        let from_search = self.menu_expanded
            && matches!(key.key.as_str(), "up" | "down")
            && self
                .menu_search
                .read(cx)
                .focus_handle(cx)
                .is_focused(window);
        if !from_search && !self.menu_focus.is_focused(window) {
            return;
        }
        let pages: Vec<Page> = if self.menu_expanded {
            self.expanded_pages(cx)
        } else {
            icon_pages().map(|(page, _)| page).collect()
        };
        if pages.is_empty() {
            return;
        }
        let current = pages
            .iter()
            .position(|page| *page == self.page)
            .unwrap_or(0);
        let index = match key.key.as_str() {
            "up" if from_search => pages.len() - 1,
            "down" if from_search => 0,
            "up" => current.saturating_sub(1),
            "down" => (current + 1).min(pages.len() - 1),
            "home" => 0,
            _ => pages.len() - 1,
        };
        self.page = pages[index];
        self.menu_focus.focus(window, cx);
        self.reveal_menu_selection(cx);
        cx.stop_propagation();
        cx.notify();
    }

    pub(super) fn expand_menu(&mut self, cx: &App) {
        self.menu_expanded = true;
        self.reveal_menu_selection(cx);
    }

    pub(super) fn reveal_menu_selection(&self, cx: &App) {
        if !self.menu_expanded {
            if let Some(index) = icon_pages().position(|(page, _)| page == self.page) {
                self.icon_scroll.scroll_to_item(index);
            }
            return;
        }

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
        // 正文和底部工具保留焦点。展开后若没有可见页面，焦点回到搜索框。
        let in_controls = self.menu_controls.contains_focused(window, cx);
        if self.menu_expanded {
            if in_controls
                || self
                    .menu_search
                    .read(cx)
                    .focus_handle(cx)
                    .is_focused(window)
            {
                self.menu_focus.focus(window, cx);
            }
        } else if in_controls
            || (self.menu_focus.is_focused(window) && self.expanded_pages(cx).is_empty())
        {
            self.focus_menu_search(window, cx);
            return;
        }
        self.menu_expanded = !self.menu_expanded;
        self.reveal_menu_selection(cx);
        cx.notify();
    }

    pub(super) fn render_menu(&self, window: &Window, cx: &Context<Self>) -> Div {
        let width = self.menu_width(window);
        if !self.menu_expanded {
            return self.icon_menu(cx).w(width);
        }

        // 最小窗口也能完整显示最长的「展示」组，键盘按分组滚动时不会裁掉末项。
        let density = if window.viewport_size().height < px(560.) {
            Density::Compact
        } else {
            Density::Regular
        };
        // 扣除行内外留白和右侧 1px 分隔线，按实际字重判断是否需要提示。
        let padding = if width < px(240.) {
            px(8.)
        } else {
            ROW_PADDING
        };
        let text_width = width - (MENU_INSET + padding) * 2. - px(1.);
        let query = self.menu_search.read(cx).value();
        let searching = !query.trim().is_empty();
        let sections: Vec<_> = filtered_sections(&query, self.english_menu).collect();
        // 搜索或折叠隐藏当前页后，首个可见条目仍可通过 Tab 到达，不自动切页。
        let visible = sections
            .iter()
            .filter(|(i, _, _)| searching || !self.collapsed_sections[*i])
            .flat_map(|(_, _, pages)| pages.iter().copied());
        let tab_target = visible
            .clone()
            .find(|page| *page == self.page)
            .or_else(|| visible.into_iter().next());
        let theme = cx.theme();
        let muted = theme.muted_foreground;
        let search = Input::new(&self.menu_search)
            .id("menu-search")
            .aria_label("搜索演示或分类")
            .prefix(
                Icon::new(SemiIcon::Search)
                    .small()
                    .text_color(theme.sidebar_foreground),
            )
            .cleanable(true);
        let text_style = window.text_style();
        let menu_row = |page: Page| {
            let title = page.title(self.english_menu);
            let mut run = text_style.to_run(title.len());
            if page == self.page {
                run.font.weight = EMPHASIS;
            }
            let line = window
                .text_system()
                .shape_line(title.clone(), LABEL_SIZE, &[run], None);
            self.menu_item(page, title.clone(), Some(page) == tab_target, cx)
                .px(padding)
                .rounded(theme.radius)
                .text_size(LABEL_SIZE)
                .h(density.row_height())
                .when(line.width > text_width, |row| {
                    row.tooltip(title).tooltip_placement(Placement::Right)
                })
        };
        let list = v_flex()
            .size_full()
            .pt(px(2.))
            .pb(density.section_gap())
            .gap(density.section_gap())
            .id("menu-items")
            .track_focus(&self.menu_controls)
            .role(Role::Navigation)
            .aria_label("演示目录")
            .overflow_y_scroll()
            .track_scroll(&self.menu_scroll)
            .when(sections.is_empty(), |list| {
                list.child(
                    div()
                        .px_4()
                        .pt_3()
                        .text_color(muted)
                        .child("没有匹配的演示页面。"),
                )
            })
            .children(sections.into_iter().map(|(index, title, pages)| {
                // 搜索时临时展开匹配的分组，不改变用户原来的折叠状态。
                let expanded = searching || !self.collapsed_sections[index];
                let current = pages.contains(&self.page);
                v_flex()
                    .flex_shrink_0()
                    .px(MENU_INSET)
                    .pt(density.section_gap())
                    .child(self.section_header(index, title, searching, current, cx))
                    .when(expanded, |group| {
                        group.children(pages.into_iter().map(menu_row))
                    })
            }));

        v_flex()
            .w(width)
            .flex_shrink_0()
            .mb_2()
            .border_r_1()
            .border_color(cx.theme().sidebar_border)
            .child(div().flex_shrink_0().p_2().child(
                Filled::new(search).when(theme.sidebar != theme.background, |field| {
                    field.background(theme.background)
                }),
            ))
            .child(menu_list(list, &self.menu_scroll))
            .child(self.menu_footer(cx))
    }

    fn icon_menu(&self, cx: &Context<Self>) -> Div {
        let search = Button::new("menu-search-button")
            .ghost()
            .icon(SemiIcon::Search)
            .tooltip(format!(
                "搜索演示或分类  {}",
                Kbd::format(&search_shortcut(cx))
            ))
            .tooltip_placement(Placement::Right)
            .on_click(cx.listener(|this, _, window, cx| this.focus_menu_search(window, cx)));

        // 每个直接子项对应一个页面，分隔线随该组的第一项滚动。
        let icons = v_flex()
            .id("menu-icons")
            .role(Role::Navigation)
            .aria_label("演示目录")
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
                    .child(
                        self.menu_item(page, page.title(self.english_menu), page == self.page, cx)
                            .w_9()
                            .h_8(),
                    )
            }));
        v_flex()
            .flex_shrink_0()
            .mb_2()
            .border_r_1()
            .border_color(cx.theme().sidebar_border)
            .child(
                h_flex()
                    .h(px(48.))
                    .flex_shrink_0()
                    .justify_center()
                    .track_focus(&self.menu_controls)
                    .child(search),
            )
            .child(menu_list(icons, &self.icon_scroll).mt_0p5().mb_1())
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
            .h(px(20.))
            .px(MENU_INSET)
            .justify_between()
            .text_size(px(12.))
            .font_weight(FontWeight::BOLD)
            .text_color(cx.theme().muted_foreground)
            .child(title);
        if searching {
            return label.into_any_element();
        }

        Button::new(("menu-section", index))
            .ghost()
            .w_full()
            .h(px(20.))
            .px_0()
            .rounded(cx.theme().radius)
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
                    .when(collapsed, |row| {
                        row.child(Icon::new(IconName::ChevronRight).with_size(px(14.)))
                    }),
            )
            .on_click(cx.listener(move |this, _, _, cx| {
                this.collapsed_sections[index] = !this.collapsed_sections[index];
                cx.notify();
            }))
            .into_any_element()
    }

    fn menu_item(
        &self,
        page: Page,
        title: SharedString,
        tab_stop: bool,
        cx: &Context<Self>,
    ) -> Button {
        let (_, key, icon) = page.details();
        NavigationItem::new(key, icon, title)
            .show_icon(false)
            .selected(page == self.page)
            .collapsed(!self.menu_expanded)
            .into_button(cx)
            .tab_stop(tab_stop)
            .when(tab_stop, |button| button.track_focus(&self.menu_focus))
            .on_click(cx.listener(move |this, _, window, cx| {
                this.page = page;
                this.menu_focus.focus(window, cx);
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
            h_flex().h(px(48.)).px(MENU_INSET).justify_end()
        } else {
            v_flex().items_center().mx_2().py_1()
        };
        let tool = |id: &'static str, icon: SemiIcon| {
            Button::new(id)
                .ghost()
                .icon(icon)
                .when(self.menu_expanded, |button| button.size(px(36.)))
                .when(!self.menu_expanded, |button| {
                    button.tooltip_placement(Placement::Right)
                })
        };
        footer
            .flex_shrink_0()
            .child(
                tool("docs", SemiIcon::Globe)
                    .tooltip("Semi.Avalonia 文档")
                    .on_click(|_, _, cx| cx.open_url("https://docs.irihi.tech/semi")),
            )
            .child(
                tool("github", SemiIcon::GithubLogo)
                    .tooltip("Semi.Avalonia 示例源码")
                    .on_click(|_, _, cx| cx.open_url("https://github.com/irihitech/Semi.Avalonia/tree/main/demo/Semi.Avalonia.Demo")),
            )
            .child(
                tool("toggle-mode", if dark { SemiIcon::Moon } else { SemiIcon::Sun })
                    .tooltip(if dark { "切换到亮色" } else { "切换到暗色" })
                    .on_click(|_, _, cx| gpui_semi::toggle_mode(cx)),
            )
            .child(
                tool("menu-settings", SemiIcon::Menu)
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
