//! Semi.Avalonia 的单色矢量图标，无需替换应用已有的 `AssetSource`。
//! 图标以 SVG 数据交给 GPUI Kit，跟随文字颜色，不经过按路径匹配的 `set_icon_resolver`。
//!
//! ```
//! use gpui_kit::{component::{Icon, Sizable as _, button::Button}, px};
//! use gpui_semi::SemiIcon;
//!
//! let search = Icon::new(SemiIcon::SearchStroked).with_size(px(20.));
//! let create = Button::new("create").icon(SemiIcon::AIWand).label("生成");
//! assert_eq!(SemiIcon::from_key("SemiIconSearch"), Some(SemiIcon::Search));
//! ```
//!
//! 图形与分类来自 [Semi.Avalonia](https://github.com/irihitech/Semi.Avalonia)
//! 和 [Semi Design](https://github.com/DouyinFE/semi-design)，保留各自的 MIT 许可。

use gpui_kit::{App, IntoElement, RenderOnce, Window, component::Icon};

/// 按上游资源字典分类，AI 图标中同时包含填充和描边样式。
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[non_exhaustive]
pub enum SemiIconStyle {
    Fill,
    Stroked,
    Ai,
}

macro_rules! declare_icons {
    ([$($group:literal),+] $($name:ident, $style:ident, $category:literal, $path:literal;)+) => {
        /// 可直接传入 `Button::icon`、`Icon::new` 或作为元素使用的 Semi 图标。
        #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, IntoElement)]
        #[non_exhaustive]
        pub enum SemiIcon { $($name,)+ }

        impl SemiIcon {
            /// 所有图标，顺序与资源字典一致。
            pub const ALL: &'static [Self] = &[$(Self::$name,)+];

            /// 按 Semi.Avalonia 演示程序的顺序列出分类。
            pub const CATEGORIES: &'static [&'static str] = &[$($group,)+];

            /// Rust 枚举成员名，例如 `SearchStroked`。
            pub const fn name(self) -> &'static str {
                match self { $(Self::$name => stringify!($name),)+ }
            }

            /// 上游资源键，例如 `SemiIconSearchStroked`。
            pub const fn key(self) -> &'static str {
                match self { $(Self::$name => concat!("SemiIcon", stringify!($name)),)+ }
            }

            pub const fn style(self) -> SemiIconStyle {
                match self { $(Self::$name => SemiIconStyle::$style,)+ }
            }

            /// 设计分类，例如 `Time` 或 `Files&Folder`。
            pub const fn category(self) -> &'static str {
                match self { $(Self::$name => $category,)+ }
            }

            /// 内嵌的完整 SVG。保留 StreamGeometry 的奇偶填充规则和镂空区域。
            pub const fn svg(self) -> &'static [u8] {
                match self {
                    $(Self::$name => concat!(
                        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><path fill-rule="evenodd" d=""#,
                        $path,
                        r#""/></svg>"#,
                    ).as_bytes(),)+
                }
            }
        }
    };
}

include!("catalog.rs");

impl SemiIcon {
    /// 通过完整的资源键查找，区分 `CheckBoxTick` 和 `CheckboxTick` 等大小写不同的名称。
    pub fn from_key(key: &str) -> Option<Self> {
        Self::ALL.iter().copied().find(|icon| icon.key() == key)
    }
}

impl From<SemiIcon> for Icon {
    fn from(icon: SemiIcon) -> Self {
        Self::default().data(icon.svg())
    }
}

impl RenderOnce for SemiIcon {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        Icon::new(self)
    }
}

#[cfg(test)]
mod tests;
