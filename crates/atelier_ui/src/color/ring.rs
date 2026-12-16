use egui::*;
use palette::{Hsv, RgbHue, Srgb, convert::FromColorUnclamped};

use super::swatch::Swatch;

const SEGMENTS: u32 = 96;

pub struct Ring {
    pub center: Pos2,
    pub inner: f32,
    pub outer: f32,
}

impl Ring {
    pub fn paint(&self, painter: &Painter) {
        let mut mesh = Mesh::default();

        for step in 0..=SEGMENTS {
            let hue = Self::top() + step as f32 / SEGMENTS as f32 * 360.0;
            let color = Hsv::new(hue, 1.0, 1.0).to_color32();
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

    pub fn position(&self, hue: RgbHue) -> Pos2 {
        self.center + Self::direction(hue) * (self.inner + self.outer) / 2.0
    }

    pub fn contains(&self, position: Pos2) -> bool {
        self.center.distance(position) >= self.inner
    }

    pub fn hue_at(&self, position: Pos2) -> RgbHue {
        let offset = position - self.center;
        Self::top() + offset.x.atan2(-offset.y).to_degrees()
    }

    fn top() -> RgbHue {
        Hsv::from_color_unclamped(Srgb::new(1.0, 0.0, 0.0)).hue
    }

    fn direction(hue: RgbHue) -> Vec2 {
        let radians = (hue - Self::top()).into_positive_radians();
        vec2(radians.sin(), -radians.cos())
    }
}
