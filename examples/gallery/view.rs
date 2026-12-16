//! Semi.Avalonia 风格的组件展示窗口。

#[path = "view/buttons.rs"]
mod buttons;
#[path = "view/choices.rs"]
mod choices;
#[path = "view/chooser.rs"]
mod chooser;
#[path = "view/collections.rs"]
mod collections;
#[path = "view/feedback.rs"]
mod feedback;
#[path = "view/fields.rs"]
mod fields;
#[path = "view/forms.rs"]
mod forms;
#[path = "view/grid.rs"]
mod grid;
#[path = "view/identity.rs"]
mod identity;
#[path = "view/layout.rs"]
mod layout;
#[path = "view/modals.rs"]
mod modals;
#[path = "view/navigation.rs"]
mod navigation;
#[path = "view/overlays.rs"]
mod overlays;
#[path = "view/palette.rs"]
mod palette;
#[path = "view/pickers.rs"]
mod pickers;
#[path = "view/ranges.rs"]
mod ranges;
#[path = "view/resources.rs"]
mod resources;
#[path = "view/samples.rs"]
mod samples;
#[path = "view/selectors.rs"]
mod selectors;
#[path = "view/slides.rs"]
mod slides;
#[path = "view/tabs.rs"]
mod tabs;
#[path = "view/tags.rs"]
mod tags;
#[path = "view/themes.rs"]
mod themes;
#[path = "view/toggles.rs"]
mod toggles;
#[path = "view/type_samples.rs"]
mod type_samples;

pub(crate) use navigation::Page;
pub(crate) use themes::init_theme;

use gpui_kit::base::TestSupportExt as _;
use gpui_kit::component::{
    ActiveTheme as _, IconName, StyledExt as _, TitleBar, WindowExt as _,
    button::{Button, ButtonVariants as _},
    h_flex,
    input::{InputEvent, InputState},
    scroll::ScrollableElement as _,
    v_flex,
};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use std::collections::HashMap;

pub struct Gallery {
    page: Page,
    menu_focus: FocusHandle,
    menu_controls: FocusHandle,
    menu_expanded: bool,
    menu_scroll: ScrollHandle,
    icon_scroll: ScrollHandle,
    collapsed_sections: [bool; navigation::SECTION_COUNT],
    menu_search: Entity<InputState>,
    english_menu: bool,
    // 同一组的按钮可以分别切换。None 表示三态按钮的中间状态。
    toggles: HashMap<(&'static str, usize), Option<bool>>,
    palette: palette::Palette,
    fields: fields::Fields,
    identity: identity::Identity,
    modals: modals::Modals,
    overlays: overlays::Overlays,
    pickers: pickers::Pickers,
    grid: grid::Grid,
    resources: resources::Resources,
    type_samples: type_samples::TypeSamples,
    chooser: chooser::Chooser,
    slides: slides::Slides,
    selectors: selectors::Selectors,
    forms: forms::Forms,
    collections: collections::Collections,
    layout: layout::Layout,
    ranges: ranges::Ranges,
    choices: choices::Choices,
    switches: toggles::Switches,
    tabs: tabs::Tabs,
    tags: tags::Tags,
    feedback: feedback::Feedback,
    loading: bool,
    _subscriptions: Vec<Subscription>,
}

impl Gallery {
    pub(crate) fn new(page: Page, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let menu_search = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder("搜索演示或分类")
                .clean_on_escape()
        });
        let window_handle = window.window_handle();
        let shortcut = navigation::search_shortcut(cx);
        let mut height = window.viewport_size().height;
        let subscriptions = vec![
            // 只有高度变化才重新定位，平时保留用户手动滚动的位置。
            cx.observe_window_bounds(window, move |this, window, cx| {
                let new_height = window.viewport_size().height;
                if height != new_height {
                    height = new_height;
                    this.reveal_menu_selection(cx);
                    cx.notify();
                }
            }),
            // 收起侧栏或窗口没有焦点控件时也能唤起搜索，已绑定的快捷键优先。
            cx.observe_keystrokes(move |this, event, window, cx| {
                if window.window_handle() != window_handle
                    || event.action.is_some()
                    || event.keystroke.key != shortcut.key
                    || event.keystroke.modifiers != shortcut.modifiers
                    || window.has_active_dialog(cx)
                    || window.has_active_sheet(cx)
                {
                    return;
                }

                this.focus_menu_search(window, cx);
            }),
            cx.subscribe(
                &menu_search,
                |this, input, event: &InputEvent, cx| match event {
                    InputEvent::Change => {
                        if input.read(cx).value().trim().is_empty() {
                            this.reveal_menu_selection(cx);
                        } else {
                            this.menu_scroll.scroll_to_item(0);
                        }
                        cx.notify();
                    }
                    InputEvent::PressEnter { .. } => {
                        let query = input.read(cx).value();
                        if let Some(page) = navigation::first_match(&query) {
                            this.page = page;
                            this.reveal_menu_selection(cx);
                            cx.notify();
                        }
                    }
                    _ => {}
                },
            ),
        ];

