//! Chat rows glide to their new places when a message moves a chat up the
//! list.

use std::collections::HashMap;
use std::sync::Arc;

use egui::emath::TSTransform;
use egui::layers::ShapeIdx;
use egui::vec2;

/// How long the rows take to settle.
const SECONDS: f64 = 0.38;
/// The farthest a row travels, in rows, when it comes from far below.
const FARTHEST: f32 = 6.0;

#[derive(Clone, Default)]
struct Order {
    rows: Arc<Vec<egui::Id>>,
    moves: Arc<HashMap<egui::Id, f32>>,
    started: f64,
}

/// The rows on the move this frame.
pub struct Slides {
    moves: Arc<HashMap<egui::Id, f32>>,
    /// What is left of the way, from 1 down to 0.
    left: f32,
}

/// Notes the list's order and returns which rows are still travelling.
pub fn update(ctx: &egui::Context, list: egui::Id, rows: Vec<egui::Id>) -> Slides {
    let key = list.with("reorder");
    let now = ctx.input(|input| input.time);
    let mut order = ctx
        .data(|data| data.get_temp::<Order>(key))
        .unwrap_or_default();
    if *order.rows != rows {
        // a different count means a filter or a new chat (nothing to animate)
        let moves: HashMap<egui::Id, f32> = if order.rows.len() == rows.len() {
            let before: HashMap<egui::Id, usize> = order
                .rows
                .iter()
                .enumerate()
                .map(|(index, id)| (*id, index))
                .collect();
            rows.iter()
                .enumerate()
                .filter_map(|(index, id)| {
                    let old = *before.get(id)?;
                    let travel = (old as f32 - index as f32).clamp(-FARTHEST, FARTHEST);
                    (old != index).then_some((*id, travel))
                })
                .collect()
        } else {
            HashMap::new()
        };
        order.moves = Arc::new(moves);
        order.rows = Arc::new(rows);
        order.started = now;
        ctx.data_mut(|data| data.insert_temp(key, order.clone()));
    }
    let t = (((now - order.started) / SECONDS) as f32).clamp(0.0, 1.0);
    Slides {
        moves: order.moves,
        left: (1.0 - t).powi(3),
    }
}

impl Slides {
    /// Shifts what a row just drew, from `start` on, toward where it was.
    pub fn shift(&self, ui: &egui::Ui, row: egui::Id, start: ShapeIdx, pitch: f32) {
        if self.left <= 0.0 {
            return;
        }
        let Some(travel) = self.moves.get(&row) else {
            return;
        };
        let offset = vec2(0.0, travel * pitch * self.left);
        let shift = TSTransform::from_translation(offset);
        let layer = ui.layer_id();
        ui.ctx().graphics_mut(|graphics| {
            let list = graphics.entry(layer);
            let end = list.next_idx();
            for index in start.0..end.0 {
                list.mutate_shape(ShapeIdx(index), |clipped| clipped.shape.transform(shift));
            }
        });
        ui.ctx().request_repaint();
    }
}
