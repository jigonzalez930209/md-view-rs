//! The video worker thread: decoupled decode-ahead prefetch, frame timing, and soundtrack.
//!
//! A persistent decoder thread owns [`VideoReader`] and decodes frames ahead into a bounded
//! channel (constructing [`egui::ColorImage`] off the UI thread), while the presenter thread
//! paces presentation against the audio clock and reacts immediately to seek/pause orders.
//!
//! A seek or decode error does not end playback: the decoder retries around the target (or
//! strictly forward during mid-playback recovery), reopening the file when the reader's state
//! is unusable, and resumes from the last frame it showed. Only a real end of stream or an
//! unreadable file stops it.

use crisol::egui;
use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender, SyncSender, TryRecvError};
use std::time::{Duration, Instant};

use mdview_media::{VideoFrame, VideoInfo, VideoReader};

use super::video_audio::AudioPlayer;

#[path = "video_worker_decoder.rs"]
mod worker_decoder;
use worker_decoder::*;

pub(super) enum Order {
    Play {
        from: f64,
        width: u32,
        audio: bool,
        generation: u64,
    },
    Pause,
    Still {
        at: f64,
        width: u32,
        generation: u64,
    },
}

pub(super) enum Reply {
    Info(Result<VideoInfo, String>),
    Frame {
        generation: u64,
        at: f64,
        image: egui::ColorImage,
    },
    Ended {
        generation: u64,
    },
}

/// Frames decoded ahead of the presentation clock.
const PREFETCH_FRAMES: usize = 6;

/// Seek distances tried around a user seek target when the container or decoder rejects it.
const SEEK_FALLBACKS: [f64; 9] = [0.0, -1.0, 1.0, -3.0, 3.0, -7.0, 7.0, -15.0, 15.0];

/// Forward-only offsets tried when recovering from a mid-playback decode error.
const RECOVERY_FALLBACKS: [f64; 6] = [0.0, 1.0, 3.0, 7.0, 15.0, 30.0];

/// Maximum consecutive late frames dropped before forcing a frame out and re-anchoring.
const MAX_CONSECUTIVE_DROPS: u32 = 4;

enum DecodeCmd {
    Still {
        at: f64,
        size: (u32, u32),
        generation: u64,
    },
    Play {
        from: f64,
        size: (u32, u32),
        generation: u64,
    },
    Pause,
    Shutdown,
}

enum Prefetched {
    Frame {
        generation: u64,
        at: f64,
        image: egui::ColorImage,
    },
    Ended {
        generation: u64,
    },
}

/// Playback in progress: when the clock started, at which video time, and the sound.
struct Playing {
    started: Instant,
    from: f64,
    generation: u64,
    dropped: u32,
    _audio: Option<AudioPlayer>,
}

