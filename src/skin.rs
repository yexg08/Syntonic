//! Syntonic's looks: how surfaces are drawn (floating cards, glass, the
//! blurred desktop, neon edges) and the few colours each look is made of.
//! A look other than [`Surface::Classic`] replaces the theme's palette.

use egui::epaint::{Mesh, RectShape};
use egui::{Color32, CornerRadius, Frame, Margin, Pos2, Rect, Shape, Stroke, StrokeKind, pos2};
use serde::{Deserialize, Serialize};

use crate::theme::{self, BubbleStyle, Palette, contrast, readable_on};

/// How the panels and bubbles are drawn.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Surface {
    /// The original layout, coloured by the theme.
    #[default]
    Classic,
    /// Opaque floating cards.
    Solid,
    /// Translucent cards over a soft gradient.
    Glass,
    /// Translucent cards over the desktop, blurred by Windows.
    Blur,
    /// Dark cards with bright edges.
    Neon,
    /// Apple's Messages on a true black screen.
    Messages,
}

impl Surface {
    pub const ALL: [Surface; 6] = [
        Self::Messages,
        Self::Classic,
        Self::Solid,
        Self::Glass,
        Self::Blur,
        Self::Neon,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Classic => "Classic",
            Self::Solid => "Solid",
            Self::Glass => "Glass",
            Self::Blur => "Frosted",
            Self::Neon => "Neon",
            Self::Messages => "Messages",
        }
    }
}

/// One look, as the settings keep it.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Skin {
    pub surface: Surface,
    pub back: [u8; 3],
    pub glow_a: [u8; 3],
    pub glow_b: [u8; 3],
    pub accent: [u8; 3],
    pub panel: [u8; 3],
    pub bubble_out: [u8; 3],
    pub bubble_in: [u8; 3],
    /// How opaque the cards are, from see-through to solid.
    pub opacity: f32,
    pub radius: u8,
    /// Space between the cards, in points.
    pub gap: u8,
    /// How strong the coloured light behind the cards is.
    pub glow: f32,
    /// Panels touch each other instead of floating apart.
    pub joined: bool,
    /// Whether the desktop seen through the window is blurred.
    pub blur: bool,
}

impl Default for Skin {
    fn default() -> Self {
        Self::CLASSIC
    }
}

/// The looks that ship with the app. Their names are their own and are not
/// translated.
pub const PRESETS: [(&str, Skin); 7] = [
    ("Mensajes", Skin::MENSAJES),
    ("Aurora", Skin::AURORA),
    ("Cristal puro", Skin::NIEBLA),
    ("Grafito", Skin::GRAFITO),
    ("Papel", Skin::PAPEL),
    ("Neón", Skin::NEON),
    ("Atardecer", Skin::ATARDECER),
];

fn rgb([r, g, b]: [u8; 3]) -> Color32 {
    Color32::from_rgb(r, g, b)
}

