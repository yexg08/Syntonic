//! The chat list as a drawer: hidden until the pointer comes near the start
//! of the window, then it slides out over the conversation on frosted glass.

use egui::{Align, Layout, Rect, Stroke, pos2, vec2};

use crate::app::{App, ScrollPane};
use crate::model::Page;

/// How far into the conversation the pointer still opens the drawer.
const TRIGGER: f32 = 24.0;
/// How long the drawer takes to slide in or out.
const SLIDE: f32 = 0.22;
/// How long it stays after the pointer leaves.
const LINGER: f64 = 0.28;

/// Whether this page hides its chat list in the drawer. Calls, Updates and
/// Communities keep theirs in view, and so does a mirrored interface.
pub fn wanted(app: &App) -> bool {
    app.palette.skin.active()
        && app.palette.skin.drawer
        && !app.locale.rtl()
        && matches!(app.page, Page::Chats | Page::Settings | Page::Wallpaper)
}

/// Draws the drawer over `area`, the window beside the rail.
pub fn show(app: &mut App, ui: &mut egui::Ui, area: Rect) {
    // settings has the whole window to itself
    if app.page != Page::Chats {
        return;
    }
    let ctx = ui.ctx().clone();
    let id = egui::Id::unique("chat-drawer");
    let width = app.settings.sidebar_width.clamp(260.0, 520.0);
    let now = ctx.input(|input| input.time);
    let was_open = ctx.data(|data| data.get_temp::<bool>(id)).unwrap_or(false);

    let reach = area.left() + if was_open { width + 16.0 } else { TRIGGER };
    let near = ctx.input(|input| {
        input
            .pointer
            .latest_pos()
            .is_some_and(|pos| pos.x <= reach && area.y_range().contains(pos.y))
    });
    // the drawer also stays while someone is using it without the pointer
    let held = app.current_chat().is_none()
        || app.focus_search
        || !app.search.is_empty()
        || ctx.memory(|memory| memory.has_focus(egui::Id::unique("chat-search")))
        || (was_open
            && (egui::Popup::is_any_open(&ctx) || ctx.input(|input| input.pointer.any_down())));
    // never over a dialog or a full window viewer
    let blocked = app.dialog.is_some()
        || app.show_update
        || app.image_preview.is_some()
        || app.picture_edit.is_some()
        || app.camera.is_some()
        || app.sticker_view.is_some();

    let seen_id = id.with("seen");
    if near || held {
        ctx.data_mut(|data| data.insert_temp(seen_id, now));
    }
    let seen = ctx.data(|data| data.get_temp::<f64>(seen_id));
    let open = !blocked && seen.is_some_and(|seen| now - seen < LINGER);
    if open && !near && !held {
        ctx.request_repaint_after(std::time::Duration::from_secs_f64(LINGER));
    }
    ctx.data_mut(|data| data.insert_temp(id, open));

    let slide = ctx.animate_bool_with_time(id.with("slide"), open, SLIDE);
    if slide <= 0.0 {
        return;
    }
    let eased = 1.0 - (1.0 - slide).powi(3);
    let rect = Rect::from_min_size(
        pos2(area.left() - width * (1.0 - eased), area.top()),
        vec2(width, area.height()),
    );
    let visible = Rect::from_min_max(pos2(area.left(), rect.top()), rect.max);
    if visible.width() < 1.0 {
        return;
    }
    let palette = app.palette;
    egui::Area::new(id.with("area"))
        .order(egui::Order::Foreground)
        .fixed_pos(rect.min)
        .constrain(false)
        .show(&ctx, |ui| {
            // it slides out from under the rail and never covers it
            ui.set_clip_rect(visible);
            // what lies beneath, frosted past reading, under a dense tint (the
            // window may be see-through, so the sheet cannot be thin)
            ui.painter().add(super::glass::deep(visible));
            ui.painter()
                .rect_filled(visible, 0.0, palette.panel.gamma_multiply(0.84));
            ui.scope_builder(
                egui::UiBuilder::new()
                    .max_rect(rect)
                    .layout(Layout::top_down(Align::Min)),
                |ui| {
                    ui.set_min_size(rect.size());
                    super::chats::contents(app, ui);
                },
            );
            ui.painter().vline(
                rect.right() - 0.5,
                rect.y_range(),
                Stroke::new(1.0, palette.text.gamma_multiply(0.16)),
            );
        });
    // the list wins the wheel over the conversation it covers
    app.scroll_route.raise(ScrollPane::Chats);
}
