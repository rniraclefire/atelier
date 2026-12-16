use egui::*;
use palette::{Hsv, Srgb, convert::FromColorUnclamped};

use super::{diamond::Diamond, harmony::Harmony, notation::Notation, ring::Ring, swatch::Swatch};
use crate::Theme;

const ACHROMATIC_SATURATION: f32 = 1e-5;

#[derive(Clone, Copy)]
enum Grab {
    Ring,
    Diamond,
}

struct Wheel {
    ring: Ring,
    diamond: Diamond,
}

impl Wheel {
    fn new(rect: Rect, theme: &Theme) -> Self {
        let center = rect.center();
        let outer = rect.width() / 2.0;
        let ring = Ring {
            center,
            inner: outer - theme.control_height,
            outer,
        };
        let diamond = Diamond {
            center,
            radius: ring.inner - theme.spacing,
        };
        Self { ring, diamond }
    }

    fn grab(&self, pointer: Pos2) -> Grab {
        if self.ring.contains(pointer) {
            Grab::Ring
        } else {
            Grab::Diamond
        }
    }

    fn drag(&self, grab: Grab, pointer: Pos2, color: Hsv) -> Hsv {
        match grab {
            Grab::Ring => Hsv::new(self.ring.hue_at(pointer), color.saturation, color.value),
            Grab::Diamond => self.diamond.color_at(pointer, color.hue),
        }
    }

    fn paint(&self, painter: &Painter, theme: &Theme, color: Hsv, harmony: Harmony) {
        self.ring.paint(painter);
        self.diamond.paint(painter, color.hue);
        self.paint_harmony(painter, theme, color, harmony);
        Self::paint_handle(
            painter,
            theme,
            self.ring.position(color.hue),
            Hsv::new(color.hue, 1.0, 1.0).to_color32(),
        );
        Self::paint_handle(
            painter,
            theme,
            self.diamond.position(color),
            color.to_color32(),
        );
    }

    fn paint_harmony(&self, painter: &Painter, theme: &Theme, base: Hsv, harmony: Harmony) {
        let offsets = harmony.hue_offsets();
        if offsets.is_empty() {
            return;
        }

        let points: Vec<Pos2> = std::iter::once(0.0)
            .chain(offsets.iter().copied())
            .map(|offset| self.ring.position(base.hue + offset))
            .collect();

        let stroke = theme.marker_stroke();
        painter.add(Shape::closed_line(points.clone(), stroke));
        for point in &points[1..] {
            painter.circle_filled(*point, theme.marker_size / 2.0, stroke.color);
        }
    }

    fn paint_handle(painter: &Painter, theme: &Theme, position: Pos2, fill: Color32) {
        let radius = theme.handle_size / 2.0;
        let stroke = Stroke::new(theme.handle_stroke_width, theme.palette.text);
        painter.circle(position, radius, fill, stroke);
        painter.circle_stroke(
            position,
            radius + theme.handle_stroke_width,
            theme.divider_stroke(),
        );
    }
}

pub struct ColorPicker<'a> {
    pub id: Id,
    pub rgb: &'a mut [f32; 3],
}

impl<'a> ColorPicker<'a> {
    pub fn new(id: Id, rgb: &'a mut [f32; 3]) -> Self {
        Self { id, rgb }
    }

    fn saved_color(&self, ui: &Ui) -> Hsv {
        let fresh = Hsv::from_color_unclamped(Srgb::from(*self.rgb));
        match ui.data(|data| data.get_temp::<Hsv>(self.id)) {
            Some(saved) if <[f32; 3]>::from(Srgb::from_color_unclamped(saved)) == *self.rgb => {
                saved
            }

            Some(saved) if fresh.saturation <= ACHROMATIC_SATURATION => {
                Hsv::new(saved.hue, fresh.saturation, fresh.value)
            }

            _ => fresh,
        }
    }

    fn save_color(&self, ui: &Ui, color: Hsv) {
        ui.data_mut(|data| data.insert_temp(self.id, color));
    }

    fn set_color(&mut self, ui: &Ui, color: Hsv) {
        *self.rgb = Srgb::from_color_unclamped(color).into();
        self.save_color(ui, color);
    }
}

impl Widget for ColorPicker<'_> {
    fn ui(mut self, ui: &mut Ui) -> Response {
        let theme = Theme::of(ui);
        ui.set_max_width(theme.popup_width);

        let (rect, mut response) =
            ui.allocate_exact_size(Vec2::splat(theme.popup_width), Sense::click_and_drag());
        let wheel = Wheel::new(rect, &theme);
        let grab_id = self.id.with("grab");

        if let Some(pointer) = response.interact_pointer_pos() {
            let grab = ui.data_mut(|data| {
                *data.get_temp_mut_or_insert_with(grab_id, || wheel.grab(pointer))
            });
            let color = wheel.drag(grab, pointer, self.saved_color(ui));
            self.set_color(ui, color);
            response.mark_changed();
        } else {
            ui.data_mut(|data| data.remove::<Grab>(grab_id));
        }

        let notation_id = self.id.with("notation");
        let mut notation = Notation::load(ui, notation_id);
        ui.horizontal(|ui| {
            notation.show_combo(ui, notation_id);
            response |= notation.show_editor(ui, notation_id, self.rgb);
        });
        notation.store(ui, notation_id);

        let harmony_id = self.id.with("harmony");
        let mut harmony = Harmony::load(ui, harmony_id);
        ui.horizontal(|ui| {
            harmony.show_combo(ui, harmony_id);
            let base = self.saved_color(ui);
            if let Some(picked) = harmony.show_swatches(ui, base) {
                self.set_color(ui, picked);
                response.mark_changed();
            }
        });
        harmony.store(ui, harmony_id);

        let color = self.saved_color(ui);
        self.save_color(ui, color);
        wheel.paint(ui.painter(), &theme, color, harmony);

        response
    }
}
