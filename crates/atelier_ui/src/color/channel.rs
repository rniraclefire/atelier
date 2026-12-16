use egui::*;

const DRAG_STEPS_ACROSS_RANGE: f32 = 255.0;

#[derive(Clone, Copy)]
pub(crate) struct Channel {
    scale: f32,
    min: f32,
    max: f32,
    wraps: bool,
    decimals: usize,
    suffix: &'static str,
}

impl Channel {
    pub const BYTE: Self = Self {
        scale: 255.0,
        min: 0.0,
        max: 255.0,
        wraps: false,
        decimals: 0,
        suffix: "",
    };

    pub const PERCENT: Self = Self {
        scale: 100.0,
        min: 0.0,
        max: 100.0,
        wraps: false,
        decimals: 0,
        suffix: "%",
    };

    pub const DEGREES: Self = Self {
        scale: 1.0,
        min: 0.0,
        max: 360.0,
        wraps: true,
        decimals: 0,
        suffix: "°",
    };

    pub const CHROMA: Self = Self {
        scale: 1.0,
        min: 0.0,
        max: 0.4,
        wraps: false,
        decimals: 3,
        suffix: "",
    };

    pub const AXIS: Self = Self {
        scale: 1.0,
        min: -0.4,
        max: 0.4,
        wraps: false,
        decimals: 3,
        suffix: "",
    };

    pub fn show(self, ui: &mut Ui, value: &mut f32) -> Response {
        let span = self.max - self.min;
        let mut shown = *value * self.scale;
        let response = ui.add(
            DragValue::new(&mut shown)
                .speed(span / DRAG_STEPS_ACROSS_RANGE)
                .fixed_decimals(self.decimals)
                .suffix(self.suffix),
        );

        if response.changed() {
            if self.wraps {
                shown = (shown - self.min).rem_euclid(span) + self.min;
            } else if response.dragged() {
                shown = shown.clamp(self.min, self.max);
            }
            *value = shown / self.scale;
        }

        response
    }
}
