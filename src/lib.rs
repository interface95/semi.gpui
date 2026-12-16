//! Semi Design 风格的 [GPUI Kit](https://gpui-kit.com) 主题与控件外观（非官方）。
//!
//! # 用法
//!
//! 在 `gpui_kit::init` 之后调用一次 [`init`]，即可注册 Semi、Zed One 和高对比度三组亮暗主题，默认启用 Semi。
//!
//! ```no_run
//! use gpui_kit::*;
//!
//! application().with_assets(assets::Assets).run(|cx| {
//!     init(cx);
//!     gpui_semi::init(cx);
//!     // 接着打开窗口……
//! });
//! ```
//!
//! [`toggle_mode`] 和组件库的 `Theme::change` 都会在当前组内切换亮暗模式。
//! 需要高对比度时，用 [`theme::apply`] 选择 [`theme::CONTRAST_LIGHT`] 和
//! [`theme::CONTRAST_DARK`]。用 [`theme::preview`] 可以在不切换全局主题的情况下解析局部配色。
//!
//! # 图标
//!
//! [`SemiIcon`] 可直接传入 GPUI Kit 的 `Button::icon` 和 `Icon::new`。
//! 图标以 SVG 内嵌，保留宿主的资源加载器。用 [`SemiIcon::ALL`] 枚举，
//! 用 [`SemiIcon::from_key`] 解析 Semi.Avalonia 资源键。用法见 [`icons`]。
//! 运行 `cargo run --example gallery -- --page Icon` 可搜索、预览并复制图标名称。
//!
//! # 主题与组件
//!
//! [`theme`] 复用 GPUI Kit 的主题注册表。宿主有自己的主题选择器时，可以先用
//! [`theme::register`] 添加候选项，等用户选择后再用 [`theme::apply`] 启用一对主题。
//! 两个名字都通过校验后才会更新窗口。配色文件使用 GPUI Kit 的主题格式。
//!
//! ```no_run
//! use gpui_kit::App;
//! use gpui_semi::theme;
//!
//! fn select_one(cx: &mut App) -> Result<(), theme::ThemeNotFound> {
//!     theme::register(cx);
//!     theme::apply(theme::ONE_LIGHT, theme::ONE_DARK, cx)
//! }
//! ```
//!
//! One Light 和 One Dark 使用 [Zed One](https://github.com/zed-industries/zed/tree/635c316ad0416d98d06e4d6f2262bb8b85fc6e43/assets/themes/one)
//! 的编辑区、面板和交互配色。保留 Semi 控件的布局与圆角，为实色按钮单独调整文字和底色的对比度。
//! 用 `cargo run --example gallery -- --zed --dark` 可以直接预览 One Dark。
//!
//! [`styles`] 提供共用字重和布局密度。[`components`] 在渲染时从当前主题解析交互颜色。
//! [`ButtonAppearance`] 统一标准按钮、禁用按钮和分割按钮的外观。也可以用 [`SemiButton`]
//! 在保留原有尺寸的同时设置按钮类型和样式。
//!
//! ```no_run
//! use gpui_kit::component::button::Button;
//! use gpui_kit::*;
//! use gpui_semi::{ButtonKind, SemiButton as _};
//!
//! fn delete_button(cx: &App) -> Button {
//!     Button::new("delete").light(ButtonKind::Danger, cx).label("删除")
//! }
//! ```
//!
//! 用 [`Field`] 统一输入框、多行文本框和组合框的外观。[`Filled`] 保留原有填充式用法，
//! 也可以用 [`FieldAppearance`] 选择描边或透明样式。
//! 单行表单中，给 [`Field::single_line_size`]、[`ButtonAppearance::apply_sized`] 和
//! [`ButtonAppearance::apply_icon`] 传入相同的 `Size`，三档高度分别为 24、32、40px。
//!
//! ```no_run
//! use gpui_kit::component::{Size, button::Button, h_flex, input::{Input, InputState}};
//! use gpui_kit::*;
//! use gpui_semi::{ButtonAppearance, ButtonKind, Field, FieldAppearance, Filled};
//!
//! fn name_form(state: &Entity<InputState>, cx: &App) -> impl IntoElement {
//!     let size = Size::Large;
//!     let field = Filled::new(Input::new(state)).single_line_size(size);
//!     let save = ButtonAppearance::Solid.apply_sized(
//!         Button::new("save").label("保存"), ButtonKind::Primary, size, cx,
//!     );
//!     h_flex().gap_2().child(div().flex_1().child(field)).child(save)
//! }
//!
//! fn outlined_field(state: &Entity<InputState>) -> impl IntoElement {
//!     Field::new(Input::new(state)).appearance(FieldAppearance::Bordered)
//! }
//! ```
//!
//! [`ChoiceItem`] 可以生成复选卡片、单选卡片和分段选项。[`ToggleSwitch`] 支持
//! 三档尺寸、开关文字与加载状态。由宿主保存选中值，在回调里更新状态并通知视图重绘。
//!
//! ```no_run
//! use gpui_kit::{App, Context, IntoElement};
//! use gpui_semi::{ChoiceItem, ToggleSize, ToggleSwitch};
//!
//! struct Preferences { sync: bool }
//!
//! fn sync_switch(settings: &Preferences, cx: &Context<Preferences>) -> impl IntoElement {
//!     ToggleSwitch::new("sync")
//!         .label("自动同步")
//!         .size(ToggleSize::Small)
//!         .checked(settings.sync)
//!         .on_change(cx.listener(|settings, checked: &bool, _, cx| {
//!             settings.sync = *checked;
//!             cx.notify();
//!         }))
//! }
//!
//! fn platform_choice(selected: bool, cx: &App) -> impl IntoElement {
//!     ChoiceItem::new("mac", "macOS").checked(selected).checkbox_card(cx)
//! }
//! ```
//!
//! [`SemiSlider`] 复用 Kit 的滑块状态。[`SemiProgress`] 支持语义色、百分比与不确定进度。
//! 见 [`components::progress`] 的联动示例。
//!
//! [`SemiTag`]、[`SemiBadge`] 和 [`SemiAvatar`] 共用 [`SemanticColor`]。
//! 徽章可以叠在头像上，[`SemiAvatarGroup`] 负责多人头像的排列与溢出计数。
//!
//! ```no_run
//! use gpui_kit::{IntoElement, ParentElement as _, component::h_flex};
//! use gpui_semi::{SemanticColor, SemiAvatar, SemiBadge, SemiTag};
//!
//! fn member(unread: usize) -> impl IntoElement {
//!     h_flex()
//!         .child(SemiBadge::count("messages", unread)
//!             .color(SemanticColor::Danger)
//!             .child(SemiAvatar::new("owner", "林晓")))
//!         .child(SemiTag::new("在线").color(SemanticColor::Success))
//! }
//! ```
//!
//! [`FeedbackKind`] 提供相同语义的行内提示和窗口内通知。可用
//! `cargo run --example gallery -- --page Notification` 直接查看位置和停留时间。
//!
//! ```no_run
//! use gpui_kit::{App, Window, component::WindowExt as _};
//! use gpui_semi::FeedbackKind;
//!
//! fn saved(window: &mut Window, cx: &mut App) {
//!     let message = FeedbackKind::Success.light_notification("已保存", "主题设置已更新。");
//!     window.push_notification(message, cx);
//! }
//! ```
//!
//! # 表单、布局和数据
//!
//! - [`NumericUpDown`]、[`ButtonSpinner`] 和 [`AutoCompleteBox`] 提供数值输入、任意内容步进和自由输入联想。
//!   [`DataValidationErrors`] 在字段下方展示由宿主提供的错误信息。
//! - [`SemiExpander`]、[`SemiHeaderedContent`] 和 [`SemiTabStrip`] 负责组织内容。
//!   [`SemiGridSplitter`] 调整分栏尺寸，[`SemiSplitView`] 支持内嵌、覆盖及紧凑布局。
//! - [`SemiTreeView`]、[`SemiListBox`] 复用 Kit 的虚拟树和列表状态。轻量表格见 [`SemiTableView`]。
//!   [`SemiRefreshContainer`] 发出 [`RefreshRequested`]，数据加载和结束刷新由调用方处理。
//! - [`SemiCommandBar`] 与 [`SemiMenu`] 可共享 [`SemiCommand`]。[`ManagedFileChooser`]
//!   在后台列出目录项，由宿主订阅 [`FileChooserEvent`] 处理选择结果。
//! - [`SemiSelectableText`] 提供纯文本划选与复制，[`SemiHyperlinkButton`] 的目标由调用方决定。
//!   [`SemiCarousel`] 和 [`SemiPipsPager`] 可以共用同一份轮播状态。
//!
//! # 弹层、选择器与数据表格
//!
//! - [`SemiDialog`]、[`SemiDrawer`] 在当前窗口中打开对话框和四向抽屉，
//!   [`ModalSize`] 控制尺寸。见 [`components::modal`] 的确认和取消示例。
//! - [`SemiOverlay`] 给 Kit 按钮添加气泡、文字提示或下拉菜单。
//!   [`PopupPlacement`] 按触发按钮的位置描述弹出方向。
//! - [`SemiCalendar`] 展示内嵌日历。[`DateParts`] 可与 [`SemiDatePicker`] 共享单日状态。
//!   [`SemiColorPicker`] 支持语义色及自定义色板。
//! - [`SemiDatePicker`] 和 [`SemiTimePicker`] 复用宿主的日期和时间状态。
//!   需要 12 小时制或秒精度时，请在选择器上显式设置，见 [`components::picker`]。
//! - [`SemiDataGrid`] 接受 Kit 的 `TableState<D>`。宿主可以在 `TableDelegate` 中组合
//!   [`GridCellEditor`]、[`GridGroups`] 和 [`GridGroupHeader`]，详见 [`components::data_grid`]。
//!   运行 `cargo run --example gallery -- --page DataGrid`，双击单元格编辑，或从工具栏选择分组。
//!
//! 侧栏用 [`NavigationItem`] 显示同一项的展开和折叠状态。宿主负责页面选择和跳转。
//!
//! ```no_run
//! use gpui_kit::{App, component::{IconName, button::Button}};
//! use gpui_semi::NavigationItem;
//!
//! fn search_link(selected: bool, collapsed: bool, cx: &App) -> Button {
//!     NavigationItem::new("search", IconName::Search, "搜索")
//!         .suffix("Search")
//!         .selected(selected)
//!         .collapsed(collapsed)
//!         .into_button(cx)
//! }
//! ```
//!
//! # 版本要求
//!
//! 应用必须和本库使用同一个 `gpui-kit` 大版本（目前是 1.x），
//! 否则依赖图里会出现两套互不兼容的 GPUI 类型。

