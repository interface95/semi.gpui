//! 输入控件保留各自的编辑与选择状态，切页、收起侧栏或换主题都能继续编辑。

use super::{Gallery, demo_group};
use gpui_kit::component::{
    ActiveTheme as _, Icon, IconName, IndexPath, Sizable as _, Size, h_flex,
    input::{Input, InputContentType, InputState, Textarea, TextareaState},
    select::{SearchableVec, Select, SelectState},
    v_flex,
};
use gpui_kit::*;
use gpui_semi::{Field, FieldAppearance, Filled};

const LANGUAGES: [&str; 8] = [
    "Rust",
    "TypeScript",
    "Go",
    "Swift",
    "C#",
    "Kotlin",
    "Python",
    "Dart",
];
const SIZES: [(Size, &str); 3] = [
    (Size::Small, "小尺寸"),
    (Size::Medium, "默认尺寸"),
    (Size::Large, "大尺寸"),
];
type Language = Entity<SelectState<SearchableVec<&'static str>>>;

pub(super) struct Fields {
    name: Entity<InputState>,
    search: Entity<InputState>,
    domain: Entity<InputState>,
    password: Entity<InputState>,
    disabled: Entity<InputState>,
    bordered: Entity<InputState>,
    plain: Entity<InputState>,
    sizes: [Entity<InputState>; 3],
    notes: Entity<TextareaState>,
    language: Language,
    placeholder: Language,
    searchable: Language,
    disabled_select: Language,
    bordered_select: Language,
    select_sizes: [Language; 3],
}

impl Fields {
    pub(super) fn new(window: &mut Window, cx: &mut Context<Gallery>) -> Self {
        let mut field = |placeholder: &'static str| {
            cx.new(|cx| InputState::new(window, cx).placeholder(placeholder))
        };
        let name = field("请输入用户名");
        let search = field("搜索组件");
        let domain = field("example");
        let bordered = field("描边输入框");
        let plain = field("无底色输入框");
        let sizes = SIZES.map(|(_, label)| field(label));
        let password = cx.new(|cx| {
            InputState::new(window, cx)
                .masked(true)
                .placeholder("输入后可查看")
        });
        let disabled = cx.new(|cx| InputState::new(window, cx).default_value("不可编辑"));
        let notes = cx.new(|cx| {
            TextareaState::new(window, cx)
                .placeholder("请输入备注")
                .auto_grow(3, 6)
        });
        let mut select = |index: Option<usize>, searchable| {
            cx.new(|cx| {
                SelectState::new(
                    SearchableVec::new(LANGUAGES),
                    index.map(IndexPath::new),
                    window,
                    cx,
                )
                .searchable(searchable)
            })
        };
        Self {
            name,
            search,
            domain,
            password,
            disabled,
            bordered,
            plain,
            sizes,
            notes,
            language: select(Some(0), false),
            placeholder: select(None, false),
            searchable: select(None, true),
            disabled_select: select(Some(3), false),
            bordered_select: select(Some(2), false),
            select_sizes: SIZES.map(|_| select(None, false)),
        }
    }
}

fn row() -> Div {
    h_flex().w_full().flex_wrap().items_center().gap_3()
}

fn slot(width: f32, control: impl IntoElement) -> Div {
    div().w(px(width)).max_w_full().child(control)
}

