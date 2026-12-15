use std::sync::Arc;

use anyhow::Error;
use atelier::Atelier;
use r_object::render::gpu::Gpu;

fn main() -> anyhow::Result<()> {
    env_logger::init();

    let gpu = Arc::new(Gpu::new().map_err(Error::msg)?);

    eframe::run_native(
        Atelier::NAME,
        Atelier::native_options(&gpu),
        Box::new(|cc| Ok(Box::new(Atelier::new(cc, gpu)?))),
    )
    .map_err(Error::msg)
}