pub mod components;
pub mod icons;
pub mod styles;
pub mod theme;

pub use components::avatar::{SemiAvatar, SemiAvatarGroup};
pub use components::badge::{BadgeAppearance, BadgePosition, SemiBadge};
pub use components::button::{ButtonAppearance, ButtonKind, SemiButton};
pub use components::carousel::{SemiCarousel, SemiPipsPager};
pub use components::choice::ChoiceItem;
pub use components::chooser::{FileChooserEvent, ManagedFileChooser};
pub use components::collections::{
    RefreshRequested, RefreshState, SemiCommand, SemiCommandBar, SemiListBox, SemiMenu,
    SemiRefreshContainer, SemiTableView, SemiTreeView, TableViewState,
};
pub use components::data_grid::{
    GridCellEditor, GridCheckBox, GridEditEvent, GridGroupHeader, GridGroups, GridRow, SemiDataGrid,
};
pub use components::feedback::FeedbackKind;
pub use components::forms::{
    AutoCompleteBox, AutoCompleteState, ButtonSpinner, DataValidationErrors, NumericUpDown,
    SpinDirection, SpinnerPlacement,
};
pub use components::input::{Field, FieldAppearance, Filled};
pub use components::layout::{
    SemiExpander, SemiGridSplitter, SemiHeaderedContent, SemiSplitView, SemiTabStrip, SplitViewMode,
};
pub use components::modal::{ModalSize, SemiDialog, SemiDrawer};
pub use components::navigation::NavigationItem;
pub use components::overlay::{PopupPlacement, SemiOverlay};
pub use components::picker::{
    DatePart, DateParts, SemiCalendar, SemiColorPicker, SemiDatePicker, SemiTimePicker,
};
pub use components::progress::{ProgressKind, ProgressLabel, SemiProgress, SemiSlider};
pub use components::tag::{SemiTag, TagAppearance};
pub use components::toggle::{ToggleSize, ToggleSwitch};
pub use components::typography::{SemiHyperlinkButton, SemiSelectableText};
pub use icons::{SemiIcon, SemiIconStyle};
pub use theme::{SemanticColor, init, toggle_mode};
