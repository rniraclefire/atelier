use std::{path::PathBuf, sync::Arc};

use anyhow::Result;
use atelier_editor::Editor;
use atelier_graphics::Graphics;
use atelier_ui::{ClassIcons, Theme};
use eframe::{
    App, CreationContext, Frame, NativeOptions,
    egui::Context,
    egui_wgpu::{WgpuConfiguration, WgpuSetup, WgpuSetupExisting},
};
use r_object::render::gpu::Gpu;

pub enum Screen {
    Home,
    Editor(Box<Editor>),
}

pub struct Atelier {
    screen: Screen,
    graphics: Graphics,
}

impl Atelier {
    pub const NAME: &'static str = "Atelier";
    pub const ID: &'static str = "io.github.rniraclefire.Atelier";

    const TESTBED: &'static str = concat!(env!("CARGO_MANIFEST_DIR"), "/testbed.rbxl");

    pub fn new(cc: &CreationContext, gpu: Arc<Gpu>) -> Result<Self> {
        Theme::default().install(&cc.egui_ctx);

        let state_dir = eframe::storage_dir(Self::ID).unwrap_or_else(|| ".atelier".into());
        let assets = r_object_assets::AssetConfig::new(state_dir.join("ror"));
        let graphics = Graphics::new(gpu, cc, assets)?;

        egui_extras::install_image_loaders(&cc.egui_ctx);
        ClassIcons::new(None).install(&cc.egui_ctx);

        Ok(Self {
            screen: Screen::Editor(Box::new(
                Editor::open(&PathBuf::from(Atelier::TESTBED), graphics.clone())
                    .expect("ur stupid"),
            )),
            graphics,
        })
    }

    pub fn native_options(gpu: &Gpu) -> NativeOptions {
        NativeOptions {
            wgpu_options: WgpuConfiguration {
                wgpu_setup: WgpuSetup::Existing(WgpuSetupExisting {
                    instance: gpu.instance.clone(),
                    adapter: gpu.adapter.clone(),
                    device: gpu.device.clone(),
                    queue: gpu.queue.clone(),
                }),
                ..Default::default()
            },
            ..Default::default()
        }
    }
}

impl App for Atelier {
    fn update(&mut self, ctx: &Context, _: &mut Frame) {
        match &mut self.screen {
            Screen::Home => todo!(),
            Screen::Editor(editor) => {
                editor.show(ctx);
                editor.host.document.flush();
            }
        }
    }
}
