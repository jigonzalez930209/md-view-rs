//! The decode-ahead thread of the video worker.

use super::*;

pub(super) fn drain_prefetched(rx: &Receiver<Prefetched>) {
    while rx.try_recv().is_ok() {}
}

pub(super) fn decoder_loop(
    reader: &mut VideoReader,
    path: &Path,
    interval: f64,
    active_gen: &AtomicU64,
    cmds: &Receiver<DecodeCmd>,
    tx: &SyncSender<Prefetched>,
) {
    let mut playing: Option<(u64, (u32, u32), f64)> = None;
    loop {
        let cmd = if playing.is_some() {
            match cmds.try_recv() {
                Ok(cmd) => Some(cmd),
                Err(TryRecvError::Empty) => None,
                Err(TryRecvError::Disconnected) => return,
            }
        } else {
            match cmds.recv() {
                Ok(cmd) => Some(cmd),
                Err(_) => return,
            }
        };
        if let Some(first) = cmd {
            let latest = drain_latest_cmd(first, cmds);
            match latest {
                DecodeCmd::Shutdown => return,
                DecodeCmd::Pause => {
                    playing = None;
                }
                DecodeCmd::Still { at, size, generation } => {
                    playing = None;
                    if active_gen.load(Ordering::SeqCst) != generation {
                        continue;
                    }
                    match start_at(reader, path, at, size, &SEEK_FALLBACKS, None) {
                        Some(frame) => {
                            if tx.send(to_prefetched(frame, generation)).is_err() {
                                return;
                            }
                        }
                        None => {
                            log::warn!("video still at {at:.3}: no frame could be decoded");
                            if tx.send(Prefetched::Ended { generation }).is_err() {
                                return;
                            }
                        }
                    }
                }
                DecodeCmd::Play { from, size, generation } => {
                    playing = None;
                    if active_gen.load(Ordering::SeqCst) != generation {
                        continue;
                    }
                    let Some(frame) = start_at(reader, path, from, size, &SEEK_FALLBACKS, None) else {
                        log::warn!("video play from {from:.3}: no frame could be decoded");
                        if tx.send(Prefetched::Ended { generation }).is_err() {
                            return;
                        }
                        continue;
                    };
                    let last_at = frame.at;
                    if tx.send(to_prefetched(frame, generation)).is_err() {
                        return;
                    }
                    playing = Some((generation, size, last_at));
                }
            }
            continue;
        }

        let Some((generation, size, mut last_at)) = playing else {
            continue;
        };
        if active_gen.load(Ordering::SeqCst) != generation {
            playing = None;
            continue;
        }
        let frame = match reader.next_frame(size) {
            Ok(Some(frame)) => {
                last_at = frame.at;
                frame
            }
            Ok(None) => {
                playing = None;
                if tx.send(Prefetched::Ended { generation }).is_err() {
                    return;
                }
                continue;
            }
            Err(error) => {
                log::warn!("video decode at {last_at:.3}: {error}; recovering");
                let target = last_at + interval;
                let Some(frame) = start_at(reader, path, target, size, &RECOVERY_FALLBACKS, Some(last_at)) else {
                    log::warn!("video decode at {last_at:.3}: recovery failed");
                    playing = None;
                    if tx.send(Prefetched::Ended { generation }).is_err() {
                        return;
                    }
                    continue;
                };
                last_at = frame.at;
                frame
            }
        };
        if active_gen.load(Ordering::SeqCst) != generation {
            playing = None;
            continue;
        }
        playing = Some((generation, size, last_at));
        if tx.send(to_prefetched(frame, generation)).is_err() {
            return;
        }
    }
}

pub(super) fn drain_latest_cmd(mut latest: DecodeCmd, cmds: &Receiver<DecodeCmd>) -> DecodeCmd {
    while let Ok(next) = cmds.try_recv() {
        if matches!(latest, DecodeCmd::Shutdown) {
            return DecodeCmd::Shutdown;
        }
        latest = next;
    }
    latest
}

pub(super) fn to_prefetched(frame: VideoFrame, generation: u64) -> Prefetched {
    let image = egui::ColorImage::from_rgba_unmultiplied([frame.width as usize, frame.height as usize], &frame.rgba);
    Prefetched::Frame {
        generation,
        at: frame.at,
        image,
    }
}
