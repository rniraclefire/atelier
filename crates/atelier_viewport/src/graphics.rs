use std::sync::Arc;

use anyhow::anyhow;
use eframe::{CreationContext, egui_wgpu::RenderState};
use r_object::{
    r_object_assets::{AssetConfig, Assets},
    render::Renderer,
};

#[derive(Clone)]
pub struct Graphics {
    pub renderer: Arc<Renderer>,
    pub render_state: RenderState,
}

impl Graphics {
    pub fn new(
        gpu: Arc<r_object::render::gpu::Gpu>,
        cc: &CreationContext<'_>,
        assets: AssetConfig,
    ) -> anyhow::Result<Self> {
        let render_state = cc
            .wgpu_render_state
            .clone()
            .ok_or_else(|| anyhow!("eframe isn't using the wgpu renderer"))?;

        let renderer = Renderer::new(gpu, Assets::new(assets))?;

        Ok(Self {
            renderer: Arc::new(renderer),
            render_state,
        })
    }
}
