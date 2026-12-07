//! Background work for the image view: opening the source, building the raster
//! pyramid, and rendering SVG tiles on a small pool of threads.

use std::collections::HashSet;
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Condvar, Mutex};
use std::thread;

use crisol::egui;
use mdview_media::{MediaRequest, Raster, SvgDocument, ZoomSource};

/// The longest side of the SVG base layer: a quick placeholder under the tiles (a
/// 2048 px base took 320 ms on a dense chart and delayed the first view).
pub(super) const BASE_SIDE: u32 = 512;
/// The smallest pyramid level of a raster image.
const MIP_FLOOR: u32 = 128;

/// One SVG tile: a device scale (as `f32` bits) and the tile's pixel rectangle in the
/// image scaled to that device scale.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(super) struct TileKey {
    pub scale_bits: u32,
    pub x: u32,
    pub y: u32,
    pub width: u32,
    pub height: u32,
}

impl TileKey {
    pub(super) fn scale(self) -> f32 {
        f32::from_bits(self.scale_bits)
    }
}

/// A finished background job.
pub(super) enum Done {
    /// The source opened: an SVG (its base layer follows), or a raster pyramid.
    Vector(Arc<SvgDocument>),
    /// The SVG's low-resolution base layer.
    Base(Raster),
    Raster(Vec<Raster>),
    Animated,
    Failed(String),
    Tile(TileKey, Raster),
}

/// Open a source on a new thread; the result arrives on the returned channel, which
/// later also carries tiles.
pub(super) fn open(request: MediaRequest, max_side: u32, ctx: egui::Context) -> (Receiver<Done>, Sender<Done>) {
    let (sender, receiver) = mpsc::channel();
    let thread_sender = sender.clone();
    let spawned = thread::Builder::new()
        .name("mdview-image-open".to_owned())
        .spawn(move || {
            let started = std::time::Instant::now();
            let opened = mdview_media::open_zoomable(&request, max_side);
            log::info!(
                "image view open elapsed_ms={:.1}",
                started.elapsed().as_secs_f64() * 1000.0
            );
            let done = match opened {
                Ok(ZoomSource::Vector(document)) => {
                    // The document goes out first so tiles start while the base renders.
                    let _ = thread_sender.send(Done::Vector(document.clone()));
                    ctx.request_repaint();
                    let base_started = std::time::Instant::now();
                    let base = document.render_fit(BASE_SIDE.min(max_side));
                    log::info!(
                        "image view base elapsed_ms={:.1}",
                        base_started.elapsed().as_secs_f64() * 1000.0
                    );
                    match base {
                        Ok(base) => Done::Base(base),
                        Err(error) => Done::Failed(error.to_string()),
                    }
                }
                Ok(ZoomSource::Raster(raster)) => Done::Raster(pyramid(raster)),
                Ok(ZoomSource::Animated) => Done::Animated,
                Err(error) => Done::Failed(error.to_string()),
            };
            let _ = thread_sender.send(done);
            ctx.request_repaint();
        });
    if let Err(error) = spawned {
        let _ = sender.send(Done::Failed(error.to_string()));
    }
    (receiver, sender)
}

/// Halve a raster with a 2x2 box filter until its longest side reaches `MIP_FLOOR`.
/// Level 0 is the full image; drawing a reduced image from the level just larger than
/// the screen size avoids the aliasing of sampling a large texture sparsely.
pub(super) fn pyramid(full: Raster) -> Vec<Raster> {
    let mut levels = vec![full];
    while let Some(last) = levels.last()
        && last.width.max(last.height) > MIP_FLOOR
        && last.width >= 2
        && last.height >= 2
    {
        let next = halve(last);
        levels.push(next);
    }
    levels
}

fn halve(source: &Raster) -> Raster {
    let width = (source.width / 2).max(1);
    let height = (source.height / 2).max(1);
    let stride = source.width as usize * 4;
    let mut rgba = vec![0u8; width as usize * height as usize * 4];
    for y in 0..height as usize {
        for x in 0..width as usize {
            // Average in premultiplied form so transparent pixels do not darken edges.
            let mut color = [0u32; 3];
            let mut coverage = 0u32;
            for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                let offset = (y * 2 + dy) * stride + (x * 2 + dx) * 4;
                let alpha = u32::from(source.rgba[offset + 3]);
                for (sum, value) in color.iter_mut().zip(&source.rgba[offset..offset + 3]) {
                    *sum += u32::from(*value) * alpha;
                }
                coverage += alpha;
            }
            let out = (y * width as usize + x) * 4;
            for (target, sum) in rgba[out..out + 3].iter_mut().zip(color) {
                *target = sum.checked_div(coverage).unwrap_or(0).min(255) as u8;
            }
            rgba[out + 3] = (coverage / 4) as u8;
        }
    }
    Raster { width, height, rgba }
}