impl Skin {
    /// The default look: black, blue for your messages and grey for theirs.
    pub const MENSAJES: Skin = Skin {
        surface: Surface::Messages,
        back: [0x00, 0x00, 0x00],
        glow_a: [0x00, 0x00, 0x00],
        glow_b: [0x00, 0x00, 0x00],
        accent: [0x0a, 0x84, 0xff],
        panel: [0x00, 0x00, 0x00],
        bubble_out: [0x00, 0x6e, 0xdb],
        bubble_in: [0x26, 0x26, 0x29],
        opacity: 1.0,
        radius: 16,
        gap: 0,
        glow: 0.0,
        joined: true,
        blur: false,
    };
    pub const AURORA: Skin = Skin {
        surface: Surface::Glass,
        back: [0x0f, 0x0c, 0x24],
        glow_a: [0x5b, 0x4b, 0xff],
        glow_b: [0xff, 0x4f, 0x7b],
        accent: [0x9d, 0x90, 0xff],
        panel: [0x1a, 0x16, 0x38],
        bubble_out: [0x4b, 0x3f, 0xd1],
        bubble_in: [0x2a, 0x25, 0x55],
        opacity: 0.66,
        radius: 18,
        gap: 10,
        glow: 0.5,
        joined: true,
        blur: true,
    };
    /// The theme's own look: its colours are only the starting point for
    /// someone who picks another surface from here.
    pub const CLASSIC: Skin = Skin {
        surface: Surface::Classic,
        ..Skin::AURORA
    };
    /// Pure glass: hardly any colour of its own, the desktop behind it.
    pub const NIEBLA: Skin = Skin {
        surface: Surface::Blur,
        back: [0x0c, 0x0e, 0x14],
        glow_a: [0x3a, 0x46, 0x5c],
        glow_b: [0x3a, 0x46, 0x5c],
        accent: [0x8f, 0xc4, 0xff],
        panel: [0x15, 0x19, 0x22],
        bubble_out: [0x24, 0x4f, 0x80],
        bubble_in: [0x2a, 0x2f, 0x3a],
        opacity: 0.4,
        radius: 16,
        gap: 8,
        glow: 0.0,
        joined: true,
        blur: true,
    };
    pub const GRAFITO: Skin = Skin {
        surface: Surface::Glass,
        back: [0x0c, 0x0d, 0x0f],
        glow_a: [0x4a, 0x4e, 0x57],
        glow_b: [0x4a, 0x4e, 0x57],
        accent: [0xff, 0xb5, 0x47],
        panel: [0x1b, 0x1d, 0x21],
        bubble_out: [0x5a, 0x43, 0x20],
        bubble_in: [0x26, 0x29, 0x2f],
        opacity: 0.66,
        radius: 14,
        gap: 8,
        glow: 0.35,
        joined: true,
        blur: true,
    };
    pub const PAPEL: Skin = Skin {
        surface: Surface::Glass,
        back: [0xe4, 0xde, 0xd2],
        glow_a: [0xc9, 0xbd, 0xa6],
        glow_b: [0xc9, 0xbd, 0xa6],
        accent: [0x3b, 0x35, 0xe0],
        panel: [0xfa, 0xf8, 0xf4],
        bubble_out: [0xda, 0xd7, 0xff],
        bubble_in: [0xee, 0xea, 0xe1],
        opacity: 0.7,
        radius: 20,
        gap: 12,
        glow: 0.3,
        joined: true,
        blur: true,
    };
    pub const NEON: Skin = Skin {
        surface: Surface::Glass,
        back: [0x05, 0x06, 0x0f],
        glow_a: [0x00, 0xe5, 0xff],
        glow_b: [0xff, 0x2b, 0xd6],
        accent: [0x22, 0xe3, 0xf5],
        panel: [0x0b, 0x0e, 0x1c],
        bubble_out: [0x12, 0x3a, 0x5a],
        bubble_in: [0x15, 0x17, 0x2b],
        opacity: 0.88,
        radius: 10,
        gap: 10,
        glow: 0.25,
        joined: true,
        blur: true,
    };
    pub const ATARDECER: Skin = Skin {
        surface: Surface::Glass,
        back: [0x24, 0x10, 0x1a],
        glow_a: [0xb8, 0x45, 0x5e],
        glow_b: [0xc9, 0x3b, 0x8c],
        accent: [0xff, 0x9d, 0x78],
        panel: [0x32, 0x1a, 0x26],
        bubble_out: [0x9c, 0x37, 0x48],
        bubble_in: [0x46, 0x27, 0x3a],
        opacity: 0.66,
        radius: 22,
        gap: 12,
        glow: 0.5,
        joined: true,
        blur: true,
    };

    /// Whether this look replaces the theme's.
    pub fn active(&self) -> bool {
        self.surface != Surface::Classic
    }

    /// Whether the window should let the desktop show through.
    pub fn sees_desktop(&self) -> bool {
        self.surface == Surface::Blur
    }

