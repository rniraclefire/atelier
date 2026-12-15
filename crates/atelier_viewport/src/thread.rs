use std::sync::mpsc::{Receiver, Sender};

use anyhow::Result;
use egui::Vec2;
use r_object::{render::ViewRequest, scene::typed_delta::TypedDeltaFrame};

pub enum RenderJob {
    Delta(TypedDeltaFrame),
    View(ViewRequest),
}

pub struct RenderThread {
    jobs: Sender<RenderJob>,
    frames: Receiver<Result<wgpu::Texture>>,
    size: Option<Vec2>,
}

impl RenderThread {}
