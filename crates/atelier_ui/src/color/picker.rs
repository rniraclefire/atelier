use egui::*;

use super::{
    diamond::Diamond,
    model::{ColorModel, Hsv},
    notation::Notation,
    ring::Ring,
};
use crate::Theme;

#[derive(Clone, Copy)]
enum Grab {
    Ring,
    Diamond,
}

pub struct ColorPicker<'a> {
    pub id: Id,
    pub rgb: &'a mut [f32; 3],
}

impl<'a> ColorPicker<'a> {
    pub fn new(id: Id, rgb: &'a mut [f32; 3]) -> Self {
        Self { id, rgb }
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

    fn saved_color(ui: &Ui, id: Id, rgb: [f32; 3]) -> Hsv {
        match ui.data(|data| data.get_temp::<Hsv>(id)) {
            Some(saved) if saved.to_rgb() == rgb => saved,
            Some(saved) => {
                let fresh = Hsv::from_rgb(rgb);
                if fresh.saturation == 0.0 {
                    Hsv {
                        hue: saved.hue,
                        ..fresh
                    }
                } else {
                    fresh
                }
            }
            None => Hsv::from_rgb(rgb),
        }
    }
}

impl Widget for ColorPicker<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let theme = Theme::of(ui);
        let (rect, mut response) =
            ui.allocate_exact_size(Vec2::splat(theme.popup_width), Sense::click_and_drag());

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

        let color_id = self.id.with("color");
        let grab_id = self.id.with("grab");
        let mut color = Self::saved_color(ui, color_id, *self.rgb);

        if let Some(pointer) = response.interact_pointer_pos() {
            let grab = ui.data_mut(|data| {
                *data.get_temp_mut_or_insert_with(grab_id, || {
                    if ring.contains(pointer) {
                        Grab::Ring
                    } else {
                        Grab::Diamond
                    }
                })
            });

            color = match grab {
                Grab::Ring => Hsv {
                    hue: ring.hue_at(pointer),
                    ..color
                },
                Grab::Diamond => diamond.color_at(pointer, color.hue),
            };

            *self.rgb = color.to_rgb();
            response.mark_changed();
        } else {
            ui.data_mut(|data| data.remove::<Grab>(grab_id));
        }

        ui.data_mut(|data| data.insert_temp(color_id, color));

        let painter = ui.painter();
        ring.paint(painter);
        diamond.paint(painter, color.hue);
        Self::paint_handle(
            painter,
            &theme,
            ring.position(color.hue),
            Hsv::pure(color.hue).to_color32(),
        );
        Self::paint_handle(painter, &theme, diamond.position(color), color.to_color32());

        ui.horizontal(|ui| {
            let notation_id = self.id.with("notation");
            let mut notation = Notation::load(ui, notation_id);
            notation.show_combo(ui, notation_id);
            notation.store(ui, notation_id);
            response |= notation.show_editor(ui, notation_id, self.rgb);
        });

        response
    }
}
