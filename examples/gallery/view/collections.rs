//! 集合控件的状态跟随 Gallery 窗口，切换页面、语言或主题时保留。
use super::{Gallery, Page};
use gpui_kit::{base::TestSupportExt as _, component::ActiveTheme as _, *};

#[path = "collections/browsers.rs"]
mod browsers;
#[path = "collections/data.rs"]
mod data;
#[path = "collections/tools.rs"]
mod tools;

#[cfg(test)]
#[path = "collections/tests.rs"]
mod tests;

pub(super) struct Collections {
    browsers: browsers::Browsers,
    commands: tools::Commands,
    data: data::Data,
}
impl Collections {
    pub(super) fn new(window: &mut Window, cx: &mut Context<Gallery>) -> Self {
        Self {
            browsers: browsers::Browsers::new(window, cx),
            commands: tools::Commands::default(),
            data: data::Data::new(cx),
        }
    }
}

fn status(id: &'static str, label: impl Into<SharedString>, cx: &App) -> impl IntoElement {
    let label = label.into();
    div()
        .id(id)
        .test_support()
        .role(Role::Status)
        .aria_label(label.clone())
        .text_sm()
        .text_color(cx.theme().muted_foreground)
        .child(label)
}

impl Gallery {
    pub(super) fn render_collections(&self, cx: &Context<Self>) -> Div {
        match self.page {
            Page::TreeView => self.tree_demo(cx),
            Page::ListBox => self.list_demo(cx),
            Page::Menu => self.menu_demo(cx),
            Page::CommandBar => self.command_demo(cx),
            Page::TableView => self.table_demo(cx),
            Page::RefreshContainer => self.refresh_demo(cx),
            _ => unreachable!("此页面不属于集合控件"),
        }
    }
}
