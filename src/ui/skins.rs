//! Settings > Appearance: the built-in looks, the surface style, and the
//! colours and shape of the current look.

use egui::{CornerRadius, Rect, Sense, Stroke, StrokeKind, pos2, vec2};

use crate::app::App;
use crate::i18n::gettext;
use crate::model::Action;
use crate::skin::{PRESETS, Skin, Surface};
use crate::theme::{self, Palette};

const CARD: egui::Vec2 = egui::Vec2::new(124.0, 96.0);

pub fn show(app: &mut App, ui: &mut egui::Ui) {
    let palette = app.palette;
    let locale = app.locale;
    let mut skin = app.settings.skin;
    let classic = gettext(locale, "Classic");

    heading(ui, &palette, &gettext(locale, "Looks"));
    ui.horizontal_wrapped(|ui| {
        for (name, preset) in PRESETS {
            if preview(ui, &palette, name, &preset, skin == preset) {
                skin = preset;
            }
        }
        if preview(ui, &palette, &classic, &Skin::CLASSIC, !skin.active()) {
            skin.surface = Surface::Classic;
        }
    });

    ui.add_space(10.0);
    heading(ui, &palette, &gettext(locale, "Style"));
    ui.horizontal_wrapped(|ui| {
        for surface in Surface::ALL {
            let label = gettext(locale, surface.label());
            if theme::soft_button(ui, &palette, None, &label, skin.surface == surface).clicked() {
                skin.surface = surface;
            }
        }
    });

    if skin.active() {
        let messages = skin.surface == Surface::Messages;
        ui.add_space(10.0);
        heading(ui, &palette, &gettext(locale, "Colors"));
        ui.horizontal_wrapped(|ui| {
            for (label, color) in [
                (gettext(locale, "Accent"), &mut skin.accent),
                (gettext(locale, "Background"), &mut skin.back),
                (gettext(locale, "Panels"), &mut skin.panel),
                (gettext(locale, "Your bubbles"), &mut skin.bubble_out),
                (gettext(locale, "Their bubbles"), &mut skin.bubble_in),
                (gettext(locale, "Glow color"), &mut skin.glow_a),
            ] {
                if messages && label == gettext(locale, "Glow color") {
                    continue;
                }
                ui.horizontal(|ui| {
                    let response = ui.color_edit_button_srgb(color);
                    let name = label.to_string();
                    response.widget_info(|| {
                        egui::WidgetInfo::labeled(egui::Role::Button, true, name.as_str())
                    });
                    theme::text(ui, label.as_ref(), theme::regular(13.0), palette.text);
                    ui.add_space(8.0);
                });
            }
        });

        if messages {
            ui.add_space(14.0);
            if skin != app.settings.skin {
                app.settings.skin = skin;
                app.actions.push(Action::SettingsChanged);
            }
            return;
        }
        ui.add_space(10.0);
        ui.checkbox(&mut skin.joined, gettext(locale, "Joined panels").as_ref());
        if skin.surface == Surface::Blur {
            ui.checkbox(&mut skin.blur, gettext(locale, "Blur what is behind").as_ref());
        }
        ui.add_space(10.0);
        slider(
            ui,
            &palette,
            &gettext(locale, "Panel opacity"),
            egui::Slider::new(&mut skin.opacity, 0.1..=1.0),
        );
        slider(
            ui,
            &palette,
            &gettext(locale, "Corner radius"),
            egui::Slider::new(&mut skin.radius, 0..=28),
        );
        slider(
            ui,
            &palette,
            &gettext(locale, "Spacing between panels"),
            egui::Slider::new(&mut skin.gap, 0..=24),
        );
        slider(
            ui,
            &palette,
            &gettext(locale, "Glow strength"),
            egui::Slider::new(&mut skin.glow, 0.0..=1.0),
        );
    }
    ui.add_space(14.0);

    if skin != app.settings.skin {
        app.settings.skin = skin;
        app.actions.push(Action::SettingsChanged);
    }
}

fn heading(ui: &mut egui::Ui, palette: &Palette, text: &str) {
    theme::text(ui, text, theme::medium(14.0), palette.text);
    ui.add_space(6.0);
}

fn slider(ui: &mut egui::Ui, palette: &Palette, label: &str, slider: egui::Slider<'_>) {
    ui.horizontal(|ui| {
        ui.add_sized(
            vec2(190.0, 20.0),
            egui::Label::new(
                egui::RichText::new(label)
                    .font(theme::regular(13.0))
                    .color(palette.text),
            ),
        );
        let response = ui.add(slider.show_value(false));
        let name = label.to_owned();
        response.widget_info(|| {
            egui::WidgetInfo::labeled(egui::Role::Slider, true, name.as_str())
        });
    });
}

/// A small picture of a look with its name. Returns whether it was picked.
fn preview(
    ui: &mut egui::Ui,
    palette: &Palette,
    name: &str,
    skin: &Skin,
    selected: bool,
) -> bool {
    let (rect, response) = ui.allocate_exact_size(CARD, Sense::click());
    theme::reveal_focus(&response);
    response.widget_info(|| {
        egui::WidgetInfo::selected(egui::Role::Button, ui.is_enabled(), selected, name)
    });
    if ui.is_rect_visible(rect) {
        let art = Rect::from_min_size(rect.min, vec2(CARD.x, 70.0));
        let painter = ui.painter().with_clip_rect(art);
        // the classic card draws the plain theme columns
        let look = if skin.active() {
            skin.palette()
        } else {
            Palette::dark()
        };
        if skin.active() {
            skin.paint_backdrop(&painter, art, false);
        } else {
            painter.rect_filled(art, 0.0, look.window);
        }
        let inset = if skin.active() { 6.0 } else { 0.0 };
        let radius = if skin.active() {
            CornerRadius::same(skin.radius / 3)
        } else {
            CornerRadius::ZERO
        };
        let fill = |color| {
            if skin.active() {
                skin.card_fill(color)
            } else {
                color
            }
        };
        let list = Rect::from_min_max(
            art.min + vec2(inset, inset),
            pos2(art.left() + 40.0, art.bottom() - inset),
        );
        let chat = Rect::from_min_max(
            pos2(list.right() + inset, art.top() + inset),
            art.max - vec2(inset, inset),
        );
        painter.rect_filled(list, radius, fill(look.panel));
        painter.rect_filled(chat, radius, fill(look.chat));
        for row in 0..3 {
            let center = pos2(list.left() + 9.0, list.top() + 10.0 + row as f32 * 14.0);
            painter.circle_filled(center, 4.0, look.surface_active);
        }
        let theirs = Rect::from_min_size(chat.min + vec2(6.0, 10.0), vec2(36.0, 12.0));
        let ours = Rect::from_min_size(pos2(chat.right() - 46.0, chat.top() + 30.0), vec2(40.0, 12.0));
        painter.rect_filled(theirs, 6.0, look.bubble_in);
        painter.rect_filled(ours, 6.0, look.bubble_out);
        painter.circle_filled(pos2(chat.right() - 9.0, chat.bottom() - 8.0), 4.0, look.accent);
        let ring = if selected {
            Stroke::new(2.0, palette.accent)
        } else {
            Stroke::new(1.0, palette.outline)
        };
        ui.painter()
            .rect_stroke(art, CornerRadius::same(6), ring, StrokeKind::Outside);
        let color = if selected {
            palette.text
        } else {
            palette.secondary
        };
        ui.painter().text(
            pos2(rect.center().x, art.bottom() + 13.0),
            egui::Align2::CENTER_CENTER,
            name,
            theme::medium(13.0),
            color,
        );
    }
    response
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .clicked()
}
