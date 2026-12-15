//! 可组合的标题栏、折叠区域和标签栏。
use crate::styles::EMPHASIS;
use gpui_kit::base::Button;
use gpui_kit::component::{
    ActiveTheme as _, Icon, IconName, Sizable as _, h_flex,
    tab::{Tab, TabBar, TabVariant},
    v_flex,
};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

/// 带标题的内容区。可选的操作栏和底栏分别与标题、内容对齐。
#[derive(IntoElement)]
pub struct SemiHeaderedContent {
    header: AnyElement,
    action: Option<AnyElement>,
    body: Div,
    footer: Option<AnyElement>,
}

impl SemiHeaderedContent {
    pub fn new(header: impl IntoElement) -> Self {
        Self {
            header: header.into_any_element(),
            action: None,
            body: v_flex().min_w_0().gap_3().p_4(),
            footer: None,
        }
    }

    pub fn action(mut self, action: impl IntoElement) -> Self {
        self.action = Some(action.into_any_element());
        self
    }

    pub fn footer(mut self, footer: impl IntoElement) -> Self {
        self.footer = Some(footer.into_any_element());
        self
    }
}

impl ParentElement for SemiHeaderedContent {
    fn extend(&mut self, children: impl IntoIterator<Item = AnyElement>) {
        self.body.extend(children);
    }
}

impl RenderOnce for SemiHeaderedContent {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        v_flex()
            .w_full()
            .min_w_0()
            .flex_none()
            .rounded(theme.radius_lg)
            .border_1()
            .border_color(theme.border)
            .bg(theme.background)
            .overflow_hidden()
            .child(
                h_flex()
                    .gap_3()
                    .px_4()
                    .py_3()
                    .border_b_1()
                    .border_color(theme.border)
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .font_weight(EMPHASIS)
                            .child(self.header),
                    )
                    .children(self.action),
            )
            .child(self.body)
            .when_some(self.footer, |panel, footer| {
                panel.child(
                    div()
                        .px_4()
                        .py_3()
                        .border_t_1()
                        .border_color(theme.border)
                        .text_sm()
                        .text_color(theme.muted_foreground)
                        .child(footer),
                )
            })
    }
}

/// 受控折叠面板。标题接受鼠标、Enter 和空格；多个面板共享同一个展开索引即可组成手风琴。
/// 独立的操作按钮位于折叠触发器外部，操作它不会切换展开状态。
#[derive(IntoElement)]
pub struct SemiExpander {
    trigger: Button,
    label: SharedString,
    expanded: bool,
    card: bool,
    action: Option<AnyElement>,
    body: Div,
}

impl SemiExpander {
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            trigger: Button::new(id),
            label: label.into(),
            expanded: false,
            card: true,
            action: None,
            body: v_flex().gap_2().w_full().min_w_0().p_3(),
        }
    }

    pub fn expanded(mut self, expanded: bool) -> Self {
        self.expanded = expanded;
        self
    }

    pub fn card(mut self, card: bool) -> Self {
        self.card = card;
        self
    }

    pub fn action(mut self, action: impl IntoElement) -> Self {
        self.action = Some(action.into_any_element());
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.trigger = self.trigger.disabled(disabled);
        self
    }

    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.trigger = self.trigger.on_click(handler);
        self
    }
}

impl ParentElement for SemiExpander {
    fn extend(&mut self, children: impl IntoIterator<Item = AnyElement>) {
        self.body.extend(children);
    }
}

impl RenderOnce for SemiExpander {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let chevron = if self.expanded {
            IconName::ChevronDown
        } else {
            IconName::ChevronRight
        };
        let disabled = self.trigger.is_disabled();
        let trigger = self
            .trigger
            .accessibility_label(self.label.clone())
            .aria_expanded(self.expanded)
            .flex_1()
            .min_w_0()
            .h(px(42.))
            .px_3()
            .gap_2()
            .justify_start()
            .text_sm()
            .font_weight(EMPHASIS)
            .rounded(theme.radius)
            .when(disabled, |b| b.opacity(0.48))
            .when(!disabled, |b| b.cursor_pointer())
            .hover(|style| style.bg(theme.secondary_hover))
            .active(|style| style.bg(theme.secondary_active))
            .focus_visible(|style| style.text_color(theme.primary).underline())
            .child(
                Icon::new(chevron)
                    .with_size(px(15.))
                    .text_color(theme.muted_foreground),
            )
            .child(div().min_w_0().truncate().child(self.label));
        v_flex()
            .w_full()
            .min_w_0()
            .flex_none()
            .when(self.card, |card| {
                card.rounded(theme.radius_lg)
                    .overflow_hidden()
                    .border_1()
                    .border_color(theme.border)
            })
            .child(
                h_flex()
                    .min_w_0()
                    .when(self.card, |header| header.bg(theme.secondary))
                    .child(trigger)
                    .when_some(self.action, |header, action| {
                        header.pr_2().gap_2().child(action)
                    }),
            )
            .when(self.expanded, |panel| panel.child(self.body))
    }
}

/// 单独使用的标签栏，保留 Kit 的键盘操作、选中态与溢出菜单。
/// 可通过 [`Self::into_tab_bar`] 继续设置滚动位置、后缀或右键菜单。
#[derive(IntoElement)]
pub struct SemiTabStrip {
    bar: TabBar,
}

impl SemiTabStrip {
    pub fn new(id: impl Into<ElementId>, selected: usize) -> Self {
        Self {
            bar: TabBar::new(id)
                .w_full()
                .min_w_0()
                .underline()
                .selected_index(selected),
        }
    }

    pub fn variant(mut self, variant: TabVariant) -> Self {
        self.bar = self.bar.with_variant(variant);
        self
    }

    pub fn tabs(mut self, tabs: impl IntoIterator<Item = Tab>) -> Self {
        self.bar = self.bar.children(tabs);
        self
    }

    pub fn overflow_menu(mut self, enabled: bool) -> Self {
        self.bar = self.bar.menu(enabled);
        self
    }

    pub fn on_change(mut self, handler: impl Fn(&usize, &mut Window, &mut App) + 'static) -> Self {
        self.bar = self.bar.on_click(handler);
        self
    }

    pub fn into_tab_bar(self) -> TabBar {
        self.bar
    }
}

impl RenderOnce for SemiTabStrip {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        self.into_tab_bar()
    }
}
