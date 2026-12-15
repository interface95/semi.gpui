//! 数字输入、通用步进、自由补全和字段校验。输入值及校验策略由宿主管理。

mod complete;
mod numeric;
mod spinner;

pub use complete::{AutoCompleteBox, AutoCompleteState};
pub use numeric::NumericUpDown;
pub use spinner::{ButtonSpinner, SpinDirection, SpinnerPlacement};

use gpui_kit::base::TestSupportExt as _;
use gpui_kit::component::{ActiveTheme as _, Icon, IconName, Sizable as _, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

/// 在任意字段下方展示错误原因，并向辅助技术发出提示。无错误时不占用提示行。
#[derive(IntoElement)]
pub struct DataValidationErrors {
    id: ElementId,
    field: AnyElement,
    message: Option<SharedString>,
}

impl DataValidationErrors {
    pub fn new(id: impl Into<ElementId>, field: impl IntoElement) -> Self {
        Self {
            id: id.into(),
            field: field.into_any_element(),
            message: None,
        }
    }

    pub fn error(mut self, message: impl Into<SharedString>) -> Self {
        self.message = Some(message.into());
        self
    }
}

impl RenderOnce for DataValidationErrors {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let danger = cx.theme().danger;
        v_flex()
            .w_full()
            .gap_1()
            .child(div().w_full().relative().child(self.field).when(
                self.message.is_some(),
                |frame| {
                    frame.child(
                        div()
                            .absolute()
                            .inset_0()
                            .rounded(cx.theme().radius)
                            .border_1()
                            .border_color(danger),
                    )
                },
            ))
            .when_some(self.message, |frame, message| {
                frame.child(
                    h_flex()
                        .id(self.id)
                        .test_support()
                        .w_full()
                        .gap_1()
                        .text_xs()
                        .text_color(danger)
                        .role(Role::Alert)
                        .aria_label(message.clone())
                        .child(Icon::new(IconName::CircleAlert).xsmall())
                        .child(div().flex_1().min_w_0().child(message)),
                )
            })
    }
}

#[cfg(test)]
mod tests;
