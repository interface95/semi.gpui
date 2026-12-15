//! 图标浏览器独立管理过滤、翻页和复制状态。图标资源由各自的库提供。
use gpui_kit::assets::IconName;
use gpui_kit::base::{Button as BaseButton, TestSupportExt as _};
use gpui_kit::component::{
    ActiveTheme as _, Disableable as _, Icon, Sizable as _,
    button::{Button, ButtonVariants as _},
    h_flex,
    input::{Input, InputEvent, InputState},
    menu::{DropdownMenu as _, PopupMenuItem},
    scroll::ScrollableElement as _,
    tab::{Tab, TabBar, TabVariant},
    tooltip::Tooltip,
    v_flex,
};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use gpui_semi::{Filled, SemiIcon, SemiIconStyle};
use std::sync::LazyLock;

const PER_PAGE: usize = 24;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Filter {
    All,
    Semi,
    Style(SemiIconStyle),
    Lucide,
}

const TABS: [(Filter, &str); 6] = [
    (Filter::All, "全部"),
    (Filter::Semi, "Semi"),
    (Filter::Style(SemiIconStyle::Fill), "填充"),
    (Filter::Style(SemiIconStyle::Stroked), "描边"),
    (Filter::Style(SemiIconStyle::Ai), "AI"),
    (Filter::Lucide, "Lucide"),
];

#[derive(Clone, Copy)]
enum Symbol {
    Semi(SemiIcon),
    Lucide(IconName),
}

struct Glyph {
    symbol: Symbol,
    key: SharedString,
    search: String,
}

fn normalized(text: &str) -> String {
    text.to_ascii_lowercase().replace(['-', '_', ' ', ':'], "")
}

impl Glyph {
    fn new(symbol: Symbol) -> Self {
        let key: SharedString = match symbol {
            Symbol::Semi(icon) => icon.key().into(),
            Symbol::Lucide(icon) => format!("{icon:?}").into(),
        };
        Self {
            symbol,
            search: normalized(&key),
            key,
        }
    }

    fn matches(&self, filter: Filter, category: Option<&str>, query: &str) -> bool {
        let included = match self.symbol {
            Symbol::Lucide(_) => {
                category.is_none() && matches!(filter, Filter::All | Filter::Lucide)
            }
            Symbol::Semi(icon) => {
                (matches!(filter, Filter::All | Filter::Semi)
                    || filter == Filter::Style(icon.style()))
                    && category.is_none_or(|category| icon.category() == category)
            }
        };
        included && self.search.contains(query)
    }

    fn copy_text(&self, resource_key: bool) -> SharedString {
        match self.symbol {
            Symbol::Semi(icon) if !resource_key => format!("SemiIcon::{}", icon.name()).into(),
            _ => self.key.clone(),
        }
    }
}

// 只索引名字。当前页才构造图标，主题切换时重新从上下文取色。
static GLYPHS: LazyLock<Vec<Glyph>> = LazyLock::new(|| {
    SemiIcon::ALL
        .iter()
        .copied()
        .map(Symbol::Semi)
        .chain(IconName::ALL.iter().copied().map(Symbol::Lucide))
        .map(Glyph::new)
        .collect()
});

