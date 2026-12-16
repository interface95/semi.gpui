//! 示例状态保存在 Gallery 中，切换菜单时保留输入和选择。

use super::{Gallery, Page};
use gpui_kit::{Context, Div, Window};

impl Gallery {
    pub(super) fn render_page(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Div {
        let content = match self.page {
            Page::Button => self.render_buttons(cx),
            Page::Palette => return self.render_palette(window, cx),
            Page::CheckBox => self.render_checkboxes(cx),
            Page::RadioButton => self.render_radios(cx),
            Page::ToggleSwitch => self.render_switches(cx),
            Page::TextBox => self.render_inputs(cx),
            Page::ComboBox => self.render_combos(cx),
            Page::Slider => self.render_sliders(cx),
            Page::TabControl => self.render_tabs(cx),
            Page::Tag => self.render_tags(cx),
            Page::Badge => self.render_badges(cx),
            Page::Avatar => self.render_avatars(cx),
            Page::Alert => self.render_alerts(cx),
            Page::ProgressBar => self.render_progress(cx),
            Page::Notification => self.render_notifications(cx),
            Page::Dialog => self.render_dialogs(cx),
            Page::Drawer => self.render_drawers(cx),
            Page::Popover => self.render_popovers(window, cx),
            Page::Tooltip => self.render_tooltips(cx),
            Page::DropdownMenu => self.render_dropdowns(cx),
            Page::DatePicker => self.render_date_picker(cx),
            Page::TimePicker => self.render_time_picker(cx),
            Page::DataGrid => return self.render_grid(window, cx),
            Page::NumericUpDown
            | Page::AutoCompleteBox
            | Page::ButtonSpinner
            | Page::DataValidationErrors => self.render_forms(cx),
            Page::TreeView
            | Page::ListBox
            | Page::Menu
            | Page::CommandBar
            | Page::TableView
            | Page::RefreshContainer => self.render_collections(cx),
            Page::Expander
            | Page::GridSplitter
            | Page::SplitView
            | Page::DrawerPage
            | Page::TabStrip
            | Page::HeaderedContentControl
            | Page::NavigationPage
            | Page::ContentPage
            | Page::TabbedPage
            | Page::ScrollViewer => self.render_layout(cx),
            Page::Calendar | Page::CalendarDatePicker | Page::ColorPicker => {
                self.render_selectors(cx)
            }
            Page::Carousel | Page::CarouselPage | Page::PipsPager => self.render_slides(cx),
            Page::ManagedFileChooser => self.render_chooser(cx),
            Page::TextBlock
            | Page::SelectableTextBlock
            | Page::HyperlinkButton
            | Page::Label
            | Page::Border
            | Page::PathIcon
            | Page::Flyout => self.render_type_samples(cx),
            Page::Icon => return self.resources.icon_browser(window, cx),
            Page::Overview => self.render_overview(window, cx),
            Page::AboutUs
            | Page::Variables
            | Page::HighContrastTheme
            | Page::ThemeVariantScope
            | Page::WindowCustomizationsPage => self.render_resources(window, cx),
        };
        self.scroll_page(content)
    }
}
