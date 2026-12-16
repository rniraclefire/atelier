use egui::*;
use palette::{Hsv, RgbHue};

use super::swatch::Swatch;

const GRID: u32 = 16;

pub struct Diamond {
    pub center: Pos2,
    pub radius: f32,
}

impl Diamond {
    pub fn paint(&self, painter: &Painter, hue: RgbHue) {
        let mut mesh = Mesh::default();

        for row in 0..=GRID {
            for column in 0..=GRID {
                let color = Hsv::new(
                    hue,
                    column as f32 / GRID as f32,
                    1.0 - row as f32 / GRID as f32,
                );
                mesh.colored_vertex(self.position(color), color.to_color32());

                if row > 0 && column > 0 {
                    let here = row * (GRID + 1) + column;
                    let above = here - (GRID + 1);
                    mesh.add_triangle(above - 1, above, here);
                    mesh.add_triangle(above - 1, here, here - 1);
                }
            }
        }

        painter.add(mesh);
    }

    pub fn position(&self, color: Hsv) -> Pos2 {
        let saturation = color.saturation.clamp(0.0, 1.0);
        let darkness = 1.0 - color.value.clamp(0.0, 1.0);
        let x = saturation - darkness;
        let y = saturation + darkness - 1.0;
        self.center + vec2(x, y) * self.radius
    }

    pub fn color_at(&self, position: Pos2, hue: RgbHue) -> Hsv {
        let point = (position - self.center) / self.radius;
        Hsv::new(
            hue,
            ((point.x + point.y + 1.0) / 2.0).clamp(0.0, 1.0),
            ((1.0 + point.x - point.y) / 2.0).clamp(0.0, 1.0),
        )
    }
}