pub(super) struct IconBrowser {
    query: Entity<InputState>,
    applied_query: SharedString,
    tab: usize,
    category: Option<&'static str>,
    matches: Vec<&'static Glyph>,
    page: usize,
    scroll: ScrollHandle,
    copied: Option<(&'static Glyph, SharedString)>,
    _search: Subscription,
}

impl IconBrowser {
    pub(super) fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let query = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder("搜索图标名或资源键")
                .clean_on_escape()
        });
        let search = cx.subscribe(&query, |_, _, event: &InputEvent, cx| {
            if let InputEvent::Change = event {
                cx.notify();
            }
        });
        Self {
            query,
            applied_query: SharedString::default(),
            tab: 0,
            category: None,
            matches: GLYPHS.iter().collect(),
            page: 0,
            scroll: ScrollHandle::new(),
            copied: None,
            _search: search,
        }
    }

    fn filter(&mut self) {
        let query = normalized(self.applied_query.trim());
        let filter = TABS[self.tab].0;
        self.matches.clear();
        self.matches.extend(
            GLYPHS
                .iter()
                .filter(|glyph| glyph.matches(filter, self.category, &query)),
        );
        self.show_page(0);
    }

    fn show_page(&mut self, page: usize) {
        self.page = page;
        self.copied = None;
        self.scroll.set_offset(Point::default());
    }

    fn category_picker(&self, cx: &Context<Self>) -> Option<impl IntoElement> {
        let filter = TABS[self.tab].0;
        if matches!(filter, Filter::Lucide | Filter::Style(SemiIconStyle::Ai)) {
            return None;
        }
        let category = self.category;
        let browser = cx.entity();
        let button = Button::new("icon-category")
            .ghost()
            .label(category.unwrap_or("全部分类"))
            .dropdown_caret(true)
            .dropdown_menu_with_anchor(Anchor::TopLeft, move |mut menu, _, _| {
                menu = menu.scrollable(true).max_h(px(260.));
                let categories = SemiIcon::CATEGORIES
                    .iter()
                    .copied()
                    .filter(|name| match filter {
                        Filter::Style(style) => SemiIcon::ALL
                            .iter()
                            .any(|icon| icon.style() == style && icon.category() == *name),
                        _ => true,
                    });
                for selection in std::iter::once(None).chain(categories.map(Some)) {
                    let browser = browser.clone();
                    menu = menu.item(
                        PopupMenuItem::new(selection.unwrap_or("全部分类"))
                            .checked(category == selection)
                            .on_click(move |_, _, cx| {
                                browser.update(cx, |this, cx| {
                                    this.category = selection;
                                    this.filter();
                                    cx.notify();
                                })
                            }),
                    );
                }
                menu
            });
        Some(button)
    }

    fn toolbar(&self, cx: &Context<Self>) -> Div {
        let pages = self.matches.len().div_ceil(PER_PAGE).max(1);
        let search = Input::new(&self.query)
            .id("icon-search")
            .aria_label("搜索图标")
            .prefix(Icon::new(SemiIcon::Search).small())
            .cleanable(true);
        h_flex()
            .w_full()
            .gap_2()
            .flex_shrink_0()
            .child(
                div()
                    .min_w_0()
                    .flex_1()
                    .max_w(px(360.))
                    .child(Filled::new(search)),
            )
            .children(self.category_picker(cx))
            .child(
                Button::new("icon-prev")
                    .ml_auto()
                    .small()
                    .ghost()
                    .icon(SemiIcon::ChevronLeft)
                    .accessibility_label("上一页")
                    .disabled(self.page == 0)
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.show_page(this.page.saturating_sub(1));
                        cx.notify();
                    })),
            )
            .child(
                div()
                    .text_sm()
                    .text_color(cx.theme().muted_foreground)
                    .child(format!("{} / {pages}", self.page + 1)),
            )
            .child(
                Button::new("icon-next")
                    .small()
                    .ghost()
                    .icon(SemiIcon::ChevronRight)
                    .accessibility_label("下一页")
                    .disabled(self.page + 1 >= pages)
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.show_page(this.page + 1);
                        cx.notify();
                    })),
            )
    }

    fn tile(&self, glyph: &'static Glyph, cx: &Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        let (icon, label) = match glyph.symbol {
            Symbol::Semi(icon) => (Icon::new(icon), icon.name().into()),
            Symbol::Lucide(icon) => (Icon::new(icon), glyph.key.clone()),
        };
        let copied = self
            .copied
            .as_ref()
            .is_some_and(|(last, _)| last.key == glyph.key);
        BaseButton::new(format!("glyph-{}", glyph.key))
            .w_full()
            .min_w_0()
            .h(px(104.))
            .flex_col()
            .gap_3()
            .px_2()
            .cursor_pointer()
            .rounded(theme.radius_lg)
            .border_1()
            .border_color(theme.border)
            .accessibility_label(glyph.key.clone())
            .tooltip(move |window, cx| {
                let label = match glyph.symbol {
                    Symbol::Semi(icon) => {
                        format!("SemiIcon::{} · {}", icon.name(), icon.category())
                    }
                    Symbol::Lucide(_) => format!("Lucide · {}", glyph.key),
                };
                Tooltip::new(label).build(window, cx)
            })
            .when_else(
                copied,
                |tile| {
                    tile.bg(theme.sidebar_primary)
                        .text_color(theme.sidebar_primary_foreground)
                },
                |tile| tile.hover(|s| s.bg(theme.secondary_hover).text_color(theme.primary)),
            )
            .focus_visible(|s| s.border_color(theme.ring))
            .child(icon.with_size(px(28.)))
            .child(
                div()
                    .w_full()
                    .text_center()
                    .text_xs()
                    .text_ellipsis()
                    .child(label),
            )
            .on_click(cx.listener(move |this, event: &ClickEvent, _, cx| {
                let value = glyph.copy_text(event.modifiers().shift);
                cx.write_to_clipboard(ClipboardItem::new_string(value.to_string()));
                this.copied = Some((glyph, value));
                cx.notify();
            }))
    }
}

