//! 每个示例的状态跟随窗口，输入框、步进按钮和校验提示可分别交互。

use super::{Gallery, Page, demo_group};
use gpui_kit::base::TestSupportExt as _;
use gpui_kit::component::{
    ActiveTheme as _, Icon, IconName, Sizable as _, Size,
    button::Button,
    checkbox::Checkbox,
    h_flex,
    input::{Input, InputEvent, InputState},
    v_flex,
};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use gpui_semi::{
    AutoCompleteBox, AutoCompleteState, ButtonKind, ButtonSpinner, DataValidationErrors,
    FieldAppearance, Filled, NumericUpDown, SemiButton as _, SpinDirection, SpinnerPlacement,
};

#[cfg(test)]
#[path = "forms/tests.rs"]
mod tests;

const DAYS: [&str; 7] = [
    "星期一",
    "星期二",
    "星期三",
    "星期四",
    "星期五",
    "星期六",
    "星期日",
];
const CITIES: [&str; 12] = [
    "北京", "上海", "广州", "深圳", "杭州", "南京", "成都", "重庆", "西安", "长沙", "台北", "北海",
];
const TOOLS: [&str; 8] = [
    "Rust",
    "Ruby",
    "TypeScript",
    "JavaScript",
    "Swift",
    "Python",
    "Kotlin",
    "Dart",
];

pub(super) struct Forms {
    quantity: Entity<InputState>,
    price: Entity<InputState>,
    percent: Entity<InputState>,
    sizes: [Entity<InputState>; 3],
    city: AutoCompleteState,
    tool: AutoCompleteState,
    positions: [usize; 3],
    show_buttons: bool,
    allow_spin: bool,
    name: Entity<InputState>,
    email: Entity<InputState>,
    submitted: bool,
    touched: [bool; 2],
    _updates: [Subscription; 2],
}

impl Forms {
    pub(super) fn new(window: &mut Window, cx: &mut Context<Gallery>) -> Self {
        let mut number = |initial: &'static str, increment, max| {
            cx.new(|cx| {
                InputState::new(window, cx)
                    .default_value(initial)
                    .step(increment)
                    .min(0.)
                    .max(max)
            })
        };
        let quantity = number("3", 1., 10.);
        let price = number("29.50", 0.5, 1000.);
        let percent = number("60", 10., 100.);
        let sizes = std::array::from_fn(|_| number("12", 1., 100.));
        let mut completion = |placeholder: &'static str, choices: &'static [&'static str]| {
            let input = cx.new(|cx| InputState::new(window, cx).placeholder(placeholder));
            AutoCompleteState::new(&input, choices.iter().copied(), window, cx)
        };
        let city = completion("输入城市，例如「北」", &CITIES);
        let tool = completion("尝试输入 script 或 rust", &TOOLS);
        let name = cx.new(|cx| InputState::new(window, cx).placeholder("请输入姓名"));
        let email = cx.new(|cx| InputState::new(window, cx).placeholder("name@example.com"));
        let updates = std::array::from_fn(|idx| {
            cx.subscribe(
                [&name, &email][idx],
                move |this, _, event: &InputEvent, cx| {
                    match event {
                        InputEvent::Blur => this.forms.touched[idx] = true,
                        InputEvent::Change => this.forms.submitted = false,
                        InputEvent::PressEnter { .. } => this.forms.submit(),
                        _ => return,
                    }
                    cx.notify();
                },
            )
        });
        Self {
            quantity,
            price,
            percent,
            sizes,
            city,
            tool,
            positions: [0, 1, 2],
            show_buttons: true,
            allow_spin: true,
            name,
            email,
            touched: [false; 2],
            submitted: false,
            _updates: updates,
        }
    }

    fn submit(&mut self) {
        self.touched.fill(true);
        self.submitted = true;
    }

    fn errors(&self, cx: &App) -> [Option<&'static str>; 2] {
        let name = self.name.read(cx).value();
        let email = self.email.read(cx).value();
        let valid_email = email.trim().split_once('@').is_some_and(|(local, host)| {
            !local.is_empty()
                && !host.contains('@')
                && !email.trim().contains(char::is_whitespace)
                && host.contains('.')
                && host.split('.').all(|part| !part.is_empty())
        });
        [
            (self.touched[0] && !(2..=20).contains(&name.trim().chars().count()))
                .then_some("姓名需填写 2 到 20 个字符"),
            (self.touched[1] && !valid_email).then_some("请填写有效的电子邮箱"),
        ]
    }
}