impl Gallery {
    pub(super) fn render_inputs(&self, cx: &App) -> Div {
        let fields = &self.fields;
        let muted = cx.theme().muted_foreground;
        let adornment = |label: &'static str| div().text_color(muted).child(label);
        let basic = row()
            .child(slot(
                224.,
                Filled::new(
                    Input::new(&fields.name)
                        .id("text-name")
                        .aria_label("用户名"),
                ),
            ))
            .child(slot(
                224.,
                Filled::new(
                    Input::new(&fields.search)
                        .id("text-search")
                        .aria_label("搜索组件")
                        .prefix(Icon::new(IconName::Search).small())
                        .cleanable(true),
                ),
            ));
        let addons = row()
            .child(slot(
                224.,
                Filled::new(
                    Input::new(&fields.domain)
                        .id("text-domain")
                        .aria_label("域名")
                        .prefix(adornment("https://"))
                        .suffix(adornment(".com")),
                ),
            ))
            .child(slot(
                224.,
                Filled::new(
                    Input::new(&fields.password)
                        .id("text-password")
                        .aria_label("密码")
                        .content_type(InputContentType::Password)
                        .mask_toggle(),
                ),
            ));
        let sizes = row().children(SIZES.into_iter().zip(&fields.sizes).enumerate().map(
            |(index, ((size, label), state))| {
                slot(
                    136.,
                    Filled::new(
                        Input::new(state)
                            .id(("text-size", index))
                            .aria_label(label)
                            .with_size(size),
                    ),
                )
            },
        ));
        let variants = row()
            .child(slot(
                184.,
                Field::new(
                    Input::new(&fields.bordered)
                        .id("text-bordered")
                        .aria_label("描边输入框"),
                )
                .appearance(FieldAppearance::Bordered),
            ))
            .child(slot(
                148.,
                Filled::new(
                    Input::new(&fields.disabled)
                        .id("text-disabled")
                        .aria_label("禁用输入框")
                        .disabled(true),
                )
                .disabled(true),
            ))
            .child(slot(
                148.,
                Field::new(
                    Input::new(&fields.plain)
                        .id("text-plain")
                        .aria_label("无底色输入框"),
                )
                .appearance(FieldAppearance::Plain),
            ));
        v_flex()
            .w_full()
            .gap_2()
            .child(demo_group("基础与清空", basic, cx))
            .child(demo_group("前后缀与密码显示", addons, cx))
            .child(demo_group("尺寸", sizes, cx))
            .child(demo_group("描边、禁用与无底色", variants, cx))
            .child(demo_group(
                "多行输入",
                Filled::new(Textarea::new(&fields.notes).aria_label("备注")),
                cx,
            ))
    }

    pub(super) fn render_combos(&self, cx: &App) -> Div {
        let fields = &self.fields;
        let basic = row()
            .child(slot(
                224.,
                Filled::new(
                    Select::new(&fields.placeholder)
                        .id("combo-placeholder")
                        .accessibility_label("编程语言")
                        .placeholder("请选择语言"),
                ),
            ))
            .child(slot(
                224.,
                Filled::new(
                    Select::new(&fields.language)
                        .id("combo-clear")
                        .accessibility_label("可清空语言")
                        .placeholder("请选择语言")
                        .cleanable(true),
                ),
            ));
        let ids = ["combo-small", "combo-medium", "combo-large"];
        let sizes = row().children(SIZES.into_iter().zip(&fields.select_sizes).zip(ids).map(
            |(((size, label), state), id)| {
                slot(
                    136.,
                    Filled::new(
                        Select::new(state)
                            .id(id)
                            .accessibility_label(label)
                            .placeholder(label)
                            .with_size(size),
                    ),
                )
            },
        ));
        let variants = row()
            .child(slot(
                224.,
                Field::new(
                    Select::new(&fields.bordered_select)
                        .id("combo-bordered")
                        .accessibility_label("描边选择框"),
                )
                .appearance(FieldAppearance::Bordered),
            ))
            .child(slot(
                224.,
                Filled::new(
                    Select::new(&fields.disabled_select)
                        .id("combo-disabled")
                        .accessibility_label("禁用选择框")
                        .disabled(true),
                )
                .disabled(true),
            ));
        let searchable = slot(
            300.,
            Filled::new(
                Select::new(&fields.searchable)
                    .id("combo-search")
                    .accessibility_label("搜索语言")
                    .placeholder("搜索编程语言")
                    .search_placeholder("输入关键字筛选")
                    .cleanable(true)
                    .highlight_matches(true),
            ),
        );
        v_flex()
            .w_full()
            .gap_2()
            .child(demo_group("占位文字与清空", basic, cx))
            .child(demo_group("可搜索", searchable, cx))
            .child(demo_group("尺寸", sizes, cx))
            .child(demo_group("描边与禁用", variants, cx))
    }
}