/// Tiles wanted by the view, newest wish first, shared with the render threads.
#[derive(Default)]
struct Queue {
    wanted: Vec<TileKey>,
    /// Tiles taken by a thread and not yet received by the view: rendering, or sent and
    /// still in the channel. Without the second part, the view asks again for a tile
    /// whose result it has not read yet and it renders twice.
    in_flight: HashSet<TileKey>,
    closed: bool,
}

/// A pool of threads rendering SVG tiles.
pub(super) struct TilePool {
    shared: Arc<(Mutex<Queue>, Condvar)>,
}

impl TilePool {
    pub(super) fn new(document: Arc<SvgDocument>, sender: Sender<Done>, ctx: egui::Context) -> Self {
        let shared = Arc::new((Mutex::new(Queue::default()), Condvar::new()));
        let threads = thread::available_parallelism().map_or(2, |count| count.get().saturating_sub(1).clamp(2, 8));
        for index in 0..threads {
            let shared = shared.clone();
            let document = document.clone();
            let sender = sender.clone();
            let ctx = ctx.clone();
            let _ = thread::Builder::new()
                .name(format!("mdview-svg-tile-{index}"))
                .spawn(move || render_loop(&shared, &document, &sender, &ctx));
        }
        Self { shared }
    }

    /// Replace the wanted list (most important first). Tiles no longer wanted are dropped
    /// from the queue, so a fast zoom does not render levels nobody will see.
    /// The view received `key`: it may be asked for again once evicted.
    pub(super) fn delivered(&self, key: &TileKey) {
        if let Ok(mut queue) = self.shared.0.lock() {
            queue.in_flight.remove(key);
        }
    }

    pub(super) fn want(&self, tiles: Vec<TileKey>) {
        let (lock, wake) = &*self.shared;
        if let Ok(mut queue) = lock.lock() {
            queue.wanted = tiles;
            wake.notify_all();
        }
    }
}

impl Drop for TilePool {
    fn drop(&mut self) {
        let (lock, wake) = &*self.shared;
        if let Ok(mut queue) = lock.lock() {
            queue.closed = true;
            queue.wanted.clear();
        }
        wake.notify_all();
    }
}

fn render_loop(shared: &(Mutex<Queue>, Condvar), document: &SvgDocument, sender: &Sender<Done>, ctx: &egui::Context) {
    let (lock, wake) = shared;
    loop {
        let key = {
            let Ok(mut queue) = lock.lock() else { return };
            loop {
                if queue.closed {
                    return;
                }
                if let Some(position) = queue.wanted.iter().position(|key| !queue.in_flight.contains(key)) {
                    let key = queue.wanted.remove(position);
                    queue.in_flight.insert(key);
                    break key;
                }
                queue = match wake.wait(queue) {
                    Ok(queue) => queue,
                    Err(_) => return,
                };
            }
        };
        let started = std::time::Instant::now();
        let result = render_tile(document, key);
        log::debug!(
            "image view tile x={} y={} {}x{} scale={} elapsed_ms={:.1}",
            key.x,
            key.y,
            key.width,
            key.height,
            key.scale(),
            started.elapsed().as_secs_f64() * 1000.0
        );
        if result.is_err()
            && let Ok(mut queue) = lock.lock()
        {
            queue.in_flight.remove(&key);
        }
        if let Ok(raster) = result {
            if sender.send(Done::Tile(key, raster)).is_err() {
                return;
            }
            ctx.request_repaint();
        }
    }
}

/// Tiles rendered since start, for benchmarks.
#[cfg(test)]
pub(super) static RENDERS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

/// Render one tile.
pub(super) fn render_tile(document: &SvgDocument, key: TileKey) -> Result<Raster, mdview_media::MediaError> {
    #[cfg(test)]
    RENDERS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let scale = key.scale();
    document.render_region(key.x as f32 / scale, key.y as f32 / scale, scale, key.width, key.height)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_pyramid_halves_to_the_floor_and_keeps_transparent_edges_bright() {
        let mut rgba = Vec::new();
        for index in 0..(600 * 300) {
            // Alternate opaque white and fully transparent black pixels.
            rgba.extend_from_slice(if index % 2 == 0 {
                &[255, 255, 255, 255]
            } else {
                &[0, 0, 0, 0]
            });
        }
        let levels = pyramid(Raster {
            width: 600,
            height: 300,
            rgba,
        });
        let sides: Vec<_> = levels.iter().map(|level| (level.width, level.height)).collect();
        assert_eq!(sides, [(600, 300), (300, 150), (150, 75), (75, 37)]);
        // Half-covered white stays white at half alpha, not grey.
        assert_eq!(&levels[1].rgba[0..4], &[255, 255, 255, 127]);
    }
}
