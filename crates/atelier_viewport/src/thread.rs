use std::{
    sync::{
        Arc,
        mpsc::{self, Receiver, RecvTimeoutError, Sender},
    },
    thread,
    time::Duration,
};

use anyhow::{Context, Result};
use r_object::{
    render::{ClipKept, Renderer, ViewRequest},
    scene::{live::Live, typed_delta::TypedDeltaFrame},
};

pub enum RenderJob {
    Delta(TypedDeltaFrame),
    View(ViewRequest),
}

pub struct RenderThread {
    pub jobs: Sender<RenderJob>,
    pub frames: Receiver<Result<wgpu::Texture>>,
    pub size: Option<[u32; 2]>,
}

impl RenderThread {
    pub fn spawn(renderer: Arc<Renderer>, repaint: egui::Context) -> Self {
        let (jobs, inbox) = mpsc::channel();
        let (outbox, frames) = mpsc::channel();

        thread::Builder::new()
            .name("viewport_render".into())
            .spawn(move || run(&renderer, &inbox, &outbox, &repaint))
            .expect("spawn viewport render thread");

        Self {
            jobs,
            frames,
            size: None,
        }
    }

    pub fn send(&self, job: RenderJob) {
        if self.jobs.send(job).is_err() {
            log::error!("viewport render thread stopped");
        }
    }
}

const LOADING_REDRAW: Duration = Duration::from_millis(250);

fn run(
    renderer: &Renderer,
    inbox: &Receiver<RenderJob>,
    outbox: &Sender<anyhow::Result<wgpu::Texture>>,
    repaint: &egui::Context,
) {
    let mut live = Live::new().without_screen();
    let mut kept = ClipKept::live();
    let mut view: Option<ViewRequest> = None;
    let mut shown: Option<wgpu::Texture> = None;
    let mut loading = false;

    loop {
        let first = match inbox.recv_timeout(LOADING_REDRAW) {
            Ok(job) => Some(job),
            Err(RecvTimeoutError::Timeout) if loading => None,
            Err(RecvTimeoutError::Timeout) => continue,
            Err(RecvTimeoutError::Disconnected) => break,
        };

        for job in first.into_iter().chain(inbox.try_iter()) {
            match job {
                RenderJob::Delta(delta) => {
                    if let Err(error) = live.push_typed(delta) {
                        log::error!("viewport: delta: {error:#}");
                    }
                }
                RenderJob::View(new) => {
                    live.set_aspect(new.width as f32 / new.height as f32);
                    view = Some(new);
                }
            }
        }

        let Some(view) = &view else { continue };

        let drawn = live.frame().and_then(|scene| {
            let (mut images, stats) =
                renderer.render_interactive(scene, std::slice::from_ref(view), &mut kept)?;
            loading = !stats.missing.is_empty();
            images
                .pop()
                .and_then(|image| image.texture)
                .context("r-object drew no texture")
        });

        if let Ok(texture) = &drawn
            && let Some(old) = shown.replace(texture.clone())
        {
            renderer.give_back(old);
        }

        if outbox.send(drawn).is_err() {
            break;
        }

        repaint.request_repaint();
    }
}
