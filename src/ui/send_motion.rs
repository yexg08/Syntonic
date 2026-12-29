//! The slide at the foot of a conversation: when a new message or the typing
//! bubble pushes it up, the bubbles glide to their places instead of jumping.

use std::time::{SystemTime, UNIX_EPOCH};

use egui::emath::TSTransform;
use egui::layers::ShapeIdx;
use egui::vec2;

/// How long the slide takes.
const SECONDS: f64 = 0.32;
/// The farthest the bubbles travel, so a jump from far up stays short.
const FARTHEST: f32 = 240.0;
/// How long after a new message appears the list may still move for it.
const PATIENCE: f64 = 0.5;
/// A message older than this, in seconds, was not just sent.
const FRESH: i64 = 15;

#[derive(Clone, Default)]
struct Motion {
    newest: String,
    offset: f32,
    waiting_until: f64,
    started: f64,
    distance: f32,
}

/// How far something that just came on screen has come in, from 0 to 1. It
/// starts over once it has been away for a frame.
pub fn appear(ctx: &egui::Context, what: &str, seconds: f64) -> f32 {
    let key = egui::Id::unique("appear").with(what);
    let now = ctx.input(|input| input.time);
    let pass = ctx.cumulative_pass_nr();
    let (started, last) = ctx
        .data(|data| data.get_temp::<(f64, u64)>(key))
        .unwrap_or((now, pass));
    let started = if pass > last + 2 { now } else { started };
    ctx.data_mut(|data| data.insert_temp(key, (started, pass)));
    let t = (((now - started) / seconds) as f32).clamp(0.0, 1.0);
    if t < 1.0 {
        ctx.request_repaint();
    }
    t
}

/// Moves everything drawn from `start` on by `offset`, leaving what clips it
/// where it was.
pub fn shift(ui: &egui::Ui, start: ShapeIdx, offset: egui::Vec2) {
    let shift = TSTransform::from_translation(offset);
    let layer = ui.layer_id();
    ui.ctx().graphics_mut(|graphics| {
        let list = graphics.entry(layer);
        let end = list.next_idx();
        for index in start.0..end.0 {
            list.mutate_shape(ShapeIdx(index), |clipped| clipped.shape.transform(shift));
        }
    });
}

/// Where the list's shapes begin, taken before it is drawn.
pub fn mark(ui: &egui::Ui) -> ShapeIdx {
    let layer = ui.layer_id();
    ui.ctx().graphics(|graphics| {
        graphics
            .get(layer)
            .map_or(ShapeIdx(0), |list| list.next_idx())
    })
}

/// Slides what the list just drew. `newest` is the last message of the chat
/// (its id and when it was sent), `typing` whether the typing bubble shows,
/// and `offset` how far down the list was painted this frame.
pub fn finish(
    ui: &egui::Ui,
    start: ShapeIdx,
    chat: &str,
    newest: Option<(&str, i64)>,
    typing: bool,
    offset: f32,
) {
    let Some((id, sent)) = newest else {
        return;
    };
    let foot = format!("{id}/{typing}");
    let ctx = ui.ctx();
    let key = egui::Id::unique("send-motion").with(chat);
    let now = ctx.input(|input| input.time);
    let known = ctx.data(|data| data.get_temp::<Motion>(key));
    let mut motion = known.clone().unwrap_or_default();

    // the first look at a chat only remembers where it stands
    if known.is_some() && motion.newest != foot {
        let unix = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |since| since.as_secs() as i64);
        if typing || unix - sent < FRESH {
            motion.waiting_until = now + PATIENCE;
        }
    }
    let moved = offset - motion.offset;
    if now < motion.waiting_until && moved > 1.0 {
        motion.started = now;
        motion.distance = moved.min(FARTHEST);
        motion.waiting_until = 0.0;
    }
    motion.newest = foot;
    motion.offset = offset;

    let t = ((now - motion.started) / SECONDS) as f32;
    if motion.distance > 0.0 && t < 1.0 {
        // fast at first and settling gently
        let left = motion.distance * (1.0 - t.max(0.0)).powi(3);
        let shift = TSTransform::from_translation(vec2(0.0, left));
        let layer = ui.layer_id();
        ctx.graphics_mut(|graphics| {
            let list = graphics.entry(layer);
            let end = list.next_idx();
            for index in start.0..end.0 {
                // the clip stays put so nothing spills over the composer
                list.mutate_shape(ShapeIdx(index), |clipped| clipped.shape.transform(shift));
            }
        });
        ctx.request_repaint();
    } else {
        motion.distance = 0.0;
    }
    ctx.data_mut(|data| data.insert_temp(key, motion));
}