pub(super) fn worker(path: &Path, orders: &Receiver<Order>, replies: &Sender<Reply>, ctx: &egui::Context) {
    let send = |reply: Reply| {
        let sent = replies.send(reply).is_ok();
        ctx.request_repaint();
        sent
    };
    let (mut reader, info) = match VideoReader::open(path) {
        Ok(opened) => opened,
        Err(error) => {
            send(Reply::Info(Err(error.to_string())));
            return;
        }
    };
    if !send(Reply::Info(Ok(info.clone()))) {
        return;
    }
    let interval = 1.0 / info.fps.max(1.0);
    let active_gen = Arc::new(AtomicU64::new(0));
    let (cmd_tx, cmd_rx) = mpsc::channel::<DecodeCmd>();
    let (prefetched_tx, prefetched_rx) = mpsc::sync_channel::<Prefetched>(PREFETCH_FRAMES);

    let decoder_handle = {
        let path = path.to_path_buf();
        let active_gen = Arc::clone(&active_gen);
        std::thread::Builder::new()
            .name("mdview-video-dec".to_owned())
            .spawn(move || decoder_loop(&mut reader, &path, interval, &active_gen, &cmd_rx, &prefetched_tx))
            .ok()
    };

    let mut playing: Option<Playing> = None;
    let mut waiting: Option<Order> = None;
    let mut awaiting_start: Option<(u64, bool)> = None;

    'presenter: loop {
        let idle = playing.is_none() && awaiting_start.is_none();
        let order = match (waiting.take(), idle) {
            (Some(order), _) => Some(order),
            (None, false) => match orders.try_recv() {
                Ok(order) => Some(order),
                Err(TryRecvError::Empty) => None,
                Err(TryRecvError::Disconnected) => break 'presenter,
            },
            (None, true) => match orders.recv() {
                Ok(order) => Some(order),
                Err(_) => break 'presenter,
            },
        };
        if let Some(first) = order {
            let latest = drain_latest_order(first, orders);
            match latest {
                Order::Pause => {
                    playing = None;
                    awaiting_start = None;
                    let next = active_gen.fetch_add(1, Ordering::SeqCst) + 1;
                    let _ = next;
                    let _ = cmd_tx.send(DecodeCmd::Pause);
                    drain_prefetched(&prefetched_rx);
                }
                Order::Still { at, width, generation } => {
                    playing = None;
                    awaiting_start = None;
                    active_gen.store(generation, Ordering::SeqCst);
                    let size = mdview_media::decode_size(&info, width);
                    let _ = cmd_tx.send(DecodeCmd::Still { at, size, generation });
                    drain_prefetched(&prefetched_rx);
                    loop {
                        match prefetched_rx.recv_timeout(Duration::from_millis(10)) {
                            Ok(Prefetched::Frame {
                                generation: frame_gen,
                                at,
                                image,
                            }) if frame_gen == generation => {
                                if !send(Reply::Frame { generation, at, image }) {
                                    break 'presenter;
                                }
                                break;
                            }
                            Ok(Prefetched::Ended { generation: frame_gen }) if frame_gen == generation => {
                                break;
                            }
                            Ok(_) => {}
                            Err(RecvTimeoutError::Timeout) => match orders.try_recv() {
                                Ok(new_order) => {
                                    waiting = Some(new_order);
                                    continue 'presenter;
                                }
                                Err(TryRecvError::Empty) => {}
                                Err(TryRecvError::Disconnected) => break 'presenter,
                            },
                            Err(RecvTimeoutError::Disconnected) => break 'presenter,
                        }
                    }
                }
                Order::Play {
                    from,
                    width,
                    audio,
                    generation,
                } => {
                    playing = None;
                    active_gen.store(generation, Ordering::SeqCst);
                    let size = mdview_media::decode_size(&info, width);
                    let _ = cmd_tx.send(DecodeCmd::Play { from, size, generation });
                    drain_prefetched(&prefetched_rx);
                    awaiting_start = Some((generation, audio && info.has_audio));
                }
            }
            continue;
        }

        if let Some((generation, audio)) = awaiting_start {
            match prefetched_rx.recv_timeout(Duration::from_millis(10)) {
                Ok(Prefetched::Frame {
                    generation: frame_gen,
                    at,
                    image,
                }) if frame_gen == generation => {
                    awaiting_start = None;
                    let sound = audio.then(|| AudioPlayer::start(path, at)).flatten();
                    playing = Some(Playing {
                        started: Instant::now(),
                        from: at,
                        generation,
                        dropped: 0,
                        _audio: sound,
                    });
                    if !send(Reply::Frame { generation, at, image }) {
                        break 'presenter;
                    }
                }
                Ok(Prefetched::Ended { generation: frame_gen }) if frame_gen == generation => {
                    awaiting_start = None;
                    if !send(Reply::Ended { generation }) {
                        break 'presenter;
                    }
                }
                Ok(_) => {}
                Err(RecvTimeoutError::Timeout) => {}
                Err(RecvTimeoutError::Disconnected) => break 'presenter,
            }
            continue;
        }

        let Some(mut state) = playing.take() else {
            continue;
        };
        let (at, image) = match prefetched_rx.recv_timeout(Duration::from_millis(10)) {
            Ok(Prefetched::Frame {
                generation: frame_gen,
                at,
                image,
            }) if frame_gen == state.generation => (at, image),
            Ok(Prefetched::Ended { generation: frame_gen }) if frame_gen == state.generation => {
                if !send(Reply::Ended {
                    generation: state.generation,
                }) {
                    break 'presenter;
                }
                continue;
            }
            Ok(_) => {
                playing = Some(state);
                continue;
            }
            Err(RecvTimeoutError::Timeout) => {
                playing = Some(state);
                continue;
            }
            Err(RecvTimeoutError::Disconnected) => break 'presenter,
        };

        let due = state.started + Duration::from_secs_f64((at - state.from).max(0.0));
        let now = Instant::now();
        if let Some(wait) = due.checked_duration_since(now) {
            match orders.recv_timeout(wait) {
                // An order cancels this frame; it is handled on the next turn.
                Ok(order) => {
                    waiting = Some(order);
                    playing = Some(state);
                    continue;
                }
                Err(RecvTimeoutError::Timeout) => {}
                Err(RecvTimeoutError::Disconnected) => break 'presenter,
            }
        } else {
            let late = now.duration_since(due).as_secs_f64();
            if should_drop_late(late, interval, state.dropped) {
                state.dropped += 1;
                playing = Some(state);
                continue;
            }
            if late > 0.5 {
                state.started = now;
                state.from = at;
            }
        }
        state.dropped = 0;
        let generation = state.generation;
        playing = Some(state);
        if !send(Reply::Frame { generation, at, image }) {
            break 'presenter;
        }
    }

    active_gen.store(u64::MAX, Ordering::SeqCst);
    let _ = cmd_tx.send(DecodeCmd::Shutdown);
    drain_prefetched(&prefetched_rx);
    drop(prefetched_rx);
    if let Some(handle) = decoder_handle {
        let _ = handle.join();
    }
}

