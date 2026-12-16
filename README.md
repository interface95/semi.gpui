# Semi.GPUI

用 Rust 和 [GPUI Kit](https://gpui-kit.com) 构建 Semi Design 风格的桌面界面。给已有应用换一套配色，或按需使用按钮、表单、日期选择器、弹层和可编辑表格。

**3 组亮暗主题** · **512 个内嵌图标** · **12 个分类，64 个演示页** · [MIT 许可证](LICENSE)

[运行演示](#运行演示) · [快速接入](#快速接入) · [主题与配色](#主题与配色) · [控件用法](#控件用法) · [数据表格](#数据表格) · [图标库](#图标库) · [页面索引](#页面索引) · [常见问题](#常见问题) · [开发与验证](#开发与验证)

<picture>
  <source media="(prefers-color-scheme: dark)" srcset=".github/readme/overview-dark.webp">
  <img alt="Semi.GPUI 概览，左侧为可搜索的组件目录，右侧展示语义色按钮、日历、输入框和联动进度" src=".github/readme/overview-light.webp" width="100%">
</picture>

这是一个非官方 Rust 实现。视觉参考 [Semi Design](https://semi.design/)，组件分类与演示布局参考 [Semi.Avalonia](https://github.com/irihitech/Semi.Avalonia)。应用直接依赖 `gpui-semi`，无需引入 .NET 或 WebView。

## 运行演示

```sh
git clone https://github.com/interface95/semi.gpui.git
cd semi.gpui
cargo run --locked --example gallery
```

首次运行会编译 GPUI。仓库通过 [rust-toolchain.toml](rust-toolchain.toml) 固定 Rust 1.100.1，[Cargo.toml](Cargo.toml) 声明的最低版本为 1.100。本文截图来自 macOS 上的 Gallery。

打开概览后，点日历左边的 `Success` 或 `Warning` 按钮，再拖动滑块，观察进度条和圆环的颜色、数值如何同步。打开「加载中」可以查看不确定进度。概览下方提供可复制的接入代码和完整组件目录。

### 直达某个页面

```sh
cargo run --locked --example gallery -- --page Button
cargo run --locked --example gallery -- --page DataGrid --dark
cargo run --locked --example gallery -- --page Palette --zed --dark
cargo run --locked --example gallery -- --page 图标
```

`--page` 接受完整英文页面名或中文名，见[页面索引](#页面索引)。默认打开 `Overview` 并使用 Semi Light。`--zed` 选择 One 配色，`--dark` 选择暗色。运行中可以在右上角切换全部 6 个主题。

| 在 Gallery 里想做什么 | 操作 |
| --- | --- |
| 搜索组件或分类 | macOS 按 `⌘ K`，其他平台按 `Ctrl K`。搜索支持中英文，`Esc` 清空关键词 |
| 从搜索框进入结果 | `↓` 进入首项，`↑` 进入末项。`Enter` 优先打开精确匹配的页面 |
| 在目录中移动 | `↑` / `↓` 切换可见页面，`Home` / `End` 跳到首尾。`Tab` 可以直接离开页面列表 |
| 腾出横向空间 | 点页面标题左侧的折叠按钮切换到图标栏，点放大镜重新展开搜索 |
| 切换亮暗或目录语言 | 点侧栏底部的明暗按钮，或在 macOS 按 `⌘ ⇧ L`。底部菜单可以切换为仅显示英文名称 |

## 快速接入

### 新建一个桌面应用

仓库名是 `semi.gpui`，Cargo 包名是 `gpui-semi`，Rust 代码使用 `gpui_semi`。在仓库外新建项目。

```sh
cargo new --bin --edition 2024 try-semi
cd try-semi
```

将新项目 `Cargo.toml` 中的空 `[dependencies]` 段替换为下方内容。已有应用请保持与本库共用同一份 GPUI Kit 1.x 依赖。

```toml
[dependencies]
gpui-kit = "1.0.0"
gpui-semi = { git = "https://github.com/interface95/semi.gpui" }
```

要替换 GPUI Kit 间接引入的 5 个已停止维护的依赖，请在应用的工作区根目录[配置依赖补丁](#依赖审计)。

### 点击按钮切换明暗

用下面的完整代码替换 `src/main.rs`，运行 `cargo run`。窗口中央的按钮会显示可切换到的模式。点击后，背景、文字、图标与按钮会一起更新。

```rust
use gpui_kit::component::{ActiveTheme as _, button::Button};
use gpui_kit::{
    Context, IntoElement, ParentElement as _, Render, Styled as _, Window, div,
};
use gpui_semi::{ButtonKind, SemiButton as _, SemiIcon};

struct Demo;

impl Render for Demo {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (icon, label) = if cx.theme().is_dark() {
            (SemiIcon::Sun, "切换到亮色")
        } else {
            (SemiIcon::Moon, "切换到暗色")
        };

        div()
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .bg(cx.theme().background)
            .child(
                Button::new("toggle-theme")
                    .solid(ButtonKind::Primary, cx)
                    .icon(icon)
                    .label(label)
                    .on_click(|_, _, cx| gpui_semi::toggle_mode(cx)),
            )
    }
}

fn main() {
    use gpui_kit::{AppContext as _, TaskExt as _, WindowOptions, application, assets};

    application().with_assets(assets::Assets).run(|cx| {
        gpui_kit::init(cx);
        gpui_semi::init(cx);

        cx.on_window_closed(|cx, _| {
            if cx.windows().is_empty() {
                cx.quit();
            }
        })
        .detach();

        gpui_kit::open_window(WindowOptions::default(), cx, |_, cx| cx.new(|_| Demo))
            .detach_and_log_err(cx);
    });
}
```

### 集成到已有项目

1. 先调用一次 `gpui_kit::init(cx)`。要直接启用 Semi，在它后面加 `gpui_semi::init(cx)`，会保留应用当前的亮暗模式。只想添加主题选项时，改用 `gpui_semi::theme::register(cx)`。
2. 上例的 `gpui_kit::open_window` 自动包裹一层 `base::Root`。如果直接调用底层的 `cx.open_window`，请在构建窗口时自行挂载这层根视图，让对话框、抽屉和通知有地方显示。两种开窗方式都返回异步任务，可用 `.detach_and_log_err(cx)` 执行任务并记录失败原因。
3. 在渲染时从 `cx.theme()` 读取颜色。按需引入 [`SemiButton`](src/components/button/mod.rs)、[`Field`](src/components/input/mod.rs) 等接口，即可把现有 Kit 控件逐步换成 Semi 外观。

## 主题与配色

同一个窗口可以在三组配色之间切换。One 系列沿用了 Zed 的编辑区、面板和交互色，保留 Semi 的控件尺寸与圆角。打开 `Palette`，点选色块就能查看和复制颜色键名、HEX 与 RGB 值。

| 主题文件 | 亮色注册名与常量 | 暗色注册名与常量 |
| --- | --- | --- |
| [Semi](themes/semi.json) | Semi Light · `theme::LIGHT` | Semi Dark · `theme::DARK` |
| [Zed One](themes/one/one.json) | One Light · `theme::ONE_LIGHT` | One Dark · `theme::ONE_DARK` |
| [高对比度](themes/contrast.json) | Contrast Light · `theme::CONTRAST_LIGHT` | Contrast Dark · `theme::CONTRAST_DARK` |

| One Dark 下的调色板 | 高对比度主题预览 |
| :---: | :---: |
| [![One Dark 的语义色矩阵和主色详情](.github/readme/one-dark.webp)](.github/readme/one-dark.webp) | [![在同一窗口比较 Contrast Light 与 Contrast Dark](.github/readme/contrast.webp)](.github/readme/contrast.webp) |

### 让宿主决定何时切换

已有主题选择器的应用，可以在 `gpui_kit::init(cx)` 之后调用一次 `gpui_semi::theme::register(cx)`。它只添加候选项，保留当前主题和先注册的同名配置。菜单回调中再选择一对主题。

```rust
use gpui_kit::{App, component::ThemeMode};
use gpui_semi::theme;

// 保留窗口当前的亮暗模式。
fn choose_one(cx: &mut App) -> Result<(), theme::ThemeNotFound> {
    theme::apply(theme::ONE_LIGHT, theme::ONE_DARK, cx)
}

// 同时选择高对比度配色并进入暗色模式。
fn choose_contrast_dark(cx: &mut App) -> Result<(), theme::ThemeNotFound> {
    theme::apply_with_mode(
        theme::CONTRAST_LIGHT,
        theme::CONTRAST_DARK,
        ThemeMode::Dark,
        cx,
    )
}
```

两个名称和明暗模式都通过校验后，窗口才会更新。选择失败时返回 `ThemeNotFound`，原主题保留。选中 One Dark 后调用 `gpui_semi::toggle_mode(cx)` 会切换到 One Light。完整选择器见 [Gallery 主题菜单](examples/gallery/view/themes.rs)。

<details>
<summary><strong>添加自己的亮暗配色</strong> · 注册一组自定义品牌色</summary>

**要保留 Semi 的其他配色，请从完整主题开始。** GPUI Kit 1.0.0 会用对应亮暗模式的默认配色补齐省略的 `colors` 字段。即使当前使用 Semi，只写 `primary.*` 也会改变成功、警告、危险按钮和弹层的外观。

1. 将 [Semi 的完整配置](themes/semi.json) 复制到应用的 `src/ocean.json`。保留两项的 `mode`、`radius`、`radius.lg`、`shadow` 和其他颜色。
2. 把顶层 `name` 改为 `Ocean`，将 `themes` 数组中两项的 `name` 分别改为 `Ocean Light` 和 `Ocean Dark`。注册时同名配置会保留先注册的版本。
3. 在各自的 `colors` 中按下表修改字段。每行列出的键使用同一颜色。

| 颜色键 | Ocean Light | Ocean Dark |
| --- | --- | --- |
| `primary.background`、`ring`、`caret`、`link` | `#006D77` | `#69D8CD` |
| `button.foreground`、`tab.active.foreground`、`slider.background` | `#006D77` | `#69D8CD` |
| `primary.foreground` | `#FFFFFF` | `#102A2C` |
| `primary.hover.background`、`link.hover` | `#005F68` | `#8BE8DE` |
| `primary.active.background`、`link.active` | `#004B53` | `#B6F5EC` |

将下面的函数放在 `src/main.rs`，在 [启动示例](#快速接入) 的 `gpui_semi::init(cx);` 之后、开窗之前调用 `install_ocean(cx).expect("检查 Ocean 主题配置");`。配置会在编译时嵌入应用，修改文件后需要重新编译。

```rust
use gpui_kit::{App, component::ThemeRegistry};
use gpui_semi::theme;

fn install_ocean(cx: &mut App) -> gpui_kit::Result<()> {
    ThemeRegistry::global_mut(cx).load_themes_from_str(include_str!("ocean.json"))?;
    theme::apply("Ocean Light", "Ocean Dark", cx)?;
    Ok(())
}
```

侧栏和表格仍沿用 Semi 的选中色。若要一起调整，可修改 `sidebar.primary.background`、`list.active.background` 和 `table.active.background`，保留色值末两位的透明度。移植 Zed 配色时，可参考 [One 的配置](themes/one/one.json)，把 `appearance` 和 `style` 映射到 Kit 的 `mode` 和 `colors`。

</details>

<details>
<summary><strong>在设置页预览另一套配色</strong> · 保持整个应用的外观不变</summary>

`theme::preview` 返回一份独立的主题快照。局部卡片显式使用其中的颜色，其他通过 `cx.theme()` 取色的子控件仍跟随全局主题。找不到名称时返回 `None`。

```rust
use gpui_kit::{App, Div, ParentElement as _, Styled as _, div};
use gpui_semi::theme;

fn preview_card(name: &str, cx: &App) -> Option<Div> {
    let local = theme::preview(name, cx)?;
    Some(
        div()
            .p_4()
            .rounded(local.radius_lg)
            .bg(local.background)
            .text_color(local.foreground)
            .child(name.to_owned())
            .child(div().text_color(local.primary).child("主色文字")),
    )
}
```

详见 [ThemeVariantScope 示例](examples/gallery/view/resources.rs) 和[成对配置的补齐逻辑](src/theme/tokens.rs)。

</details>

## 控件用法

[按钮和输入框](#按钮和输入框) · [选择与开关](#选择与开关) · [日期与时间](#日期与时间) · [弹层和反馈](#弹层和反馈) · [头像与状态标签](#头像与状态标签)

下面的 Rust 片段各自包含所需的导入，可以单独放进已有应用的视图模块。`gpui_semi` 提供外观、构造器和状态辅助类型，应用持有输入值、选择状态和业务数据。示例中的 `id` 要在各自的作用域内保持唯一和稳定。

### 按钮和输入框

| 按钮外观与尺寸 | 填充式输入框与焦点 |
| :---: | :---: |
| [![四种按钮外观、语义色、禁用和图标尺寸](.github/readme/buttons.webp)](.github/readme/buttons.webp) | [![暗色文本框的前后缀、尺寸、禁用和聚焦效果](.github/readme/inputs.webp)](.github/readme/inputs.webp) |

`ButtonKind` 决定语义色，有 `Primary`、`Secondary`、`Tertiary`、`Success`、`Warning` 和 `Danger`。`ButtonAppearance` 决定外观，有 `Light`、`Solid`、`Outline` 和 `Borderless`。已有按钮只想换外观时，导入 `SemiButton as _`，直接调用 `.light(...)`、`.solid(...)`、`.outlined(...)` 或 `.borderless(...)`。

让输入框和右侧操作按钮共用一个 `Size`。`Small`、`Medium`、`Large` 分别对应 24、32、40 像素。

```rust
use gpui_kit::component::{
    Size,
    button::Button,
    h_flex,
    input::{Input, InputState},
};
use gpui_kit::{App, Entity, IntoElement, ParentElement as _, Styled as _, div};
use gpui_semi::{ButtonAppearance, ButtonKind, Filled, SemiIcon};

fn search_bar(state: &Entity<InputState>, cx: &App) -> impl IntoElement {
    let size = Size::Medium;
    let input = Filled::new(Input::new(state).cleanable(true)).single_line_size(size);
    let search = ButtonAppearance::Solid.apply_sized(
        Button::new("search").icon(SemiIcon::Search).label("搜索"),
        ButtonKind::Primary,
        size,
        cx,
    );

    h_flex()
        .gap_2()
        .child(div().flex_1().child(input))
        .child(search)
}
```

- `Filled` 是 `Field` 的别名。用 `Field::new(input).appearance(FieldAppearance::Bordered)` 增加描边，或选 `Plain` 保持透明。禁用时给输入控件和外层 `Field` 都传入 `.disabled(true)`，分别控制交互与外观。
- `apply_icon` 适合方形图标按钮。用 `.tooltip(...)` 或无障碍名称说明用途。`apply_disabled` 提供中性禁用色，`apply_split` 给分割按钮的外层与下拉箭头配色。
- 搜索示例只负责布局。输入状态和按钮回调可对照 [输入演示](examples/gallery/view/fields.rs) 与 [DataGrid 筛选](examples/gallery/view/grid.rs)。

<details>
<summary><strong>分割按钮</strong> · 将常用动作和更多操作放在一起</summary>

主操作和下拉箭头使用同一种外观和语义色。下面在主按钮点击和菜单选择时分别显示窗口通知。

```rust
use gpui_kit::App;
use gpui_kit::component::{
    Size, WindowExt as _,
    button::{Button, DropdownButton},
    menu::PopupMenuItem,
};
use gpui_semi::{ButtonAppearance, ButtonKind, FeedbackKind};

fn export_button(cx: &App) -> DropdownButton {
    let style = ButtonAppearance::Outline;
    let kind = ButtonKind::Primary;
    let action = Button::new("export-csv")
        .label("导出 CSV")
        .on_click(|_, window, cx| {
            window
                .push_notification(FeedbackKind::Info.notification("导出格式", "CSV"), cx);
        });
    let split = DropdownButton::new("export")
        .button(style.apply_sized(action, kind, Size::Medium, cx))
        .menu_accessibility_label("更多导出格式")
        .dropdown_menu(|menu, _, _| {
            menu.item(PopupMenuItem::new("导出 JSON").on_click(|_, window, cx| {
                window.push_notification(
                    FeedbackKind::Info.notification("导出格式", "JSON"),
                    cx,
                );
            }))
        });
    style.apply_split(split, kind, cx)
}
```

</details>

### 选择与开关

| 三态与卡片复选 | 开关尺寸、禁用与加载 |
| :---: | :---: |
| [![平台多选、三态全选和导出格式卡片](.github/readme/checkbox.webp)](.github/readme/checkbox.webp) | [![暗色开关在普通、强调、禁用和加载状态下的样式](.github/readme/switch.webp)](.github/readme/switch.webp) |

输入框的选区和撤销历史由 `InputState` 保存，自动同步的开关值则保存在页面字段里。可以用[启动示例](#快速接入)直接试用这个设置页。

1. 保留 `fn main()`，把它之前的全部内容替换成下面的代码。
2. 在 `open_window` 里，把 `|_, cx| cx.new(|_| Demo)` 换成 `|window, cx| cx.new(|cx| Preferences::new(window, cx))`。

```rust
use gpui_kit::component::{
    input::{Input, InputState},
    v_flex,
};
use gpui_kit::{
    AppContext as _, Context, Entity, IntoElement, ParentElement as _, Render, Styled as _,
    Window,
};
use gpui_semi::{Filled, ToggleSwitch};

struct Preferences {
    name: Entity<InputState>,
    sync: bool,
}

impl Preferences {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        Self {
            name: cx.new(|cx| InputState::new(window, cx).placeholder("设备名称")),
            sync: true,
        }
    }
}

impl Render for Preferences {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        v_flex()
            .p_4()
            .gap_3()
            .child(Filled::new(Input::new(&self.name).aria_label("设备名称")))
            .child(
                ToggleSwitch::new("sync")
                    .label("自动同步")
                    .checked(self.sync)
                    .on_change(cx.listener(|this, value: &bool, _, cx| {
                        this.sync = *value;
                        cx.notify();
                    })),
            )
    }
}
```

| 场景 | 组合方式 | 可运行示例 |
| --- | --- | --- |
| 复选卡片、单选卡片和分段选项 | `ChoiceItem` 构建选项，单选交给 `gpui_kit::base::RadioGroup` 处理键盘焦点 | [CheckBox / RadioButton](examples/gallery/view/choices.rs) |
| 数字步进、自动完成、字段校验 | `NumericUpDown`、`AutoCompleteBox` 和 `DataValidationErrors` | [表单](examples/gallery/view/forms.rs) |
| 进度与滑块联动 | 订阅 `SliderEvent::Change`，持有订阅，在重绘时读取同一个 `SliderState` | [Slider / ProgressBar](examples/gallery/view/ranges.rs) |

### 日期与时间

| 日期区间与快捷选择 | 精确到秒的时间选择 |
| :---: | :---: |
| [![日期范围选择器展开最近 7 天、14 天和 30 天的选项](.github/readme/date.webp)](.github/readme/date.webp) | [![时间选择器弹出时、分、秒滚动列](.github/readme/time.webp)](.github/readme/time.webp) |

`SemiDatePicker` 和 `SemiTimePicker` 使用 Kit 的状态实体。需要 12 小时制或秒精度时，在选择器上显式设置，让输入框与弹出面板的格式一致。

```rust
use gpui_kit::component::{
    date_picker::DatePickerState,
    time_field::{HourCycle, TimeFieldState, TimePrecision},
    v_flex,
};
use gpui_kit::{Entity, IntoElement, ParentElement as _, Styled as _};
use gpui_semi::{SemiDatePicker, SemiTimePicker};

fn schedule(
    date: &Entity<DatePickerState>,
    time: &Entity<TimeFieldState>,
) -> impl IntoElement {
    v_flex()
        .gap_3()
        .child(
            SemiDatePicker::new("date", date)
                .cleanable(true)
                .placeholder("选择日期"),
        )
        .child(
            SemiTimePicker::new("time", time)
                .hour_cycle(HourCycle::H12)
                .precision(TimePrecision::Second),
        )
}
```

参考 [日期和时间的初始化](examples/gallery/view/pickers.rs) 以及 [内嵌日历与分段日期输入](examples/gallery/view/selectors.rs)。

### 弹层和反馈

| 表单对话框 | 右侧偏好设置抽屉 |
| :---: | :---: |
| [![暗色重命名对话框与输入框焦点](.github/readme/dialog.webp)](.github/readme/dialog.webp) | [![在右侧抽屉中调整偏好设置并应用](.github/readme/drawer.webp)](.github/readme/drawer.webp) |

在按钮旁补充信息时使用 `SemiOverlay`。需要用户明确确认或填写更多字段时，使用窗口上的对话框或抽屉。

```rust
use gpui_kit::component::{Placement, button::Button};
use gpui_kit::{App, IntoElement, ParentElement as _, Window};
use gpui_semi::{
    ButtonKind, ModalSize, PopupPlacement, SemiButton as _, SemiDrawer as _, SemiOverlay as _,
};

fn help(cx: &App) -> impl IntoElement {
    Button::new("help")
        .light(ButtonKind::Tertiary, cx)
        .label("生效时间")
        .semi_popover("help-panel", PopupPlacement::BelowStart, cx)
        .child("保存后，下次启动时生效。")
}

fn details(window: &mut Window, cx: &mut App) {
    window.open_drawer(Placement::Right, ModalSize::Small, cx, |sheet, _, _| {
        sheet.title("项目详情").child("最近更新")
    });
}
```

[对话框与抽屉示例](examples/gallery/view/modals.rs) 展示如何处理遮罩、校验和取消。[气泡与菜单示例](examples/gallery/view/overlays.rs) 展示如何根据窗口空间改变弹出方向。需要轻量反馈时，用 `FeedbackKind::Success.light_notification` 创建通知并传给 `window.push_notification`。

### 头像与状态标签

将 `SemiBadge` 叠在头像上，用 `SemanticColor` 表示未读消息和在线状态。状态标签同时显示文字，用户不必只凭颜色判断含义。

```rust
use gpui_kit::{IntoElement, ParentElement as _, Styled as _, component::h_flex};
use gpui_semi::{SemanticColor, SemiAvatar, SemiBadge, SemiTag};

fn member(unread: usize) -> impl IntoElement {
    h_flex()
        .items_center()
        .gap_3()
        .child(
            SemiBadge::count("messages", unread)
                .color(SemanticColor::Danger)
                .child(SemiAvatar::new("owner", "林晓")),
        )
        .child(SemiTag::new("在线").color(SemanticColor::Success))
}
```

在列表中重复渲染时，用成员 ID 区分每一行的徽章和头像。多人场景可参考 [头像组与溢出计数](examples/gallery/view/identity.rs)。

## 数据表格

展示少量数据可以用 [`SemiTableView`](src/components/collections/table.rs)。它默认支持拖动分隔线调整相邻列宽，用 `.resizable(false)` 可以关闭。需要虚拟滚动、排序、固定列、行选择或单元格编辑时，用 [`SemiDataGrid`](src/components/data_grid/mod.rs) 连接 Kit 的 `TableState<D>`。

<picture>
  <source media="(prefers-color-scheme: dark)" srcset=".github/readme/grid-dark.webp">
  <img alt="按风格分组的音乐库，第一行的艺人单元格正在编辑，表头和曲名列保持可见" src=".github/readme/grid-light.webp" width="100%">
</picture>

### 试一遍完整的编辑流程

运行 `cargo run --locked --example gallery -- --page DataGrid`，将「不分组」改为「按风格」。双击一首曲目的风格单元格，换一个风格并回车，观察这条记录移到新的组中。再把发行年份清空，按回车查看错误，按 `Esc` 放弃这次修改。

| 在音乐库示例中 | 操作与结果 |
| --- | --- |
| 表格获得焦点 | `↑` / `↓` 选行，`←` / `→` 切换编辑列，`F2` 或 `Enter` 进入编辑 |
| 编辑单元格 | `Enter` 校验并保存，`Esc` 取消，`Tab` / `Shift Tab` 保存后跳到下一格或上一格 |
| 选中分组标题 | `←` 收起，`→` 展开，空格切换折叠状态 |
| 选中数据行 | 空格切换勾选。开启「三态勾选」后，可在未选、已选、部分选中之间循环 |
| 多列排序 | 点击表头排序箭头，按住 `Shift` 再点另一列的箭头 |
| 编辑框失焦 | 有效值自动写回，无效值恢复原值并显示原因。音乐库的修改仅保存在本次运行中 |

### 接入自己的数据

用 `TableDelegate` 描述列和单元格，把 `TableState` 实体保存在视图中。将表格放在宽高确定的容器里，重绘时复用实体，从而保留选中行、滚动位置和列宽。

```rust
use gpui_kit::component::table::{TableDelegate, TableState};
use gpui_kit::{Entity, IntoElement};
use gpui_semi::SemiDataGrid;

fn results<D: TableDelegate>(state: &Entity<TableState<D>>) -> impl IntoElement {
    SemiDataGrid::new(state)
        .accessibility_label("查询结果")
        .striped(true)
        .compact(true)
}
```

| 要实现的行为 | 库提供 | 在应用中完成 |
| --- | --- | --- |
| 分组和折叠 | `GridGroups`、`GridRow`、`GridGroupHeader` | [按筛选和排序后的 ID 重建可见行](examples/gallery/view/grid.rs)，在分组标题上绑定折叠操作 |
| 单元格编辑 | `GridCellEditor` 维护文本或数字草稿，发出 `GridEditEvent` | [保存编辑会话与订阅](examples/gallery/view/grid/editing.rs)，根据稳定的记录 ID 和列键定位写回目标 |
| 校验和失焦 | `set_error` 保留草稿并显示错误 | [定义字段校验规则](examples/gallery/view/grid/tracks.rs)，决定保存、取消和失焦时如何处理 |
| 行内勾选 | `GridCheckBox` 提供三态切换和表头汇总 | 决定全选覆盖哪些记录。示例只汇总展开组中的可见数据行 |

<details>
<summary><strong>分组示例</strong> · 收起已完成的任务，仍保留分组计数</summary>

`GridGroups::rows` 按分组键第一次出现的顺序生成标题行和数据行。下例传入稳定的任务 ID。收起分组后，标题仍然带有匹配到的任务数。

```rust
use gpui_semi::{GridGroups, GridRow};

fn visible_tasks() -> Vec<GridRow<&'static str, u32>> {
    let mut groups = GridGroups::default();
    groups.set_collapsed("已完成", true);
    groups.rows([101, 204, 305], |id| {
        if *id == 204 { "已完成" } else { "待办" }
    })
}
```

返回顺序为「待办（2）」、任务 101、任务 305、「已完成（1）」。将结果长度作为 `rows_count`，在 `render_td` 里按 `GridRow::Header` 和 `GridRow::Item` 分别渲染。

排序和折叠会改变行号。编辑时保存记录 ID、列键、编辑器实体和订阅，收到事件后先确认来源仍是当前编辑器。参见[单元格编辑器示例](src/components/data_grid/editor.rs)和[交互回归测试](examples/gallery/view/grid/interaction_tests.rs)。

</details>

## 图标库

`SemiIcon` 内嵌 **512 个单色 SVG**，覆盖 **24 个设计分类**，其中填充 312 个、描边 192 个、AI 8 个。可以直接传给 `Icon::new`、`Button::icon` 或用作子元素。图标跟随文字颜色，使用内嵌数据，无需为这批图标配置文件路径或更换宿主的 `AssetSource`。

<table>
<tr>
<td width="50%"><a href=".github/readme/icons.webp"><img alt="Semi 图标浏览器，含名称搜索、风格过滤、24 个分类和翻页" src=".github/readme/icons.webp" width="100%"></a></td>
<td valign="top">

**从 Gallery 复制到代码**

1. 运行 `cargo run --locked --example gallery -- --page Icon`。
2. 切到「Semi」或「描边」，搜索 `Search`，也可以直接输入 `SemiIconSearchStroked`。
3. 点击图标复制 `SemiIcon::SearchStroked`。按住 `Shift` 点击则复制资源键 `SemiIconSearchStroked`。

「全部」还包含 GPUI Kit 的 Lucide 图标。只看本库的 512 个图标时选择「Semi」。

</td>
</tr>
</table>

```rust
use gpui_kit::component::{ActiveTheme as _, Icon, Sizable as _, button::Button, h_flex};
use gpui_kit::{App, IntoElement, ParentElement as _, Styled as _, px};
use gpui_semi::{ButtonKind, SemiButton as _, SemiIcon};

fn icon_actions(cx: &App) -> impl IntoElement {
    let search = Icon::new(SemiIcon::SearchStroked)
        .with_size(px(20.))
        .text_color(cx.theme().primary);
    let create = Button::new("create")
        .solid(ButtonKind::Primary, cx)
        .icon(SemiIcon::AIWand)
        .label("生成");

    h_flex().gap_2().items_center().child(search).child(create)
}
```

| 用途 | 接口 |
| --- | --- |
| 遍历目录、制作分类筛选 | `SemiIcon::ALL`、`SemiIcon::CATEGORIES` |
| 显示名称、风格和分类 | `icon.name()`、`icon.style()`、`icon.category()` |
| 保存与恢复图标选择 | 用 `icon.key()` 保存，用 `SemiIcon::from_key(...)` 读取，未知键返回 `None` |
| 获取原始 SVG 字节 | `icon.svg()` 返回 `&'static [u8]` |

资源键区分大小写，例如 `SemiIconCheckBoxTick` 和 `SemiIconCheckboxTick` 是两个不同的键。浏览器的宽松搜索与代码中的精确查找分别见 [图标浏览器](examples/gallery/view/resources/icons.rs) 和 [图标接口](src/icons/mod.rs)。

<details>
<summary><strong>维护图标目录</strong> · 校验生成结果</summary>

[导入脚本](scripts/import_semi_icons.py) 从本地 Semi.Avalonia 检出目录读取几何和分类，校验上游提交后生成 [catalog.rs](src/icons/catalog.rs)。日常使用和构建无需执行脚本。

将 `SEMI_AVALONIA` 设置为与脚本中 `REVISION` 一致的本地仓库路径，再运行下列只读检查。

```sh
python3 scripts/import_semi_icons.py "$SEMI_AVALONIA" --check
cargo test --locked --lib icons::tests
```

</details>

## 页面索引

按侧栏顺序列出 12 个分类、64 个演示页。展开分组，点击英文名直达实现文件，也可以复制英文名作为 `--page` 参数。中文名称使用可用于启动的写法，例如 `Label` 对应「标签文本」，`Tag` 对应「标签」。

前 11 个分类沿用 Semi.Avalonia Demo 的顺序，最后一组是 GPUI 扩展。「独立包」是目录分类，颜色选择器和表格已包含在 `gpui-semi` 中。表中也列出了 Kit 原生类型和演示组合，库的完整导出以 [src/lib.rs](src/lib.rs) 为准。

<details>
<summary><strong>概览、资源浏览器与独立包</strong> · 8 页</summary>

| 分类 | 页面与示例源码 | 中文名 | 适合查看 |
| --- | --- | --- | --- |
| 概览 | [`Overview`](examples/gallery/view/resources/overview.rs) | 概览 | 从一组语义色按钮联动日历旁的进度演示 · Gallery 组合 |
|  | [`AboutUs`](examples/gallery/view/resources.rs) | 关于我们 | 项目介绍与外部链接 · `SemiHyperlinkButton` |
| 资源浏览器 | [`Palette`](examples/gallery/view/palette.rs) | 调色板 | 查找并复制颜色键名、HEX、RGB · `ActiveTheme` |
|  | [`HighContrastTheme`](examples/gallery/view/resources.rs) | 高对比度主题 | 查看并启用高对比度配色 · `theme::apply` |
|  | [`Variables`](examples/gallery/view/resources.rs) | 变量 | 查看字号、圆角和间距 · `spacing_tokens()` |
|  | [`Icon`](examples/gallery/view/resources/icons.rs) | 图标 | 按风格、分类和名称浏览图标 · `SemiIcon` |
| 独立包 | [`ColorPicker`](examples/gallery/view/selectors.rs) | 颜色选择器 | 从预设色板选色或输入自定义颜色 · `SemiColorPicker` |
|  | [`DataGrid`](examples/gallery/view/grid.rs) | 数据表格 | 在曲目表中编辑、分组和排序 · `SemiDataGrid` |

</details>

<details>
<summary><strong>基础、按钮与输入</strong> · 16 页</summary>

| 分类 | 页面与示例源码 | 中文名 | 适合查看 |
| --- | --- | --- | --- |
| 基础 | [`TextBlock`](examples/gallery/view/type_samples.rs) | 文本块 | 字号、字重和文本布局 · GPUI 样式 |
|  | [`SelectableTextBlock`](examples/gallery/view/type_samples.rs) | 可选择文本块 | 划选与复制纯文本 · `SemiSelectableText` |
|  | [`Border`](examples/gallery/view/type_samples.rs) | 边框 | 边框、背景与圆角 · GPUI 样式 |
|  | [`PathIcon`](examples/gallery/view/type_samples.rs) | 路径图标 | 调整矢量图标的颜色和尺寸 · `SemiIcon` · `Icon` |
| 按钮 | [`Button`](examples/gallery/view/buttons.rs) | 按钮 | 文字、图标、分割和加载按钮 · `SemiButton` · `ButtonAppearance` |
|  | [`HyperlinkButton`](examples/gallery/view/type_samples.rs) | 超链接按钮 | 可由应用指定目标的文字链接 · `SemiHyperlinkButton` |
|  | [`CheckBox`](examples/gallery/view/choices.rs) | 复选框 | 三态勾选与卡片多选 · `Checkbox` · `ChoiceItem` |
|  | [`RadioButton`](examples/gallery/view/choices.rs) | 单选按钮 | 单选、分段选项与卡片单选 · `ChoiceItem` · `gpui_kit::base::RadioGroup` |
|  | [`ToggleSwitch`](examples/gallery/view/toggles.rs) | 切换开关 | 切换、禁用、加载和不同尺寸 · `ToggleSwitch` |
| 输入 | [`TextBox`](examples/gallery/view/fields.rs) | 文本框 | 清除、密码、前后缀与多行输入 · `Field` · `Filled` |
|  | [`AutoCompleteBox`](examples/gallery/view/forms.rs) | 自动完成框 | 输入文字并从候选项补全 · `AutoCompleteBox` |
|  | [`ComboBox`](examples/gallery/view/fields.rs) | 组合框 | 选择、清除与搜索选项 · `Field` · `Select` |
|  | [`ButtonSpinner`](examples/gallery/view/forms.rs) | 按钮微调器 | 用上下按钮逐项切换任意内容 · `ButtonSpinner` |
|  | [`NumericUpDown`](examples/gallery/view/forms.rs) | 数字上下调节 | 数值步长与范围限制 · `NumericUpDown` |
|  | [`Slider`](examples/gallery/view/ranges.rs) | 滑块 | 单值、区间和刻度 · `SemiSlider` |
|  | [`ManagedFileChooser`](examples/gallery/view/chooser.rs) | 托管文件选择器 | 浏览目录并接收选择事件 · `ManagedFileChooser` |

</details>

<details>
<summary><strong>日期时间与导航</strong> · 12 页</summary>

| 分类 | 页面与示例源码 | 中文名 | 适合查看 |
| --- | --- | --- | --- |
| 日期/时间 | [`Calendar`](examples/gallery/view/selectors.rs) | 日历 | 内嵌日历与区间选择 · `SemiCalendar` |
|  | [`CalendarDatePicker`](examples/gallery/view/selectors.rs) | 日历日期选择器 | 分段输入与弹出日历共享日期 · `DateParts` · `SemiDatePicker` |
|  | [`DatePicker`](examples/gallery/view/pickers.rs) | 日期选择器 | 单日、区间、快捷日期与禁用日期 · `SemiDatePicker` |
|  | [`TimePicker`](examples/gallery/view/pickers.rs) | 时间选择器 | 选择时、分、秒并切换时制 · `SemiTimePicker` |
| 导航 | [`ContentPage`](examples/gallery/view/layout/pages.rs) | 内容页 | 标题和正文组合 · `SemiHeaderedContent` |
|  | [`CarouselPage`](examples/gallery/view/slides.rs) | 轮播页 | 整页轮播 · `SemiCarousel` |
|  | [`DrawerPage`](examples/gallery/view/layout/panes.rs) | 抽屉页 | 侧边抽屉布局 · `SemiSplitView` |
|  | [`NavigationPage`](examples/gallery/view/layout/pages.rs) | 导航页 | 组合导航项与页面内容 · `NavigationItem` |
|  | [`TabbedPage`](examples/gallery/view/layout/pages.rs) | 选项卡页 | 组合选项卡和页面状态 · `SemiTabStrip` |
|  | [`TabControl`](examples/gallery/view/tabs.rs) | 选项卡控件 | 不同外观的原生选项卡 · Kit TabBar |
|  | [`TabStrip`](examples/gallery/view/layout.rs) | 选项卡条 | 受控选项卡条 · `SemiTabStrip` |
|  | [`TreeView`](examples/gallery/view/collections/browsers.rs) | 树形视图 | 树形节点与虚拟滚动 · `SemiTreeView` |

</details>

<details>
<summary><strong>展示与反馈</strong> · 14 页</summary>

| 分类 | 页面与示例源码 | 中文名 | 适合查看 |
| --- | --- | --- | --- |
| 展示 | [`Carousel`](examples/gallery/view/slides.rs) | 轮播 | 轮播内容与循环切换 · `SemiCarousel` |
|  | [`PipsPager`](examples/gallery/view/slides.rs) | 页码器 | 让圆点页码与轮播共享状态 · `SemiPipsPager` |
|  | [`Expander`](examples/gallery/view/layout.rs) | 展开器 | 展开和收起内容 · `SemiExpander` |
|  | [`Flyout`](examples/gallery/view/type_samples.rs) | 弹出层 | 在按钮附近展开内容 · `SemiOverlay` |
|  | [`HeaderedContentControl`](examples/gallery/view/layout.rs) | 标题内容控件 | 组合标题、操作区和内容 · `SemiHeaderedContent` |
|  | [`Label`](examples/gallery/view/type_samples.rs) | 标签文本 | 点击标签聚焦输入框 · Gallery 组合 |
|  | [`ListBox`](examples/gallery/view/collections/browsers.rs) | 列表框 | 虚拟列表与选中状态 · `SemiListBox` |
|  | [`SplitView`](examples/gallery/view/layout/panes.rs) | 分割视图 | 内嵌、覆盖和紧凑侧栏 · `SemiSplitView` |
|  | [`Tooltip`](examples/gallery/view/overlays.rs) | 工具提示 | 悬停显示提示 · `SemiOverlay` |
|  | [`TableView`](examples/gallery/view/collections/data.rs) | 表格视图 | 展示轻量表格 · `SemiTableView` |
| 反馈 | [`DataValidationErrors`](examples/gallery/view/forms.rs) | 数据验证错误 | 在字段下方提示校验错误 · `DataValidationErrors` |
|  | [`Notification`](examples/gallery/view/feedback.rs) | 通知 | 通知位置与显示时长 · `FeedbackKind` |
|  | [`ProgressBar`](examples/gallery/view/ranges.rs) | 进度条 | 滑块联动条形与环形进度 · `SemiProgress` · `ProgressCircle` |
|  | [`RefreshContainer`](examples/gallery/view/collections/data.rs) | 刷新容器 | 接收刷新请求并结束刷新 · `SemiRefreshContainer` |

</details>

<details>
<summary><strong>其他与 GPUI 扩展</strong> · 14 页</summary>

| 分类 | 页面与示例源码 | 中文名 | 适合查看 |
| --- | --- | --- | --- |
| 其他 | [`CommandBar`](examples/gallery/view/collections/tools.rs) | 命令栏 | 共享命令与工具栏操作 · `SemiCommandBar` |
|  | [`GridSplitter`](examples/gallery/view/layout/panes.rs) | 网格分割器 | 拖动分隔条调整面板宽度 · `SemiGridSplitter` |
|  | [`Menu`](examples/gallery/view/collections/tools.rs) | 菜单 | 共享命令与上下文菜单 · `SemiMenu` |
|  | [`ScrollViewer`](examples/gallery/view/layout/pages.rs) | 滚动视图 | 滚动容器和位置控制 · `ScrollHandle` |
|  | [`ThemeVariantScope`](examples/gallery/view/resources.rs) | 主题变体范围 | 局部预览另一套主题 · `theme::preview` |
|  | [`WindowCustomizationsPage`](examples/gallery/view/resources.rs) | 窗口自定义页 | 窗口行为和标题栏示例 · Gallery 组合 |
| GPUI 扩展 | [`Tag`](examples/gallery/view/tags.rs) | 标签 | 语义色、外观和可关闭标签 · `SemiTag` |
|  | [`Badge`](examples/gallery/view/identity.rs) | 徽章 | 计数、圆点和叠放位置 · `SemiBadge` |
|  | [`Avatar`](examples/gallery/view/identity.rs) | 头像 | 单个头像、头像组与溢出计数 · `SemiAvatar` · `SemiAvatarGroup` |
|  | [`Alert`](examples/gallery/view/feedback.rs) | 提示 | 行内提示与语义色 · `FeedbackKind` |
|  | [`Dialog`](examples/gallery/view/modals.rs) | 对话框 | 确认、表单校验和遮罩 · `SemiDialog` |
|  | [`Drawer`](examples/gallery/view/modals.rs) | 抽屉 | 四向抽屉与偏好设置 · `SemiDrawer` |
|  | [`Popover`](examples/gallery/view/overlays.rs) | 气泡卡片 | 气泡卡片、方向和箭头 · `SemiOverlay` |
|  | [`DropdownMenu`](examples/gallery/view/overlays.rs) | 下拉菜单 | 按钮下拉与菜单项 · `SemiOverlay` |

</details>

## 常见问题

<details>
<summary>只想加主题，已有的窗口、菜单和图标要改吗？</summary>

在宿主已有的 `gpui_kit::init(cx)` 之后调用 `theme::register(cx)`，再从宿主的设置页按需调用 `theme::apply`。现有的 `AssetSource`、窗口和菜单可以继续使用。Gallery 的透明标题栏、macOS 菜单和中文区域设置都在 [示例入口](examples/gallery/main.rs) 及其子模块中配置。

</details>

<details>
<summary>为什么提示两个同名的 App、Entity 或 Window 类型不兼容？</summary>

在应用目录运行 `cargo tree -d`，检查是否同时解析了不同版本或不同来源的 `gpui`、`gpui-kit`、`gpui-component`。使用 Git 依赖时也请检查宿主的 `Cargo.lock`，确认实际使用的提交。

再核对导入路径。例如 `ChoiceItem::radio`、`radio_card` 和 `segment` 返回 `gpui_kit::base::Radio`，请搭配 `gpui_kit::base::RadioGroup`。同名的 `gpui_kit::component::radio::RadioGroup` 接收另一种单选项。

</details>

<details>
<summary>换主题后，局部预览和按钮为什么会显示不同的颜色？</summary>

`theme::preview` 返回独立快照。手动使用快照颜色的元素会采用预览色，读取 `cx.theme()` 的按钮仍然显示全局配色。需要整套界面一起切换时调用 `theme::apply` 或 `theme::apply_with_mode`。在 `render` 中读取当前颜色，避免把上次主题的颜色长期存进视图状态。

</details>

<details>
<summary>为什么输入框重绘后丢字，或开关点完又弹回去？</summary>

将 `Entity<InputState>` 保存在视图里，初始化一次，渲染时把引用传给 `Input::new`。受控开关需要在 `on_change` 里保存新值并调用 `cx.notify()`。若使用 `cx.subscribe`，还需持有返回的 `Subscription`。可对照[概览的状态管理](examples/gallery/view/resources/overview.rs)。

</details>

<details>
<summary>为什么 Semi 图标能显示，Kit 的箭头或清除按钮却是空白？</summary>

`SemiIcon` 自带 SVG 数据。Kit 自带的图标仍需宿主加载相应资源。新建应用可按[最小示例](#快速接入)加载 `assets::Assets`，已有自定义加载器时则要保证 Kit 所需的图标路径仍可解析。Gallery 使用 `assets::AllAssets`，让图标浏览器也能展示 Lucide 目录。

</details>

## 开发与验证

### 从哪里开始读源码

| 想修改的内容 | 入口 |
| --- | --- |
| 应用可以直接导入的类型和方法 | [crate 文档与公开导出](src/lib.rs) |
| 主题注册、亮暗切换和缺省值 | [主题入口](src/theme/mod.rs) · [成对配置](src/theme/tokens.rs) · [语义配色](src/theme/colors.rs) |
| 控件实现与通用尺寸 | [组件模块](src/components/mod.rs) · [尺寸和字重](src/styles/mod.rs) |
| 侧栏分类、新页面和示例状态 | [目录定义](examples/gallery/view/navigation.rs) · [页面分发](examples/gallery/view/samples.rs) · [窗口视图](examples/gallery/view.rs) |
| 图标和主题资源 | [图标接口](src/icons/mod.rs) · [主题文件](themes/) |
| 编写自己的 GPUI 主题库 | [随仓库提供的开发技能](skills/gpui-theme-library/SKILL.md) · [最小主题库模板](skills/gpui-theme-library/assets/kit-starter/) |

### 运行检查

在仓库根目录执行。`cargo test --workspace` 会运行库测试、字体适配测试、Gallery 交互测试和文档示例，截图程序复用的视图测试可以单独运行。

```sh
cargo fmt --all --check
cargo build --locked --lib
cargo test --workspace --locked
cargo test --locked --example screenshot
cargo clippy --workspace --locked --all-targets -- -D warnings
cargo doc --locked --no-deps --lib --open
```

### 依赖审计

GPUI Kit 1.0.0 的默认后端使用 GPUI 0.3.0。[根清单](Cargo.toml) 固定了兼容的上游修订，首次构建需要拉取 Git 依赖。安装 `cargo-deny` 和 `cargo-audit` 后，可以分别检查依赖图和锁文件。

```sh
cargo deny --locked check advisories
cargo audit --deny unmaintained
```

| 原依赖 | 当前实现 |
| --- | --- |
| `paste` | [宏适配层](compat/paste/src/lib.rs) 将宏调用转给 `pastey`。 |
| `ttf-parser` | [字体适配层](compat/ttf-parser/src/lib.rs) 用 Skrifa 查询 SVG 回退字体和彩色字形。给 `cosmic-text` 使用的 [fontdb 修订](https://github.com/RazrFalcon/fontdb/commit/cfdeae0fdb5c82c1b446263522bfdb16352de19b) 与 0.24.0 源码相同，内置了读取字体元数据所需的少量解析代码。 |
| `zbus_names`、`zvariant`、`zvariant_derive` | [GPUI](https://github.com/zed-industries/gpui/commit/6120633243ce027e4ce908865e8e4dccdea46853)、[桌面设置](compat/ashpd/src/lib.rs) 和 [Nexaccess 的 Unix 适配器](https://github.com/thirawat27/nexaccess/tree/v0.3.2) 共用 zbus 6，保留桌面门户与 AT-SPI 无障碍支持。 |

**在宿主应用中复用**时，将本仓库检出到应用旁边，把 [Cargo.toml](Cargo.toml) 的整个 `[patch.crates-io]` 段合并到应用的工作区根清单，保留各个 `rev`。当 `try-semi/` 和 `semi.gpui/` 位于同一目录下时，将其中三个本地路径调整如下。

```toml
ashpd = { path = "../semi.gpui/compat/ashpd" }
paste = { path = "../semi.gpui/compat/paste" }
ttf-parser = { path = "../semi.gpui/compat/ttf-parser" }
```

在应用根目录运行 `cargo check` 更新锁文件，再运行上述审计命令。用 `cargo tree --target all` 可看到版本带 `+semi` 的本地适配层。

[Cargo 的根补丁](https://doc.rust-lang.org/cargo/reference/overriding-dependencies.html#the-patch-section) 作用于整个依赖图，单独引用本库或安装打包产物都不会继承它们。字体和桌面设置适配层只覆盖这里用到的接口。启用 `gpui-fast` 或有其他依赖需要完整的 `ttf-parser 0.25`、`ashpd 0.13` 接口时，请勿直接套用这组补丁。

### 复现界面截图

[截图程序](examples/screenshot.rs) 使用 GPUI 0.3 的 macOS 离屏窗口绘制真实控件。下面的命令分别截取概览、One Dark 调色板，以及按风格分组后正在编辑艺人名称的表格。

```sh
cargo run --locked --example screenshot -- target/overview.png \
  --page Overview --size 1200x624 --hover 80,26

cargo run --locked --example screenshot -- target/palette.png \
  --page Palette --zed --dark --size 1080x615 --click 331,58 --hover 85,30

cargo run --locked --example screenshot -- target/grid.png \
  --page DataGrid --size 1280x765 \
  --click 650,110 --click 643,178 --double-click 616,244 --hover 1000,31
```

`--scroll` 先滚动页面，随后按参数顺序执行 `--click` 和 `--double-click`，最后执行 `--hover`。坐标以窗口左上角为原点，使用逻辑像素。若拿到的是 2 倍 Retina 图片，量出的像素坐标要除以 2。字体、平台或窗口尺寸变化时，点击位置也可能需要调整。

## 资源与致谢

Semi.GPUI 采用 [MIT 许可证](LICENSE)。随库分发的图标和配色保留各自的版权声明与许可证。

- [GPUI Kit](https://gpui-kit.com) 提供窗口、控件、状态和主题注册表。
- [Semi Design](https://github.com/DouyinFE/semi-design) 提供设计参考和图标资源。[Semi.Avalonia](https://github.com/irihitech/Semi.Avalonia) 提供演示布局参考、图标几何与分类。相应许可见 [Semi Design](src/icons/LICENSE-Semi.Design) 和 [Semi.Avalonia](src/icons/LICENSE-Semi.Avalonia)。
- One 系列基于 [Zed One 配色](https://github.com/zed-industries/zed/tree/635c316ad0416d98d06e4d6f2262bb8b85fc6e43/assets/themes/one) 适配，保留[原始许可](themes/one/LICENSE)。

[返回顶部](#semigpui)
