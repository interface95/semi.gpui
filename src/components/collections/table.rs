//! 列宽作为比例随容器宽度变化。拖动分隔线仅改变相邻两列，其他列的位置保持不变。
use gpui_kit::{
    base::TestSupportExt as _,
    component::{
        ActiveTheme as _,
        table::{Table, TableBody, TableCell, TableHead, TableHeader, TableRow},
    },
    prelude::FluentBuilder as _,
    *,
};

/// 轻量表格的列定义及当前比例。适用于没有虚拟滚动、排序和编辑需求的小表格。
pub struct TableViewState {
    columns: Vec<(SharedString, f32)>,
    fractions: Vec<f32>,
}

impl TableViewState {
    pub fn new<S: Into<SharedString>>(columns: impl IntoIterator<Item = (S, f32)>) -> Self {
        let columns = columns
            .into_iter()
            .map(|(label, weight)| {
                let weight = if weight.is_finite() && weight > 0. {
                    weight
                } else {
                    1.
                };
                (label.into(), weight)
            })
            .collect::<Vec<_>>();
        let fractions = Self::normalized(&columns, false);
        Self { columns, fractions }
    }

    fn normalized(columns: &[(SharedString, f32)], even: bool) -> Vec<f32> {
        let sum: f64 = columns.iter().map(|(_, v)| f64::from(*v)).sum();
        columns
            .iter()
            .map(|(_, weight)| {
                if even {
                    1. / columns.len() as f32
                } else {
                    (f64::from(*weight) / sum) as f32
                }
            })
            .collect()
    }

    pub fn fractions(&self) -> &[f32] {
        &self.fractions
    }

    /// 清除手动调整，恢复初始比例或改用等宽列。
    pub fn reset(&mut self, even: bool, cx: &mut Context<Self>) {
        self.fractions = Self::normalized(&self.columns, even);
        cx.notify();
    }

    fn resize(&mut self, col: usize, boundary: Pixels, width: Pixels) {
        if width <= px(0.) || col >= self.fractions.len().saturating_sub(1) {
            return;
        }
        let before: f32 = self.fractions[..col].iter().sum();
        let pair = self.fractions[col] + self.fractions[col + 1];
        let minimum = (px(60.) / width).min(pair * 0.5);
        let share = (boundary / width - before).clamp(minimum, pair - minimum);
        self.fractions[col] = share;
        self.fractions[col + 1] = pair - share;
    }
}

#[derive(Clone)]
struct Resize(EntityId, usize);

impl Render for Resize {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
    }
}

/// 使用 Kit 的表格语义。每格可放任意 GPUI 元素，列数由 [`TableViewState`] 决定。
#[derive(IntoElement)]
pub struct SemiTableView {
    table: Table,
    state: Entity<TableViewState>,
    rows: Vec<Vec<AnyElement>>,
    resizable: bool,
}

impl SemiTableView {
    pub fn new(id: impl Into<ElementId>, state: &Entity<TableViewState>) -> Self {
        Self {
            table: Table::new().id(id),
            state: state.clone(),
            rows: Vec::new(),
            resizable: true,
        }
    }
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.table = self.table.accessibility_label(label);
        self
    }
    pub fn resizable(mut self, resizable: bool) -> Self {
        self.resizable = resizable;
        self
    }

    /// 缺少的格子留空，超过列数的内容忽略。
    pub fn row<E: IntoElement>(mut self, cells: impl IntoIterator<Item = E>) -> Self {
        self.rows.push(
            cells
                .into_iter()
                .map(IntoElement::into_any_element)
                .collect(),
        );
        self
    }
}

impl RenderOnce for SemiTableView {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = self.state.read(cx);
        let theme = cx.theme();
        let headers = state.columns.iter().enumerate().map(|(col, (label, _))| {
            TableHead::new()
                .relative()
                .w(relative(state.fractions[col]))
                .min_w_0()
                .flex_none()
                .child(div().min_w_0().text_ellipsis().child(label.clone()))
                .when(self.resizable && col + 1 < state.columns.len(), |cell| {
                    cell.child(
                        div()
                            .id(("table-grip", col))
                            .test_support()
                            .absolute()
                            .top_0()
                            .bottom_0()
                            .right_0()
                            .w(px(9.))
                            .cursor_col_resize()
                            .flex()
                            .justify_end()
                            .occlude()
                            .hover(|style| style.bg(theme.primary.opacity(0.12)))
                            .on_drag(Resize(self.state.entity_id(), col), |resize, _, _, cx| {
                                cx.stop_propagation();
                                cx.new(|_| resize.clone())
                            })
                            .child(div().w(px(1.)).h_full().bg(theme.border)),
                    )
                })
        });
        let body = self.rows.into_iter().enumerate().map(|(ix, cells)| {
            let mut cells = cells.into_iter();
            TableRow::new()
                .id(("table-data", ix))
                .children(state.fractions.iter().map(|fraction| {
                    TableCell::new()
                        .min_w_0()
                        .w(relative(*fraction))
                        .flex_none()
                        .overflow_hidden()
                        .children(cells.next())
                }))
        });
        let table = self
            .table
            .child(TableHeader::new().child(TableRow::new().children(headers)))
            .child(TableBody::new().children(body));
        div()
            .w_full()
            .min_w_0()
            .overflow_hidden()
            .border_1()
            .border_color(theme.border)
            .rounded(theme.radius_lg)
            .when(self.resizable, |body| {
                body.on_drag_move(move |event: &DragMoveEvent<Resize>, _, cx| {
                    let Resize(id, index) = *event.drag(cx);
                    if self.state.entity_id() != id {
                        return;
                    }
                    self.state.update(cx, |state, cx| {
                        state.resize(
                            index,
                            event.event.position.x - event.bounds.left(),
                            event.bounds.size.width,
                        );
                        cx.notify();
                    });
                })
            })
            .child(table)
    }
}

#[cfg(test)]
mod tests {
    use super::{TableViewState, px};
    #[test]
    fn weights_and_neighbor_limits_are_stable() {
        let mut table = TableViewState::new([("A", 2.), ("B", -2.), ("C", f32::NAN)]);
        assert_eq!(table.fractions(), &[0.5, 0.25, 0.25]);
        table.resize(1, px(999.), px(600.));
        for (&actual, expected) in table.fractions().iter().zip([0.5, 0.4, 0.1]) {
            assert!((actual - expected).abs() < 0.0001);
        }
        table.resize(2, px(0.), px(0.));
        table.resize(0, px(0.), px(600.));
        assert_eq!(table.fractions()[0], 0.1);
        assert!((table.fractions().iter().sum::<f32>() - 1.).abs() < 0.0001);
    }
}
