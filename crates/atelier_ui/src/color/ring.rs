use egui::*;

use super::model::Hsv;

const SEGMENTS: u32 = 96;

pub(super) struct Ring {
    pub center: Pos2,
    pub inner: f32,
    pub outer: f32,
}

impl Ring {
    pub fn paint(&self, painter: &Painter) {
        let mut mesh = Mesh::default();

        for step in 0..=SEGMENTS {
            let hue = step as f32 / SEGMENTS as f32 * 360.0;
            let color = Hsv::pure(hue).to_color32();
            let direction = Self::direction(hue);
            mesh.colored_vertex(self.center + direction * self.inner, color);
            mesh.colored_vertex(self.center + direction * self.outer, color);

            if step > 0 {
                let last = step * 2;
                mesh.add_triangle(last - 2, last - 1, last);
                mesh.add_triangle(last - 1, last + 1, last);
            }
        }

        painter.add(mesh);
    }

    pub fn position(&self, hue: f32) -> Pos2 {
        self.center + Self::direction(hue) * (self.inner + self.outer) / 2.0
    }

    pub fn contains(&self, position: Pos2) -> bool {
        self.center.distance(position) >= self.inner
    }

    pub fn hue_at(&self, position: Pos2) -> f32 {
        let offset = position - self.center;
        offset.x.atan2(-offset.y).to_degrees().rem_euclid(360.0)
    }

    fn direction(hue: f32) -> Vec2 {
        let radians = hue.to_radians();
        vec2(radians.sin(), -radians.cos())
    }
}