/// Collapse queued seek/play/pause orders so rapid scrubbing executes only the latest one.
fn drain_latest_order(mut latest: Order, orders: &Receiver<Order>) -> Order {
    while let Ok(next) = orders.try_recv() {
        latest = next;
    }
    latest
}

/// Whether a late frame should be dropped to catch up, capped at [`MAX_CONSECUTIVE_DROPS`]
/// so software decoding never stalls permanently.
fn should_drop_late(late: f64, interval: f64, dropped: u32) -> bool {
    late > 2.0 * interval && dropped < MAX_CONSECUTIVE_DROPS
}

/// The frame shown at or after `at`, retrying the seek around the target. When the reader
/// cannot recover, a fresh reader replaces it.
fn start_at(
    reader: &mut VideoReader,
    path: &Path,
    at: f64,
    size: (u32, u32),
    fallbacks: &[f64],
    min_at: Option<f64>,
) -> Option<VideoFrame> {
    if let Some(frame) = seek_and_decode(reader, at, size, fallbacks, min_at) {
        return Some(frame);
    }
    let mut fresh = match VideoReader::open(path) {
        Ok((fresh, _)) => fresh,
        Err(error) => {
            log::warn!("video reopen for {at:.3}: {error}");
            return None;
        }
    };
    if let Some(frame) = seek_and_decode(&mut fresh, at, size, fallbacks, min_at) {
        *reader = fresh;
        return Some(frame);
    }
    None
}

/// Try the target and then nearby key frames, logging each rejected attempt. Decoding
/// continues through a damaged packet: the next key frame is the recovery point.
fn seek_and_decode(
    reader: &mut VideoReader,
    at: f64,
    size: (u32, u32),
    fallbacks: &[f64],
    min_at: Option<f64>,
) -> Option<VideoFrame> {
    let mut error = None;
    for &offset in fallbacks {
        let target = (at + offset).max(0.0);
        match reader.seek(target).and_then(|()| reader.next_frame(size)) {
            Ok(Some(frame)) if min_at.is_some_and(|min| frame.at <= min) => {
                error = Some(format!("recovered frame {:.3} is not past {:.3}", frame.at, at));
            }
            Ok(Some(frame)) => {
                if offset != 0.0 {
                    log::warn!("video seek to {at:.3}: recovered at {:.3}", frame.at);
                }
                return Some(frame);
            }
            Ok(None) => error = Some(format!("no frame at {target:.3}")),
            Err(failure) => error = Some(failure.to_string()),
        }
    }
    if let Some(error) = error {
        log::warn!("video seek to {at:.3}: {error}");
    }
    None
}

#[cfg(test)]
#[path = "video_worker_tests.rs"]
mod tests;
