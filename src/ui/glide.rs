//! The plates behind chat rows: one for the open chat and one under the
//! pointer, each gliding from row to row instead of jumping.

use egui::{CornerRadius, Rect, Shape, Vec2, pos2, vec2};

use crate::theme::Palette;

/// Points the plates cover each second, as a rate of approach.
const PACE: f32 = 16.0;

/// The rows a list reported this frame, measured from its own start.
#[derive(Clone, Copy, Default)]
struct Targets {
    origin: f32,
    selected: Option<Rect>,
    hovered: Option<Rect>,
}

/// A list being drawn: the slot its plates are painted in, under the rows.
pub struct Glide {
    slot: egui::layers::ShapeIdx,
    id: egui::Id,
}

fn current() -> egui::Id {
    egui::Id::unique("glide-current")
}

/// Starts a list whose first row would sit at `origin`, however far it has
/// scrolled.
pub fn begin(ui: &egui::Ui, origin: f32) -> Glide {
    let id = ui.id().with("glide");
    ui.ctx().data_mut(|data| {
        data.insert_temp(
            current(),
            Targets {
                origin,
                ..Targets::default()
            },
        );
    });
    Glide {
        slot: ui.painter().add(Shape::Noop),
        id,
    }
}

/// Takes a row's highlight for the list being drawn. Returns false outside
/// one, where the caller paints it itself.
pub fn report(ctx: &egui::Context, selected: bool, card: Rect) -> bool {
    ctx.data_mut(|data| {
        let Some(mut targets) = data.get_temp::<Targets>(current()) else {
            return false;
        };
        let card = card.translate(vec2(0.0, -targets.origin));
        if selected {
            targets.selected = Some(card);
        } else {
            targets.hovered = Some(card);
        }
        data.insert_temp(current(), targets);
        true
    })
}

impl Glide {
    /// Moves the plates toward their rows and paints them under the list.
    pub fn finish(self, ui: &egui::Ui, palette: &Palette) {
        let ctx = ui.ctx();
        let Some(targets) = ctx.data_mut(|data| {
            let targets = data.get_temp::<Targets>(current());
            data.remove::<Targets>(current());
            targets
        }) else {
            return;
        };
        let dt = ctx.input(|input| input.stable_dt).min(0.05);
        let step = 1.0 - (-dt * PACE).exp();
        let radius = CornerRadius::same(palette.skin.radius.min(18));
        let messages = palette.skin.surface == crate::skin::Surface::Messages;
        let chosen = if messages { 0.42 } else { 0.26 };
        let mut shapes = Vec::new();
        for (name, target, fill) in [
            ("hovered", targets.hovered, palette.tint(0.09)),
            ("selected", targets.selected, palette.accent.gamma_multiply(chosen)),
        ] {
            let key = self.id.with(name);
            let strength = ctx.animate_bool_with_time(key.with("fade"), target.is_some(), 0.14);
            let last = ctx.data(|data| data.get_temp::<Rect>(key));
            let plate = match (last, target) {
                (Some(last), Some(target)) => {
                    if (target.min - last.min).length() > 0.5 {
                        ctx.request_repaint();
                        Some(Rect::from_min_size(
                            last.min + (target.min - last.min) * step,
                            target.size(),
                        ))
                    } else {
                        Some(target)
                    }
                }
                (None, target) => target,
                (last, None) => last,
            };
            let Some(plate) = plate.filter(|_| strength > 0.0) else {
                ctx.data_mut(|data| data.remove::<Rect>(key));
                continue;
            };
            ctx.data_mut(|data| data.insert_temp(key, plate));
            let plate = plate.translate(vec2(0.0, targets.origin));
            shapes.push(Shape::rect_filled(
                plate,
                radius,
                fill.gamma_multiply(strength),
            ));
            if name == "selected" && !messages {
                let mark = Rect::from_center_size(
                    pos2(plate.left() + 2.0, plate.center().y),
                    Vec2::new(3.0, plate.height() * 0.45),
                );
                shapes.push(Shape::rect_filled(
                    mark,
                    CornerRadius::same(2),
                    palette.accent.gamma_multiply(strength),
                ));
            }
        }
        ui.painter().set(self.slot, Shape::Vec(shapes));
    }
}
