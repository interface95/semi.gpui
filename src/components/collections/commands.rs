//! 同一命令可在窗口菜单、右键菜单和工具栏中使用。菜单在打开时生成。
use crate::{ButtonKind, SemiButton as _};
use gpui_kit::{
    assets::IconName,
    component::{
        ActiveTheme as _, Disableable as _, Selectable as _, Sizable as _,
        button::Button,
        menu::{ContextMenu, ContextMenuExt as _, DropdownMenu as _, PopupMenu, PopupMenuItem},
        toolbar::Toolbar,
    },
    prelude::FluentBuilder as _,
    *,
};
use std::rc::Rc;

type Handler = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// 外观与入口无关的命令。共享处理函数，选中状态由宿主在每次渲染时传入。
#[derive(Clone)]
pub struct SemiCommand {
    id: ElementId,
    label: SharedString,
    icon: Option<IconName>,
    disabled: bool,
    checked: Option<bool>,
    handler: Handler,
}

impl SemiCommand {
    pub fn new(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            icon: None,
            disabled: false,
            checked: None,
            handler: Rc::new(handler),
        }
    }

    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
    pub fn checked(mut self, checked: bool) -> Self {
        self.checked = Some(checked);
        self
    }

    pub fn menu_item(&self) -> PopupMenuItem {
        let handler = self.handler.clone();
        let mut item = PopupMenuItem::new(self.label.clone())
            .disabled(self.disabled)
            .on_click(move |event, window, cx| handler(event, window, cx));
        if let Some(icon) = &self.icon {
            item = item.icon(*icon);
        }
        if let Some(checked) = self.checked {
            item = item.checked(checked);
        }
        item
    }

    fn button(self, width: Pixels, cx: &App) -> Button {
        let checked = self.checked.unwrap_or(false);
        let kind = if checked {
            ButtonKind::Primary
        } else {
            ButtonKind::Tertiary
        };
        Button::new(self.id)
            .borderless(kind, cx)
            .w(width)
            .flex_none()
            .accessibility_label(self.label.clone())
            .tooltip(self.label.clone())
            .when_some(self.icon, |button, icon| button.icon(icon))
            .child(div().min_w_0().text_ellipsis().child(self.label))
            .disabled(self.disabled)
            .selected(checked)
            .when_some(self.checked, |button, value| button.aria_selected(value))
            .on_click(move |event, window, cx| (self.handler)(event, window, cx))
    }
}

/// 窗口内菜单。通过 [`Self::attach`] 复用右键和 Shift+F10 触发方式；不替换系统菜单。
#[derive(Clone)]
pub struct SemiMenu {
    label: SharedString,
    commands: Vec<SemiCommand>,
}

impl SemiMenu {
    pub fn new(
        label: impl Into<SharedString>,
        commands: impl IntoIterator<Item = SemiCommand>,
    ) -> Self {
        Self {
            label: label.into(),
            commands: commands.into_iter().collect(),
        }
    }

    /// 可在原有菜单中添加命令组，例如树行的右键菜单。
    pub fn append_to(&self, menu: PopupMenu) -> PopupMenu {
        self.commands
            .iter()
            .fold(menu, |menu, cmd| menu.item(cmd.menu_item()))
    }

    fn populate(&self, menu: PopupMenu) -> PopupMenu {
        self.append_to(menu.accessibility_label(self.label.clone()).min_w(px(164.)))
    }

    pub fn attach<E>(self, element: E) -> ContextMenu<E>
    where
        E: InteractiveElement + ParentElement + Styled,
    {
        element.context_menu(move |menu, _, _| self.populate(menu))
    }

    pub fn trigger(self, id: impl Into<ElementId>, cx: &App) -> impl IntoElement {
        Button::new(id)
            .borderless(ButtonKind::Tertiary, cx)
            .label(self.label.clone())
            .disabled(self.commands.is_empty())
            .dropdown_menu(move |menu, _, _| self.populate(menu))
    }
}

/// 优先显示靠前的操作，剩余操作收入“更多”菜单。仅测量容器宽度，移动命令不触发布局振荡。
#[derive(IntoElement)]
pub struct SemiCommandBar {
    id: SharedString,
    commands: Vec<SemiCommand>,
    width: Pixels,
}

impl SemiCommandBar {
    pub fn new(
        id: impl Into<SharedString>,
        commands: impl IntoIterator<Item = SemiCommand>,
    ) -> Self {
        Self {
            id: id.into(),
            commands: commands.into_iter().collect(),
            width: px(92.),
        }
    }

    pub fn item_width(mut self, width: Pixels) -> Self {
        self.width = width.max(px(48.));
        self
    }
}

const GAP: f32 = 4.;
const MORE: f32 = 36.;

fn visible_count(count: usize, available: Pixels, width: Pixels) -> usize {
    let total = (width + px(GAP)) * count - px(GAP);
    if total <= available {
        return count;
    }
    ((available - px(MORE)) / (width + px(GAP))).floor() as usize
}

impl RenderOnce for SemiCommandBar {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let measured = window.use_keyed_state(format!("{}-width", self.id), cx, |_, _| px(0.));
        let count = visible_count(self.commands.len(), *measured.read(cx), self.width);
        let remaining = self.commands.split_off(count);
        let mut toolbar = Toolbar::new(self.id.clone())
            .w_full()
            .min_w_0()
            .p_0()
            .gap(px(GAP))
            .children(
                self.commands
                    .into_iter()
                    .map(|cmd| cmd.button(self.width, cx)),
            );
        if !remaining.is_empty() {
            let menu = SemiMenu::new("更多操作", remaining);
            toolbar = toolbar.content(
                Button::new(format!("{}-overflow", self.id))
                    .small()
                    .borderless(ButtonKind::Tertiary, cx)
                    .w(px(MORE))
                    .icon(IconName::Ellipsis)
                    .accessibility_label("更多操作")
                    .tooltip("更多操作")
                    .dropdown_menu_with_anchor(Anchor::TopRight, move |menu_base, _, _| {
                        menu.populate(menu_base)
                    }),
            );
        }
        div()
            .w_full()
            .min_w_0()
            .rounded(cx.theme().radius)
            .bg(cx.theme().secondary)
            .px_2()
            .py_1()
            .on_children_prepainted(move |bounds, _, cx| {
                if let Some(frame) = bounds.first()
                    && frame.size.width != *measured.read(cx)
                {
                    let width = frame.size.width;
                    measured.update(cx, |value, cx| {
                        *value = width;
                        cx.notify();
                    });
                }
            })
            .child(toolbar)
    }
}

#[cfg(test)]
mod tests {
    use super::{px, visible_count};
    #[test]
    fn overflow_only_reserves_room_when_necessary() {
        for (n, available, fits) in [
            (0, 0., 0),
            (4, 0., 0),
            (4, 131., 0),
            (4, 132., 1),
            (4, 379., 3),
            (4, 380., 4),
        ] {
            assert_eq!(visible_count(n, px(available), px(92.)), fits);
        }
    }
}
