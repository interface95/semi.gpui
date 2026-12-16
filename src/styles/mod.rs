//! Semi 的字重和布局密度。通用间距和圆角直接沿用 GPUI Kit 的主题值。

use gpui_kit::{FontWeight, Pixels, component::Size, px};

/// 单行表单控件和按钮采用相同高度。保留 Kit 的特小号和自定义高度。
pub(crate) fn control_height(size: Size) -> Pixels {
    match size {
        Size::XSmall => px(20.),
        Size::Small => px(24.),
        Size::Medium => px(32.),
        Size::Large => px(40.),
        Size::Size(height) => height,
    }
}

/// 操作按钮和选中项的字重。
pub const EMPHASIS: FontWeight = FontWeight::SEMIBOLD;

/// 分组列表和侧栏的布局密度。由宿主根据可用空间选择，文字和图标保持原尺寸。
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Density {
    Compact,
    #[default]
    Regular,
}

impl Density {
    pub fn row_height(self) -> Pixels {
        match self {
            Self::Compact => px(32.),
            Self::Regular => px(36.),
        }
    }

    pub fn section_gap(self) -> Pixels {
        match self {
            Self::Compact => px(8.),
            Self::Regular => px(10.),
        }
    }
}
