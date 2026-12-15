//! Semi 的字重和布局密度。通用间距和圆角直接沿用 GPUI Kit 的主题值。

use gpui_kit::{FontWeight, Pixels, px};

/// 操作按钮、选中项和分组标题的字重。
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
            Self::Compact => px(30.),
            Self::Regular => px(32.),
        }
    }

    pub fn section_gap(self) -> Pixels {
        match self {
            Self::Compact => px(4.),
            Self::Regular => px(8.),
        }
    }
}
