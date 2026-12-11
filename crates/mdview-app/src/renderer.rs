//! Opens the window with the renderer the machine can run.
//!
//! MD View draws with OpenGL (`glow`). Windows machines without a working OpenGL 2 driver
//! (virtual machines, remote desktops, missing GPU drivers) only offer OpenGL 1.1, so there a
//! failed start is retried with `wgpu` on Direct3D 12, which Windows can run in software.
//! The Windows 7 build has no Direct3D 12 and leaves the fallback out.

use std::sync::{Arc, Mutex};

use crisol::eframe::{self, NativeOptions, Renderer};

use crate::app::MdViewApp;
use crate::cli::CliAction;
use crate::single_instance::Primary;

/// What the application needs once a window exists. It is taken by whichever attempt gets
/// that far; a renderer that fails to start never reaches it.
pub(crate) struct Launch {
    pub(crate) action: CliAction,
    pub(crate) primary: Option<Primary>,
    pub(crate) wake: Arc<Mutex<Option<crisol::egui::Context>>>,
}

/// Run the application, falling back to another renderer where the platform has one.
pub(crate) fn run(options: impl Fn() -> NativeOptions, launch: Launch) -> eframe::Result {
    let slot = Arc::new(Mutex::new(Some(launch)));
    let first = attempt(options(), Renderer::Glow, &slot);
    #[cfg(all(windows, not(target_vendor = "win7")))]
    if let Err(error) = &first
        && slot.lock().is_ok_and(|launch| launch.is_some())
    {
        log::warn!("OpenGL is unavailable ({error}); retrying with Direct3D (wgpu)");
        return attempt(options(), Renderer::Wgpu, &slot);
    }
    first
}

fn attempt(mut options: NativeOptions, renderer: Renderer, slot: &Arc<Mutex<Option<Launch>>>) -> eframe::Result {
    options.renderer = renderer;
    let slot = slot.clone();
    eframe::run_native(
        "MD View",
        options,
        Box::new(move |cc| {
            let launch = slot
                .lock()
                .ok()
                .and_then(|mut launch| launch.take())
                .ok_or("the application was already started")?;
            log::info!("renderer={renderer}");
            Ok(Box::new(MdViewApp::new(cc, launch.action, launch.primary, launch.wake)))
        }),
    )
}
