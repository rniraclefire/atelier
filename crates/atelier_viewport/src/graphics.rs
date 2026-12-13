use std::sync::Arc;

#[derive(Clone)]
pub struct Graphics {
    pub renderer: Arc<r_object::render::Renderer>,
    pub render_state: eframe::egui_wgpu::RenderState,
}

impl Graphics {
    pub fn new(
        gpu: Arc<r_object::render::gpu::Gpu>,
        cc: &eframe::CreationContext<'_>,
        assets: r_object_assets::AssetConfig,
    ) -> anyhow::Result<Self> {
        let render_state = cc
            .wgpu_render_state
            .clone()
            .ok_or_else(|| anyhow::anyhow!("eframe isn't using the wgpu renderer"))?;

        let renderer = r_object::render::Renderer::new(gpu, r_object_assets::Assets::new(assets))?;

        Ok(Self {
            renderer: Arc::new(renderer),
            render_state,
        })
    }
}
