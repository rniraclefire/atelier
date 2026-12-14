use std::path::PathBuf;

use atelier_editor::Editor;
use atelier_ui::Theme;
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
}

impl Atelier {
    pub const NAME: &'static str = "Atelier";
    pub const ID: &'static str = "org.teamfireworks.Atelier";

    const TESTBED: &'static str = concat!(env!("CARGO_MANIFEST_DIR"), "/testbed.rbxl");

    pub fn new(cc: &CreationContext, _gpu: Gpu) -> Self {
        Theme::default().install(&cc.egui_ctx);
        let path = PathBuf::from(Atelier::TESTBED);
        Self {
            screen: Screen::Editor(Box::new(Editor::open(&path).expect("ur stupid"))),
        }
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
    fn update(&mut self, ctx: &Context, frame: &mut Frame) {
        match &mut self.screen {
            Screen::Home => todo!(),
            Screen::Editor(editor) => {
                editor.show(ctx);
                editor.document.flush();
            }
        }
    }
}