impl Render for IconBrowser {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // 读取当前输入值，避免事件队列尚未清空时仍绘制上一次的结果。
        let query = self.query.read(cx).value();
        if query != self.applied_query {
            self.applied_query = query;
            self.filter();
        }
        let count = format!("{} 个图标", self.matches.len());
        let title = self.copied.as_ref().map_or_else(
            || {
                if TABS[self.tab].0 == Filter::Lucide {
                    "点击复制 Lucide 名称".to_owned()
                } else {
                    "点击复制名称，按住 Shift 点击复制 Semi 资源键".to_owned()
                }
            },
            |(_, value)| format!("已复制 {value}"),
        );
        let tabs = TabBar::new("icon-tabs")
            .with_variant(TabVariant::Underline)
            .selected_index(self.tab)
            .children(TABS.map(|(_, label)| Tab::new().label(label)))
            .on_click(cx.listener(|this, index: &usize, _, cx| {
                this.tab = *index;
                this.category = None;
                this.filter();
                cx.notify();
            }));
        let columns = match window.viewport_size().width {
            w if w < px(900.) => 3,
            w if w < px(1140.) => 4,
            w if w < px(1520.) => 6,
            _ => 8,
        };
        let grid = div()
            .grid()
            .grid_cols(columns)
            .w_full()
            .gap(px(10.))
            .children(
                self.matches
                    .iter()
                    .skip(self.page * PER_PAGE)
                    .take(PER_PAGE)
                    .map(|glyph| self.tile(glyph, cx)),
            );
        let results = v_flex()
            .size_full()
            .id("icon-results")
            .overflow_y_scroll()
            .track_scroll(&self.scroll)
            .pr_3()
            .when(self.matches.is_empty(), |list| {
                list.child(
                    div()
                        .text_center()
                        .py_8()
                        .text_color(cx.theme().muted_foreground)
                        .child("未找到匹配图标，请尝试其他关键字。"),
                )
            })
            .child(grid.flex_shrink_0());
        v_flex()
            .size_full()
            .pt_4()
            .pl_4()
            .pr_1()
            .gap_3()
            .child(div().pr_3().child(self.toolbar(cx)))
            .child(div().pr_3().child(tabs))
            .child(
                h_flex()
                    .gap_3()
                    .pr_3()
                    .flex_shrink_0()
                    .text_xs()
                    .text_color(cx.theme().muted_foreground)
                    .child(
                        div()
                            .id("icon-count")
                            .test_support()
                            .role(Role::Status)
                            .aria_label(count.clone())
                            .child(count),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .text_ellipsis()
                            .text_right()
                            .child(title.clone())
                            .id("glyph-status")
                            .test_support()
                            .role(Role::Status)
                            .aria_label(title),
                    ),
            )
            .child(
                div()
                    .relative()
                    .flex_1()
                    .min_h_0()
                    .child(results)
                    .vertical_scrollbar(&self.scroll),
            )
    }
}