    /// The whole palette, worked out from the look's few colours. Text and
    /// bubbles are adjusted to stay readable whatever was picked.
    pub fn palette(&self) -> Palette {
        if self.surface == Surface::Messages {
            return self.messages_palette();
        }
        let panel = rgb(self.panel);
        let dark = contrast(panel, Color32::WHITE) > contrast(panel, Color32::BLACK);
        let base = if dark {
            Palette::dark()
        } else {
            Palette::light()
        };
        let ink = if dark {
            Color32::from_rgb(0xf4, 0xf3, 0xfa)
        } else {
            Color32::from_rgb(0x16, 0x14, 0x22)
        };
        let mix = |t: f32| theme::blend(panel, ink, t);
        let surface = mix(0.07);
        let surface_hover = mix(0.12);
        let surface_active = mix(0.17);
        let accent = readable_on(panel, rgb(self.accent), ink, 4.5);
        let on_accent = if contrast(accent, Color32::WHITE) > contrast(accent, Color32::BLACK) {
            Color32::WHITE
        } else {
            Color32::BLACK
        };
        // bubbles give way toward the panel until the text reads on them
        let bubble_out = readable_on(ink, rgb(self.bubble_out), panel, 4.5);
        let bubble_in = readable_on(ink, rgb(self.bubble_in), panel, 4.5);
        Palette {
            dark,
            window: rgb(self.back),
            panel,
            surface,
            surface_hover,
            surface_active,
            outline: mix(0.13),
            text: ink,
            secondary: readable_on(surface_active, theme::blend(ink, panel, 0.3), ink, 4.5),
            dim: readable_on(surface_hover, theme::blend(ink, panel, 0.4), ink, 4.5),
            accent,
            accent_hover: theme::blend(accent, ink, 0.15),
            on_accent,
            overlay: mix(0.04),
            chat: theme::blend(panel, rgb(self.back), 0.45),
            bubble_in,
            bubble_out,
            link: readable_on(bubble_in, accent, ink, 4.5),
            read: readable_on(bubble_out, accent, ink, 3.0),
            focus: None,
            bubbles: BubbleStyle::WhatsApp,
            skin: *self,
            ..base
        }
    }

    /// The Messages theme's own palette over this look's background, so its
    /// balloons, tails and text colours all apply.
    fn messages_palette(&self) -> Palette {
        let back = rgb(self.back);
        let dark = contrast(back, Color32::WHITE) > contrast(back, Color32::BLACK);
        let base = if dark {
            Palette::messages()
        } else {
            Palette::messages_light()
        };
        let mix = |t: f32| theme::blend(back, base.text, t);
        let accent = rgb(self.accent);
        Palette {
            window: back,
            panel: rgb(self.panel),
            chat: back,
            surface: mix(0.11),
            surface_hover: mix(0.15),
            surface_active: mix(0.19),
            outline: mix(0.14),
            overlay: mix(0.11),
            accent,
            accent_hover: theme::blend(accent, base.text, 0.2),
            bubble_in: rgb(self.bubble_in),
            bubble_out: rgb(self.bubble_out),
            skin: *self,
            ..base
        }
    }

    /// `color` as a card shows it, letting what is behind through.
    pub fn card_fill(&self, color: Color32) -> Color32 {
        color.gamma_multiply(self.opacity.clamp(0.1, 1.0))
    }

    /// The corner radius of cards.
    pub fn corner(&self) -> CornerRadius {
        CornerRadius::same(self.radius.min(28))
    }

    fn edge(&self, palette: &Palette) -> Stroke {
        match self.surface {
            Surface::Classic | Surface::Messages => Stroke::NONE,
            Surface::Solid => Stroke::new(1.0, palette.text.gamma_multiply(0.06)),
            Surface::Glass | Surface::Blur => Stroke::new(1.0, palette.text.gamma_multiply(0.14)),
            Surface::Neon => Stroke::new(1.5, palette.accent.gamma_multiply(0.7)),
        }
    }

    /// Turns a panel's frame into a floating card. The classic look keeps the
    /// frame as it came.
    pub fn card(&self, palette: &Palette, frame: Frame) -> Frame {
        if !self.active() {
            return frame;
        }
        if self.joined {
            return frame;
        }
        let gap = i8::try_from(self.gap.min(40) / 2).unwrap_or(4);
        frame
            .outer_margin(Margin::same(gap))
            .corner_radius(self.corner())
            .stroke(self.edge(palette))
    }