        let gallery = Self {
            page,
            menu_focus: cx.focus_handle(),
            menu_controls: cx.focus_handle().tab_stop(false),
            menu_expanded: true,
            menu_scroll: ScrollHandle::new(),
            icon_scroll: ScrollHandle::new(),
            collapsed_sections: [false; navigation::SECTION_COUNT],
            menu_search,
            english_menu: false,
            toggles: HashMap::new(),
            palette: palette::Palette::default(),
            fields: fields::Fields::new(window, cx),
            identity: identity::Identity::default(),
            modals: modals::Modals::new(window, cx),
            overlays: overlays::Overlays::default(),
            pickers: pickers::Pickers::new(window, cx),
            grid: grid::Grid::new(window, cx),
            resources: resources::Resources::new(window, cx),
            type_samples: type_samples::TypeSamples::new(window, cx),
            chooser: chooser::Chooser::new(window, cx),
            slides: slides::Slides::new(window, cx),
            selectors: selectors::Selectors::new(window, cx),
            forms: forms::Forms::new(window, cx),
            collections: collections::Collections::new(window, cx),
            layout: layout::Layout::new(window, cx),
            ranges: ranges::Ranges::new(cx),
            choices: choices::Choices::default(),
            switches: toggles::Switches::default(),
            tabs: tabs::Tabs::default(),
            tags: tags::Tags::default(),
            feedback: feedback::Feedback::default(),
            loading: false,
            _subscriptions: subscriptions,
        };
        gallery.reveal_menu_selection(cx);
        gallery
    }

    fn scroll_page(&self, content: impl IntoElement) -> Div {
        div().flex_1().min_w_0().min_h_0().child(
            v_flex()
                .size_full()
                .p_3()
                .overflow_y_scrollbar()
                .id(("gallery-page", self.page as usize))
                .child(content),
        )
    }

    fn page_header(&self, cx: &Context<Self>) -> Div {
        let title = self.page.title(self.english_menu);
        h_flex()
            .h(px(48.))
            .flex_shrink_0()
            .gap_2()
            .px_2()
            .pt(px(1.))
            .border_b_1()
            .border_color(cx.theme().border)
            .child(
                Button::new("menu-toggle")
                    .ghost()
                    .icon(if self.menu_expanded {
                        IconName::PanelLeftClose
                    } else {
                        IconName::PanelLeftOpen
                    })
                    .aria_expanded(self.menu_expanded)
                    .tooltip(if self.menu_expanded {
                        "收起为图标栏"
                    } else {
                        "展开菜单"
                    })
                    .on_click(cx.listener(Self::toggle_menu)),
            )
            .child(
                div()
                    .id("page-title")
                    .test_support()
                    .role(Role::Heading)
                    .aria_label(title.clone())
                    .flex_1()
                    .min_w_0()
                    .text_ellipsis()
                    .text_base()
                    .font_semibold()
                    .child(title),
            )
            .child(themes::picker(cx))
    }
}

impl Render for Gallery {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        v_flex()
            .size_full()
            .on_key_down(cx.listener(Self::navigate_menu))
            .bg(cx.theme().background)
            .text_color(cx.theme().foreground)
            .text_sm()
            // 保留 macOS 红绿灯和原生拖动、双击行为，滚动内容始终在标题栏下方。
            .child(TitleBar::new().border_b_0())
            .child(
                h_flex()
                    .flex_1()
                    .min_h_0()
                    .items_stretch()
                    .bg(cx.theme().tokens.sidebar.background)
                    .when(self.menu_expanded, |row| row.pl_2())
                    .child(self.render_menu(window, cx))
                    .child(
                        v_flex()
                            .flex_1()
                            .min_w_0()
                            .pb_2()
                            .bg(cx.theme().tokens.background.background)
                            .child(self.page_header(cx))
                            .child(self.render_page(window, cx)),
                    ),
            )
    }
}

/// 与演示页的 GroupBox 一致，标题和示例共用外框，中间用细线分隔。
fn demo_group(header: impl IntoElement, content: impl IntoElement, cx: &App) -> Div {
    v_flex()
        .w_full()
        .flex_shrink_0()
        .rounded(cx.theme().radius_lg)
        .bg(cx.theme().background)
        .border_1()
        .border_color(cx.theme().border)
        .child(
            div()
                .p(px(20.))
                .line_height(px(20.))
                .font_semibold()
                .border_b_1()
                .border_color(cx.theme().border)
                .child(header),
        )
        .child(div().p(px(20.)).child(content))
}

#[cfg(test)]
#[path = "view/catalog_tests.rs"]
mod catalog_tests;

#[cfg(test)]
#[path = "view/test_support.rs"]
pub(crate) mod test_support;
