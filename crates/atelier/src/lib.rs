use atelier_editor::Editor;
use atelier_home::Home;
use atelier_ui::icons;
use eframe::{
    App, CreationContext, NativeOptions,
    egui::FontDefinitions,
    egui_wgpu::{WgpuConfiguration, WgpuSetup, WgpuSetupExisting},
};
use egui_shadcn::Theme;
use r_object::render::gpu::Gpu;

pub enum Screen {
    Home(Home),
    Editor(Box<Editor>),
}

impl Default for Screen {
    fn default() -> Self {
        Self::Home(Home::default())
    }
}

pub struct Atelier {
    screen: Screen,
    theme: Theme,
}

impl Atelier {
    pub const NAME: &'static str = "Atelier";
    pub const ID: &'static str = "org.teamfireworks.Atelier";

    pub fn new(cc: &CreationContext, _gpu: Gpu) -> Self {
        let mut definitions = FontDefinitions::default();
        icons::insert_fonts(&mut definitions);
        cc.egui_ctx.set_fonts(definitions);

        // fps demon
        // shit nvm it doesnt even work
        // cc.egui_ctx.style_mut(|s| s.animation_time = 0.0);

        Self {
            screen: Screen::default(),
            theme: Theme::default(),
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
    fn update(&mut self, ctx: &eframe::egui::Context, frame: &mut eframe::Frame) {
        match &mut self.screen {
            Screen::Home(home) => home.show(ctx, &self.theme),
            Screen::Editor(_) => todo!(),
        }
    }
}
