use atelier_theme::Theme;
use egui::*;
use rbx_dom_weak::types::BrickColor;

use super::palette::{GRAYSCALE, HONEYCOMB};
use crate::UiExt;

pub struct BrickColorPicker<'a> {
    id: Id,
    value: &'a mut BrickColor,
}

impl<'a> BrickColorPicker<'a> {
    const RADIUS: usize = 6;
    const ROWS: usize = 2 * Self::RADIUS + 1;
    const ROW_STEP: f32 = 0.75;

    pub fn new(id: Id, value: &'a mut BrickColor) -> Self {
        Self { id, value }
    }

    fn cell_size(radius: f32) -> Vec2 {
        vec2(3.0_f32.sqrt() * radius, 2.0 * radius)
    }

    fn honeycomb_size(radius: f32, gap: f32) -> Vec2 {
        let cell = Self::cell_size(radius);
        vec2(
            Self::ROWS as f32 * cell.x,
            (Self::ROWS - 1) as f32 * Self::ROW_STEP * cell.y + 2.0 * cell.y + gap,
        )
    }

    fn row(origin: Pos2, cell: Vec2, row: f32, count: usize) -> impl Iterator<Item = Pos2> {
        let indent = (Self::ROWS - count) as f32 * 0.5;
        (0..count).map(move |column| {
            origin + vec2((indent + column as f32) * cell.x, row * Self::ROW_STEP * cell.y)
        })
    }

    fn cells(origin: Pos2, radius: f32, gap: f32) -> impl Iterator<Item = (BrickColor, Pos2)> {
        let cell = Self::cell_size(radius);
        let honeycomb = (0..Self::ROWS).flat_map(move |row| {
            Self::row(origin, cell, row as f32, Self::ROWS - row.abs_diff(Self::RADIUS))
        });
        let below = origin + vec2(0.0, cell.y * (1.0 - Self::ROW_STEP) + gap);
        let grayscale = Self::row(below, cell, Self::ROWS as f32, GRAYSCALE.len());
        HONEYCOMB.into_iter().zip(honeycomb).chain(GRAYSCALE.into_iter().zip(grayscale))
    }

    fn hexagon(center: Pos2, radius: f32) -> Vec<Pos2> {
        (0..6)
            .map(|corner| {
                let angle = (60.0 * corner as f32 - 30.0).to_radians();
                center + radius * vec2(angle.cos(), angle.sin())
            })
            .collect()
    }

    fn color(brick_color: BrickColor) -> Color32 {
        let rgb = brick_color.to_color3uint8();
        Color32::from_rgb(rgb.r, rgb.g, rgb.b)
    }
}

impl Widget for BrickColorPicker<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let theme = Theme::of(ui);

        let radius = theme.metrics.control_height / 2.0;
        let cell = Self::cell_size(radius);

        let size = Self::honeycomb_size(radius, theme.metrics.gap);
        ui.set_width(size.x);

        let search_id = self.id.with("search");
        let mut search: String = ui.data(|data| data.get_temp(search_id)).unwrap_or_default();
        ui.add_text_field(&mut search, "Search");

        let query = search.to_lowercase();
        ui.data_mut(|data| data.insert_temp(search_id, search));

        let hovered_id = self.id.with("hovered");
        let shown = ui.data(|data| data.get_temp(hovered_id)).unwrap_or(*self.value);
        ui.vertical_centered(|ui| {
            ui.label(format!("{shown}"));
        });

        let (rect, mut response) = ui.allocate_exact_size(size, Sense::hover());
        let origin = rect.min + cell / 2.0;
        let painter = ui.painter_at(rect.expand(theme.metrics.handle_stroke));

        let mut hovered = None;

        for (index, (brick_color, center)) in
            Self::cells(origin, radius, theme.metrics.gap).enumerate()
        {
            let hit = Rect::from_center_size(center, vec2(cell.x, cell.y * Self::ROW_STEP));
            let cell_response = ui.interact(hit, self.id.with(index), Sense::click());

            let matches =
                query.is_empty() || brick_color.to_string().to_lowercase().contains(&query);

            let mut fill = Self::color(brick_color);
            if !matches {
                fill = theme.palette.dimmed(fill);
            }

            painter.add(Shape::convex_polygon(
                Self::hexagon(center, radius),
                fill,
                theme.stroke(theme.palette.control),
            ));

            if cell_response.hovered() {
                hovered = Some((brick_color, center, radius));
            }

            if cell_response.clicked() {
                *self.value = brick_color;
                response.mark_changed();
                ui.close();
            }
        }

        if let Some((_, center, radius)) = hovered {
            painter.add(Shape::closed_line(
                Self::hexagon(center, radius),
                Stroke::new(theme.metrics.handle_stroke, theme.palette.foreground),
            ));
        }

        ui.data_mut(|data| match hovered {
            Some((brick_color, ..)) => data.insert_temp(hovered_id, brick_color),
            None => data.remove::<BrickColor>(hovered_id),
        });

        response
    }
}