fn labeled(name: &'static str, field: impl IntoElement, cx: &App) -> Div {
    v_flex()
        .w(px(196.))
        .max_w_full()
        .gap_2()
        .child(
            div()
                .text_sm()
                .text_color(cx.theme().muted_foreground)
                .child(name),
        )
        .child(field)
}

fn row() -> Div {
    h_flex().flex_wrap().w_full().gap_4()
}

fn page() -> Div {
    v_flex().w_full().gap_2()
}

impl Gallery {
    pub(super) fn render_forms(&self, cx: &Context<Self>) -> Div {
        match self.page {
            Page::NumericUpDown => self.render_numbers(cx),
            Page::ButtonSpinner => self.render_spinners(cx),
            Page::AutoCompleteBox => self.render_completions(cx),
            Page::DataValidationErrors => self.render_validation(cx),
            _ => unreachable!("非表单页面"),
        }
    }

    fn render_numbers(&self, cx: &App) -> Div {
        let forms = &self.forms;
        let unit = |text: &'static str| div().text_color(cx.theme().muted_foreground).child(text);
        let basic = row()
            .child(labeled(
                "数量 · 0 到 10",
                NumericUpDown::new("quantity", &forms.quantity)
                    .accessibility_label("数量")
                    .split(true),
                cx,
            ))
            .child(labeled(
                "单价 · 每次 0.50",
                NumericUpDown::new("price", &forms.price)
                    .prefix(unit("¥"))
                    .accessibility_label("单价"),
                cx,
            ))
            .child(labeled(
                "进度 · 仅键盘步进",
                NumericUpDown::new("percentage", &forms.percent)
                    .accessibility_label("进度")
                    .stepper(false)
                    .suffix(unit("%")),
                cx,
            ));
        let sizes = row().children(
            [
                ("小尺寸", Size::Small, FieldAppearance::Filled),
                ("描边", Size::Medium, FieldAppearance::Bordered),
                ("大尺寸 · 禁用", Size::Large, FieldAppearance::Filled),
            ]
            .into_iter()
            .enumerate()
            .map(|(index, (label, size, appearance))| {
                labeled(
                    label,
                    NumericUpDown::new(("number-size", index), &forms.sizes[index])
                        .accessibility_label(label)
                        .with_size(size)
                        .appearance(appearance)
                        .disabled(index == 2),
                    cx,
                )
            }),
        );
        page()
            .child(demo_group("数值与步长", basic, cx))
            .child(demo_group("尺寸和外观", sizes, cx))
            .child(
                div()
                    .px_3()
                    .text_sm()
                    .text_color(cx.theme().muted_foreground)
                    .child("聚焦后按 ↑ 或 ↓ 调整数值，离开输入框时校正超出范围的数值。"),
            )
    }

