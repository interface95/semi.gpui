//! 自由输入优先的文本补全。候选列表与当前输入共享焦点、键盘导航和撤销记录。

use crate::{Field, FieldAppearance};
use gpui_kit::component::{
    IndexPath, Sizable, Size,
    input::{Input, InputState},
    list::{ListDelegate, ListItem, ListState},
};
use gpui_kit::*;

struct Suggestions {
    input: Entity<InputState>,
    options: Vec<SharedString>,
    matches: Vec<usize>,
    highlighted: Option<IndexPath>,
}

impl Suggestions {
    fn item(&self, index: IndexPath) -> Option<SharedString> {
        self.matches
            .get(index.row)
            .map(|&id| self.options[id].clone())
    }
}

impl ListDelegate for Suggestions {
    type Item = ListItem;

    fn perform_search(
        &mut self,
        query: &str,
        _: &mut Window,
        _: &mut Context<ListState<Self>>,
    ) -> Task<()> {
        let lower = query.to_lowercase();
        self.highlighted = None;
        self.matches.clear();
        self.matches
            .extend(self.options.iter().enumerate().filter_map(|(id, option)| {
                (option != query && option.to_lowercase().contains(&lower)).then_some(id)
            }));
        Task::ready(())
    }

    fn items_count(&self, _: usize, _: &App) -> usize {
        self.matches.len()
    }

    fn render_item(
        &mut self,
        index: IndexPath,
        _: &mut Window,
        _: &mut Context<ListState<Self>>,
    ) -> Option<ListItem> {
        Some(ListItem::new(("suggestion", index.row)).child(self.item(index)?))
    }

    fn item_accessibility_label(&self, index: IndexPath, _: &App) -> Option<SharedString> {
        self.item(index)
    }

    fn set_selected_index(
        &mut self,
        index: Option<IndexPath>,
        _: &mut Window,
        _: &mut Context<ListState<Self>>,
    ) {
        self.highlighted = index;
    }

    fn confirm(&mut self, _: bool, window: &mut Window, cx: &mut Context<ListState<Self>>) {
        if let Some(value) = self.highlighted.and_then(|index| self.item(index)) {
            self.input
                .update(cx, |input, cx| input.replace_all(value, window, cx));
        }
    }
}

/// 在视图构造时创建一次。订阅原输入框的 `InputEvent` 即可收到手动输入和接受候选的变化。
pub struct AutoCompleteState {
    input: Entity<InputState>,
    list: Entity<ListState<Suggestions>>,
}

impl AutoCompleteState {
    pub fn new(
        input: &Entity<InputState>,
        options: impl IntoIterator<Item = impl Into<SharedString>>,
        window: &mut Window,
        cx: &mut App,
    ) -> Self {
        let suggestions = Suggestions {
            input: input.clone(),
            options: options.into_iter().map(Into::into).collect(),
            matches: Vec::new(),
            highlighted: None,
        };
        Self {
            input: input.clone(),
            list: cx.new(|cx| ListState::new(suggestions, window, cx)),
        }
    }

    pub fn input(&self) -> &Entity<InputState> {
        &self.input
    }
}

/// 文本不受列表限制。方向键选择候选，回车接受，Esc 关闭候选并保留输入。
#[derive(IntoElement)]
pub struct AutoCompleteBox {
    input: Input,
    appearance: FieldAppearance,
    disabled: bool,
}

impl AutoCompleteBox {
    pub fn new(id: impl Into<ElementId>, state: &AutoCompleteState) -> Self {
        Self {
            input: Input::new(state.input()).id(id).list(&state.list),
            appearance: FieldAppearance::Filled,
            disabled: false,
        }
    }

    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.input = self.input.aria_label(label);
        self
    }

    pub fn appearance(mut self, appearance: FieldAppearance) -> Self {
        self.appearance = appearance;
        self
    }

    pub fn cleanable(mut self, cleanable: bool) -> Self {
        self.input = self.input.cleanable(cleanable);
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

impl Sizable for AutoCompleteBox {
    fn with_size(mut self, size: impl Into<Size>) -> Self {
        self.input = self.input.with_size(size);
        self
    }
}

impl RenderOnce for AutoCompleteBox {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        Field::new(self.input.disabled(self.disabled))
            .appearance(self.appearance)
            .disabled(self.disabled)
    }
}