    /// Paints what lies behind the cards: a colour with soft lights on it, or
    /// a tint over the desktop when `desktop` shows through the window.
    pub fn paint_backdrop(&self, painter: &egui::Painter, rect: Rect, desktop: bool) {
        let back = rgb(self.back);
        let base = if desktop {
            // a sharp desktop needs a little more shade for text to read
            let least = if self.blur { 0.55 } else { 0.3 };
            back.gamma_multiply((self.opacity * 0.55).clamp(least, 1.0))
        } else {
            back
        };
        painter.rect_filled(rect, 0.0, base);
        let strength = (self.glow * 1.3).clamp(0.0, 1.0);
        if strength <= 0.0 {
            return;
        }
        let reach = rect.width().max(rect.height());
        // one hue only, stronger here and fainter there
        for (color, x, y, size) in [
            (self.glow_a, 0.10, 0.02, 0.62),
            (self.glow_a, 0.94, 0.96, 0.55),
            (self.glow_a, 0.66, 0.40, 0.30),
        ] {
            let center = pos2(
                rect.left() + rect.width() * x,
                rect.top() + rect.height() * y,
            );
            painter.add(light(center, reach * size, rgb(color).gamma_multiply(strength)));
        }
    }

    /// A message bubble without a tail. The first of a run gets a tighter
    /// corner on its sender's side (`first` is true for the right side).
    pub fn bubble(
        &self,
        palette: &Palette,
        rect: Rect,
        fill: Color32,
        first: Option<bool>,
    ) -> Shape {
        if fill == Color32::TRANSPARENT {
            return Shape::Noop;
        }
        let mut radius = CornerRadius::same(self.radius.clamp(4, 18));
        match first {
            Some(true) => radius.ne = radius.ne.min(5),
            Some(false) => radius.nw = radius.nw.min(5),
            None => {}
        }
        let own = fill == palette.bubble_out;
        let (fill, edge) = match self.surface {
            Surface::Glass | Surface::Blur if own => (fill.gamma_multiply(0.94), Stroke::NONE),
            Surface::Glass | Surface::Blur => (
                fill.gamma_multiply(0.8),
                Stroke::new(1.0, palette.text.gamma_multiply(0.06)),
            ),
            Surface::Neon => (fill, Stroke::new(1.0, palette.accent.gamma_multiply(0.45))),
            Surface::Classic | Surface::Solid | Surface::Messages => (fill, Stroke::NONE),
        };
        let mut shadow = palette.bubble_shadow();
        shadow.color = shadow.color.gamma_multiply(0.5);
        Shape::Vec(vec![
            Shape::Rect(shadow.as_shape(rect, radius)),
            Shape::Rect(RectShape::new(rect, radius, fill, edge, StrokeKind::Inside)),
        ])
    }
}

/// A round light that fades to nothing at its rim.
fn light(center: Pos2, radius: f32, color: Color32) -> Shape {
    const SIDES: u32 = 48;
    let mut mesh = Mesh::default();
    mesh.colored_vertex(center, color);
    for (distance, shade) in [(0.55, color.gamma_multiply(0.7)), (1.0, Color32::TRANSPARENT)] {
        for side in 0..SIDES {
            let angle = side as f32 / SIDES as f32 * std::f32::consts::TAU;
            mesh.colored_vertex(
                center + egui::vec2(angle.cos(), angle.sin()) * radius * distance,
                shade,
            );
        }
    }
    for side in 0..SIDES {
        let next = (side + 1) % SIDES;
        let (inner, inner_next) = (1 + side, 1 + next);
        let (outer, outer_next) = (1 + SIDES + side, 1 + SIDES + next);
        mesh.add_triangle(0, inner, inner_next);
        mesh.add_triangle(inner, outer, outer_next);
        mesh.add_triangle(inner, outer_next, inner_next);
    }
    Shape::mesh(mesh)
}
