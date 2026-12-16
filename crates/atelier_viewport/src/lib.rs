mod deltas;
mod freecam;
mod graphics;
mod thread;

use std::time::Instant;

use atelier_core::Document;
use eframe::egui_wgpu;
use egui::*;

pub use graphics::Graphics;
use r_object::scene::typed_delta::TypedDeltaFrame;

use crate::{
    deltas::convert_typed_delta_into,
    freecam::Freecam,
    thread::{RenderJob, RenderThread},
};

#[derive(Default)]
pub struct Viewport {
    frame: u32,
    camera: Option<Freecam>,
    last: Option<Instant>,
    thread: Option<RenderThread>,
    shown: Option<(wgpu::Texture, egui::TextureId)>,
}

impl Viewport {
    pub fn show(&mut self, ui: &mut Ui, document: &mut Document, graphics: &Graphics) {
        ui.label(format!(
            "FPS: {}",
            (1.0 / ui.input(|i| i.stable_dt)).round()
        ));

        let (rect, response) = ui.allocate_exact_size(ui.available_size(), Sense::click_and_drag());
        if rect.width() < 1.0 || rect.height() < 1.0 {
            return;
        }

        let thread = self.thread.get_or_insert_with(|| {
            RenderThread::spawn(graphics.renderer.clone(), ui.ctx().clone())
        });

        let now = Instant::now();
        // (capped: a long pause, like the window in the background, doesn't burst every particle at once)
        let dt = self
            .last
            .map_or(0.0, |last| (now - last).as_secs_f64())
            .min(0.1);
        self.last = Some(now);

        document.place().state_mut().sched.now += dt;
        document
            .recorder()
            .sample(&document.place().engine_rc(), self.frame);
        self.frame += 1;
        if let Some(delta) = document.recorder().take_typed() {
            let mut frame = TypedDeltaFrame::default();
            convert_typed_delta_into(delta, &mut frame);
            thread.send(RenderJob::Delta(frame));
        }

        let scale = ui.ctx().pixels_per_point();
        let size = [
            Self::px(rect.width() * scale),
            Self::px(rect.height() * scale),
        ];

        let camera = self
            .camera
            .get_or_insert_with(|| Freecam::from_place(document.place()));
        let moved = camera.update(ui, &response);
        if moved {
            camera.write_to(document.place());
        }
        if moved || thread.size != Some(size) {
            thread.size = Some(size);
            thread.send(RenderJob::View(camera.view(size)));
        }

        if let Some(result) = thread.frames.try_iter().last() {
            match result {
                Ok(texture) => self.present(texture, &graphics.render_state),
                Err(error) => log::error!("viewport: {error:#}"),
            }
        }

        if let Some((_, id)) = &self.shown {
            let uv = egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0));
            ui.painter().image(*id, rect, uv, egui::Color32::WHITE);
        }
    }

    fn present(&mut self, texture: wgpu::Texture, render_state: &egui_wgpu::RenderState) {
        let mut renderer = render_state.renderer.write();

        if let Some((_, id)) = self.shown.take() {
            renderer.free_texture(&id);
        }

        let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
        let id =
            renderer.register_native_texture(&render_state.device, &view, wgpu::FilterMode::Linear);

        self.shown = Some((texture, id));
    }

    fn px(points: f32) -> u32 {
        points.round().max(1.0) as u32
    }
}
