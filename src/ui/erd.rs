//! The entity-relationship diagram.

use egui::{Color32, Ui};

use super::Gui;
use crate::app::DiagramTable;
use crate::db::ForeignKey;

const ERD_BOX_WIDTH: f32 = 200.0;
const ERD_HEADER_HEIGHT: f32 = 28.0;
const ERD_ROW_HEIGHT: f32 = 22.0;

#[derive(Clone)]
struct ErdTable {
    name: String,
    cols: Vec<String>,
    fks: Vec<ForeignKey>,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
}

pub struct ErdWindow {
    tables: Vec<ErdTable>,
    drag_idx: Option<usize>,
    drag_offset: egui::Vec2,
}

impl Gui {
    /// Opens the diagram of the current tables, laid out afresh.
    pub(crate) fn show_erd(&mut self) {
        if let Some(tables) = self.app.diagram() {
            self.erd_window = Some(ErdWindow::new(tables));
        }
    }
}

impl ErdWindow {
    fn new(tables_data: Vec<DiagramTable>) -> Self {
        let n = tables_data.len();
        let center_x = 400.0f32;
        let center_y = 300.0f32;
        let radius = (n as f32 * 30.0).clamp(100.0, 280.0);

        let tables: Vec<ErdTable> = tables_data
            .into_iter()
            .enumerate()
            .map(|(i, table)| {
                let DiagramTable {
                    name,
                    columns: cols,
                    foreign_keys: fks,
                } = table;
                let h = ERD_HEADER_HEIGHT + 6.0 + cols.len() as f32 * ERD_ROW_HEIGHT;
                let w = ERD_BOX_WIDTH;
                let angle = std::f32::consts::TAU * i as f32 / n as f32;
                let x = center_x + radius * angle.cos() - w / 2.0;
                let y = center_y + radius * angle.sin() - h / 2.0;
                ErdTable {
                    name,
                    cols,
                    fks,
                    x,
                    y,
                    w,
                    h,
                }
            })
            .collect();

        Self {
            tables,
            drag_idx: None,
            drag_offset: egui::Vec2::ZERO,
        }
    }

    pub fn show(&mut self, ui: &mut Ui) {
        let (response, painter) = ui.allocate_painter(ui.available_size(), egui::Sense::drag());
        let rect = response.rect;

        // Draw FK lines
        let positions: Vec<(f32, f32)> = self
            .tables
            .iter()
            .map(|t| (t.x + t.w / 2.0, t.y + t.h / 2.0))
            .collect();

        for (i, t) in self.tables.iter().enumerate() {
            for fk in &t.fks {
                if let Some(j) = self.tables.iter().position(|t2| t2.name == fk.ref_table) {
                    let p1 =
                        egui::Pos2::new(rect.left() + positions[i].0, rect.top() + positions[i].1);
                    let p2 =
                        egui::Pos2::new(rect.left() + positions[j].0, rect.top() + positions[j].1);
                    painter.line_segment(
                        [p1, p2],
                        egui::Stroke::new(1.5, Color32::from_rgb(80, 80, 120)),
                    );
                    // Arrow head
                    let dir = (p2 - p1).normalized();
                    let perp = egui::Vec2::new(-dir.y, dir.x);
                    let tip = p2 - dir * 10.0;
                    painter.add(egui::Shape::convex_polygon(
                        vec![p2, tip + perp * 5.0, tip - perp * 5.0],
                        Color32::from_rgb(80, 80, 180),
                        egui::Stroke::NONE,
                    ));
                }
            }
        }

        // Draw table boxes
        for (i, t) in self.tables.iter().enumerate() {
            let top_left = rect.left_top() + egui::Vec2::new(t.x, t.y);
            let box_rect = egui::Rect::from_min_size(top_left, egui::Vec2::new(t.w, t.h));
            let header_rect =
                egui::Rect::from_min_size(top_left, egui::Vec2::new(t.w, ERD_HEADER_HEIGHT));

            painter.rect_filled(box_rect, 4.0, Color32::from_rgb(50, 50, 55));
            painter.rect_stroke(
                box_rect,
                4.0,
                egui::Stroke::new(1.0, Color32::from_rgb(80, 80, 90)),
                egui::StrokeKind::Middle,
            );
            painter.rect_filled(header_rect, 4.0, Color32::from_rgb(31, 83, 141));

            painter.text(
                header_rect.center(),
                egui::Align2::CENTER_CENTER,
                &t.name,
                egui::TextStyle::Body.resolve(ui.style()),
                Color32::WHITE,
            );

            for (ci, col) in t.cols.iter().enumerate() {
                painter.text(
                    top_left
                        + egui::Vec2::new(
                            8.0,
                            ERD_HEADER_HEIGHT + 14.0 + ci as f32 * ERD_ROW_HEIGHT,
                        ),
                    egui::Align2::LEFT_CENTER,
                    col,
                    egui::TextStyle::Body.resolve(ui.style()),
                    Color32::from_rgb(200, 200, 200),
                );
            }

            // Hit-test for drag
            let interact_rect =
                egui::Rect::from_min_size(top_left, egui::Vec2::new(t.w, ERD_HEADER_HEIGHT));
            let pointer = ui.input(|i| i.pointer.hover_pos());
            if let Some(pos) = pointer {
                if interact_rect.contains(pos) && ui.input(|i| i.pointer.primary_pressed()) {
                    self.drag_idx = Some(i);
                    self.drag_offset = pos - top_left;
                }
            }
        }

        // Handle drag movement
        if let Some(drag_idx) = self.drag_idx {
            if let Some(pos) = ui.input(|i| i.pointer.hover_pos()) {
                let new_tl = pos - self.drag_offset;
                self.tables[drag_idx].x = new_tl.x - rect.left();
                self.tables[drag_idx].y = new_tl.y - rect.top();
            }
            if ui.input(|i| i.pointer.primary_released()) {
                self.drag_idx = None;
            }
        }
    }
}
