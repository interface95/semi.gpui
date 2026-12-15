//! Semi.Avalonia 风格的组件展示窗口。

#[path = "view/buttons.rs"]
mod buttons;
#[path = "view/navigation.rs"]
mod navigation;
#[path = "view/samples.rs"]
mod samples;
#[path = "view/themes.rs"]
mod themes;

pub(crate) use themes::init_theme;

use gpui_kit::component::{
    ActiveTheme as _, IconName, IndexPath, StyledExt as _, TitleBar,
    button::{Button, ButtonVariants as _},
    h_flex,
    input::{InputEvent, InputState, TextareaState},
    scroll::ScrollableElement as _,
    select::SelectState,
    slider::{SliderEvent, SliderState},
    v_flex,
};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use std::collections::HashMap;

use navigation::Page;

const LANGUAGES: [&str; 4] = ["Rust", "TypeScript", "Go", "Swift"];
const TABS: [&str; 3] = ["文档", "快速起步", "帮助"];

pub struct Gallery {
    page: Page,
    menu_expanded: bool,
    menu_scroll: ScrollHandle,
    icon_scroll: ScrollHandle,
    collapsed_sections: [bool; navigation::SECTION_COUNT],
    menu_search: Entity<InputState>,
    english_menu: bool,
    // 同一组的按钮可以分别切换。None 表示三态按钮的中间状态。
    toggles: HashMap<(&'static str, usize), Option<bool>>,
    name_input: Entity<InputState>,
    search_input: Entity<InputState>,
    disabled_input: Entity<InputState>,
    size_inputs: [Entity<InputState>; 3],
    notes: Entity<TextareaState>,
    language: Entity<SelectState<Vec<&'static str>>>,
    volume: Entity<SliderState>,
    volume_value: f32,
    agreed: bool,
    newsletter: bool,
    wifi: bool,
    size_index: usize,
    tab_index: usize,
    alert_visible: bool,
    loading: bool,
    _subscriptions: Vec<Subscription>,
}

impl Gallery {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let menu_search = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder("搜索组件或分类")
                .clean_on_escape()
        });
        let name_input = cx.new(|cx| InputState::new(window, cx).placeholder("请输入用户名"));
        let search_input = cx.new(|cx| InputState::new(window, cx).placeholder("搜索组件"));
        let disabled_input = cx.new(|cx| InputState::new(window, cx).default_value("不可编辑"));
        let size_inputs = ["小", "默认", "大"]
            .map(|label| cx.new(|cx| InputState::new(window, cx).placeholder(label)));
        let notes = cx.new(|cx| TextareaState::new(window, cx).auto_grow(3, 6));
        let language =
            cx.new(|cx| SelectState::new(LANGUAGES.to_vec(), Some(IndexPath::new(0)), window, cx));
        let volume = cx.new(|_| {
            SliderState::new()
                .min(0.)
                .max(100.)
                .step(1.)
                .default_value(40.)
        });

        let window_handle = window.window_handle();
        let shortcut = navigation::search_shortcut(cx);
        let subscriptions = vec![
            // 收起侧栏或窗口没有焦点控件时也能唤起搜索，已绑定的快捷键优先。
            cx.observe_keystrokes(move |this, event, window, cx| {
                if window.window_handle() != window_handle
                    || event.action.is_some()
                    || event.keystroke.key != shortcut.key
                    || event.keystroke.modifiers != shortcut.modifiers
                {
                    return;
                }

                this.focus_menu_search(window, cx);
            }),
            cx.subscribe(&volume, |this, _, event: &SliderEvent, cx| {
                if let SliderEvent::Change(value) = event {
                    this.volume_value = value.start();
                    cx.notify();
                }
            }),
            cx.subscribe(
                &menu_search,
                |this, input, event: &InputEvent, cx| match event {
                    InputEvent::Change => cx.notify(),
                    InputEvent::PressEnter { .. } => {
                        let query = input.read(cx).value();
                        if let Some(page) = navigation::first_match(&query) {
                            this.page = page;
                            cx.notify();
                        }
                    }
                    _ => {}
                },
            ),
        ];

        Self {
            page: Page::Button,
            menu_expanded: true,
            menu_scroll: ScrollHandle::new(),
            icon_scroll: ScrollHandle::new(),
            collapsed_sections: [false; navigation::SECTION_COUNT],
            menu_search,
            english_menu: false,
            toggles: HashMap::new(),
            name_input,
            search_input,
            disabled_input,
            size_inputs,
            notes,
            language,
            volume,
            volume_value: 40.,
            agreed: true,
            newsletter: false,
            wifi: true,
            size_index: 1,
            tab_index: 0,
            alert_visible: true,
            loading: false,
            _subscriptions: subscriptions,
        }
    }

    fn page_header(&self, cx: &Context<Self>) -> Div {
        h_flex()
            .h(px(40.))
            .flex_shrink_0()
            .gap_2()
            .px_1()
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
                    .font_semibold()
                    .child(self.page.title(self.english_menu)),
            )
            .child(div().flex_1())
            .child(themes::picker(cx))
    }
}

impl Render for Gallery {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        v_flex()
            .size_full()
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
                            .pr_2()
                            .pb_2()
                            .bg(cx.theme().tokens.background.background)
                            .child(self.page_header(cx))
                            .child(
                                div().flex_1().min_h_0().child(
                                    v_flex()
                                        .size_full()
                                        .p_2()
                                        .pr_4()
                                        .overflow_y_scrollbar()
                                        .id(("gallery-page", self.page as usize))
                                        .child(self.render_page(cx)),
                                ),
                            ),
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
        .border_1()
        .border_color(cx.theme().border)
        .child(
            div()
                .p_4()
                .font_semibold()
                .border_b_1()
                .border_color(cx.theme().border)
                .child(header),
        )
        .child(div().p_4().child(content))
}
