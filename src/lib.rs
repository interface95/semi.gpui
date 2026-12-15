//! Semi Design 风格的 [GPUI Kit](https://gpui-kit.com) 主题与控件外观（非官方）。
//!
//! # 用法
//!
//! 在 `gpui_kit::init` 之后调用一次 [`init`]，即可注册 Semi 与 Zed One 两组亮暗主题，默认启用 Semi。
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
//! 用 [`Filled`] 包裹输入类控件即可获得填充式外观。
//!
//! ```no_run
//! use gpui_kit::component::input::{Input, InputState};
//! use gpui_kit::*;
//! use gpui_semi::Filled;
//!
//! fn name_field(state: &Entity<InputState>) -> impl IntoElement {
//!     Filled::new(Input::new(state))
//! }
//! ```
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
pub mod styles;
pub mod theme;

pub use components::button::{ButtonAppearance, ButtonKind, SemiButton};
pub use components::input::Filled;
pub use components::navigation::NavigationItem;
pub use theme::{init, toggle_mode};