    fn render_completions(&self, cx: &App) -> Div {
        let field = |input: AutoCompleteBox, note: &'static str| {
            v_flex()
                .gap_2()
                .child(div().w(px(320.)).max_w_full().child(input))
                .child(
                    div()
                        .text_sm()
                        .text_color(cx.theme().muted_foreground)
                        .child(note),
                )
        };
        page()
            .child(demo_group(
                "自由输入与候选",
                field(
                    AutoCompleteBox::new("city-entry", &self.forms.city)
                        .accessibility_label("城市")
                        .cleanable(true),
                    "输入关键词后用 ↑ ↓ 选择，按 Enter 填入候选，按 Esc 保留原文。",
                ),
                cx,
            ))
            .child(demo_group(
                "忽略大小写",
                field(
                    AutoCompleteBox::new("tool-entry", &self.forms.tool)
                        .accessibility_label("编程语言")
                        .appearance(FieldAppearance::Bordered),
                    "按名称的一部分进行匹配，也可以填写列表外的编程语言。",
                ),
                cx,
            ))
    }

    fn render_spinners(&self, cx: &Context<Self>) -> Div {
        let options = row()
            .child(
                Checkbox::new("spin-show")
                    .label("显示按钮")
                    .checked(self.forms.show_buttons)
                    .on_change(cx.listener(|this, value: &bool, _, cx| {
                        this.forms.show_buttons = *value;
                        cx.notify();
                    })),
            )
            .child(
                Checkbox::new("spin-enable")
                    .label("允许步进")
                    .checked(self.forms.allow_spin)
                    .on_change(cx.listener(|this, value: &bool, _, cx| {
                        this.forms.allow_spin = *value;
                        cx.notify();
                    })),
            );
        let spin = |id: &'static str, index: usize, placement, options: &'static [&'static str]| {
            let label = options[self.forms.positions[index]];
            ButtonSpinner::new(id, label)
                .placement(placement)
                .show_buttons(self.forms.show_buttons)
                .disabled(!self.forms.allow_spin)
                .on_spin(cx.listener(move |this, direction: &SpinDirection, _, cx| {
                    let position = &mut this.forms.positions[index];
                    *position = match direction {
                        SpinDirection::Increase => (*position + 1) % options.len(),
                        SpinDirection::Decrease => (*position + options.len() - 1) % options.len(),
                    };
                    cx.notify();
                }))
        };
        let choices = row()
            .child(labeled(
                "星期 · 右侧",
                spin("weekday-spin", 0, SpinnerPlacement::Right, &DAYS).accessibility_label("星期"),
                cx,
            ))
            .child(labeled(
                "播放速度 · 左侧",
                spin(
                    "speed-spin",
                    1,
                    SpinnerPlacement::Left,
                    &["0.75 ×", "1.0 ×", "1.25 ×", "1.5 ×", "2.0 ×"],
                )
                .accessibility_label("播放速度"),
                cx,
            ))
            .child(labeled(
                "城市 · 两侧",
                spin("city-spin", 2, SpinnerPlacement::Split, &CITIES)
                    .accessibility_label("城市")
                    .child(
                        Icon::new(gpui_kit::assets::IconName::Globe)
                            .small()
                            .text_color(cx.theme().primary),
                    )
                    .child(CITIES[self.forms.positions[2]]),
                cx,
            ));
        page()
            .child(demo_group("交互状态", options, cx))
            .child(demo_group("循环步进", choices, cx))
    }

    fn render_validation(&self, cx: &Context<Self>) -> Div {
        let forms = &self.forms;
        let errors = forms.errors(cx);
        let inputs = v_flex()
            .gap_4()
            .max_w_full()
            .w(px(356.))
            .children(
                [
                    ("姓名", "validate-name", "name-error", &forms.name),
                    ("邮箱", "validate-email", "email-error", &forms.email),
                ]
                .into_iter()
                .zip(errors)
                .map(|((label, id, error_id, state), error)| {
                    v_flex()
                        .gap_1p5()
                        .child(
                            h_flex()
                                .gap_1()
                                .child(label)
                                .child(div().text_color(cx.theme().danger).child("*")),
                        )
                        .child(
                            DataValidationErrors::new(
                                error_id,
                                Filled::new(
                                    Input::new(state).id(id).aria_label(label).cleanable(true),
                                ),
                            )
                            .when_some(error, |field, error| field.error(error)),
                        )
                }),
            )
            .child(
                h_flex()
                    .gap_3()
                    .child(
                        Button::new("validate-form")
                            .solid(ButtonKind::Primary, cx)
                            .label("校验表单")
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.forms.submit();
                                cx.notify();
                            })),
                    )
                    .child(
                        Button::new("reset-form")
                            .light(ButtonKind::Tertiary, cx)
                            .label("重置")
                            .on_click(cx.listener(|this, _, window, cx| {
                                for field in [&this.forms.name, &this.forms.email] {
                                    field.update(cx, |input, cx| input.set_value("", window, cx));
                                }
                                this.forms.touched.fill(false);
                                this.forms.submitted = false;
                                cx.notify();
                            })),
                    )
                    .when(
                        forms.submitted && errors.iter().all(Option::is_none),
                        |bar| {
                            bar.child(
                                h_flex()
                                    .id("validated")
                                    .test_support()
                                    .role(Role::Status)
                                    .aria_label("校验通过")
                                    .gap_1()
                                    .text_color(cx.theme().success)
                                    .child(Icon::new(IconName::Check).small())
                                    .child("校验通过"),
                            )
                        },
                    ),
            );
        page()
            .child(demo_group("必填项与格式校验", inputs, cx))
            .child(
                div()
                    .px_3()
                    .text_sm()
                    .text_color(cx.theme().muted_foreground)
                    .child("离开字段或提交时显示错误，修改后实时更新。"),
            )
    }
}
