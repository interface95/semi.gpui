//! 沿用 Kit 根视图的文字选择层，支持纯文本选取与键盘可达的链接。
//! 链接的跳转由调用方决定，控件不会自行打开地址。
use gpui_kit::base::{Button, SelectableText, TestSupportExt as _};
use gpui_kit::component::ActiveTheme as _;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

/// 单段纯文本。由 Kit 的 Root 提供划选、复制和取消选择行为。
#[derive(IntoElement)]
pub struct SemiSelectableText {
    id: ElementId,
    text: SharedString,
}
impl SemiSelectableText {
    pub fn new(id: impl Into<ElementId>, text: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            text: text.into(),
        }
    }
}
impl RenderOnce for SemiSelectableText {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        div()
            .id(self.id)
            .test_support()
            .role(Role::Label)
            .aria_label(self.text.clone())
            .w_full()
            .min_w_0()
            .cursor_text()
            .text_color(cx.theme().foreground)
            .child(
                SelectableText::new("selection", self.text).selection_color(cx.theme().selection),
            )
    }
}

/// 可通过键盘或鼠标激活的链接。回调可跳转到站内页面或打开经宿主校验的地址。
#[derive(IntoElement)]
pub struct SemiHyperlinkButton {
    button: Button,
    disabled: bool,
    visited: bool,
}
impl SemiHyperlinkButton {
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        let label = label.into();
        Self {
            button: Button::new(id)
                .role(Role::Link)
                .accessibility_label(label.clone())
                .child(label),
            disabled: false,
            visited: false,
        }
    }
    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.button = self.button.on_click(handler);
        self
    }
    pub fn visited(mut self, visited: bool) -> Self {
        self.visited = visited;
        self
    }
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}
impl RenderOnce for SemiHyperlinkButton {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme();
        self.button
            .disabled(self.disabled)
            .text_color(if self.visited {
                t.muted_foreground
            } else {
                t.link
            })
            .text_sm()
            .py_1()
            .rounded(t.radius)
            .when(self.disabled, |b| b.cursor_not_allowed().opacity(0.5))
            .when(!self.disabled, |b| {
                b.cursor_pointer()
                    .hover(|s| s.text_color(t.link_hover).underline())
                    .active(|s| s.text_color(t.primary_active))
                    .focus_visible(|s| s.underline().bg(t.secondary))
            })
    }
}

#[cfg(test)]
mod tests {
    use super::{SemiHyperlinkButton, SemiSelectableText};
    use gpui_kit::test::TestWindowExt as _;
    use gpui_kit::{
        Context, IntoElement, ParentElement, Render, Role, TestAppContext, Window, div,
    };
    struct Host(bool);
    impl Render for Host {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            div()
                .child(SemiSelectableText::new("text", "<原文> & 示例"))
                .child(
                    SemiHyperlinkButton::new("enabled", "详情")
                        .visited(self.0)
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.0 = true;
                            cx.notify();
                        })),
                )
                .child(SemiHyperlinkButton::new("disabled", "不可用").disabled(true))
        }
    }
    #[gpui_kit::test]
    fn links_are_accessible_and_plain_text_is_preserved(cx: &mut TestAppContext) {
        cx.update(|cx| {
            gpui_kit::init(cx);
            crate::init(cx);
        });
        let (host, screen) = cx.add_window_view(|_, _| Host(false));
        screen.update(|w, cx| {
            w.render_frame(cx);
            assert_eq!(w.find("text").label(), Some("<原文> & 示例"));
            assert_eq!(w.find("disabled").disabled(), Some(true));
            assert_eq!(w.find("enabled").role(), Some(Role::Link));
            w.click("enabled", cx);
            assert!(host.read(cx).0);
        });
    }
}
