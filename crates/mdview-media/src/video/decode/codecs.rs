//! One adapter per video codec: setup from the container's codec record, packets in, and
//! pictures converted to [`Picture`] planes.

use oximedia_codec::traits::{DecoderConfig, VideoDecoder as _};

use super::{Picture, Plane, PlaneData, threads};
use crate::MediaError;
use crate::video::track::Codec;

pub(super) enum Inner {
    H264 {
        decoder: Box<rust_h264::threading::ThreadedDecoder>,
        /// Bytes of each NAL unit's length prefix, or 0 for start codes (Annex B).
        length_size: usize,
    },
    Hevc {
        decoder: Box<rust_h265::Decoder>,
        length_size: u8,
    },
    Av1(Box<filmcraft_av1::Decoder>),
    Vp8(Box<filmcraft_vp8::Decoder>),
    Vp9(Box<oximedia_codec::vp9::Vp9Decoder>),
    Mpeg12(Box<filmcraft_mpeg2v::Decoder>),
    /// MPEG-4 Part 2, and H.263 (its short-header subset).
    Mpeg4(Box<oxideav_mpeg4video::decoder::Mpeg4VideoDecoder>),
    Mjpeg,
}

fn setup_error(codec: &str) -> impl Fn(String) -> MediaError + '_ {
    move |error| MediaError::Decode(format!("{codec} setup: {error}"))
}

impl Inner {
    /// The decoder for `codec`, and bytes to put in front of its first packet.
    pub(super) fn new(codec: &Codec) -> Result<(Self, Vec<u8>), MediaError> {
        let inner = match codec {
            Codec::H264(config) => {
                let mut decoder = rust_h264::threading::ThreadedDecoder::new(threads());
                let mut length_size = 0;
                if !config.is_empty() {
                    let record = rust_h264::nal::parse_avcc_config(config)
                        .map_err(|error| setup_error("H.264")(error.to_owned()))?;
                    for nal in record.sps_nals.iter().chain(&record.pps_nals) {
                        decoder
                            .decode_nal(nal)
                            .map_err(|error| setup_error("H.264")(format!("{error:?}")))?;
                    }
                    length_size = record.length_size;
                }
                Self::H264 {
                    decoder: Box::new(decoder),
                    length_size,
                }
            }
            Codec::Hevc(config) => {
                let mut decoder = rust_h265::Decoder::new().with_display_order().with_threads(threads());
                let mut length_size = 0;
                if !config.is_empty() {
                    let (size, nals) = hvcc_nals(config).ok_or_else(|| setup_error("HEVC")("bad hvcC".to_owned()))?;
                    for nal in nals.iter().filter_map(|nal| rust_h265::parse_nal(nal)) {
                        decoder
                            .decode_nal(&nal)
                            .map_err(|error| setup_error("HEVC")(format!("{error:?}")))?;
                    }
                    length_size = size;
                }
                Self::Hevc {
                    decoder: Box::new(decoder),
                    length_size,
                }
            }
            Codec::Av1(config) => {
                let decoder = filmcraft_av1::Decoder::with_threads(threads());
                return Ok((Self::Av1(Box::new(decoder)), config.clone()));
            }
            Codec::Vp8 => Self::Vp8(Box::new(filmcraft_vp8::Decoder::new())),
            Codec::Vp9 => {
                let config = DecoderConfig {
                    codec: oximedia_core::CodecId::Vp9,
                    threads: 0,
                    ..DecoderConfig::default()
                };
                let decoder = oximedia_codec::vp9::Vp9Decoder::new(config)
                    .map_err(|error| setup_error("VP9")(error.to_string()))?;
                Self::Vp9(Box::new(decoder))
            }
            Codec::Mpeg12(header) => {
                let mut decoder = filmcraft_mpeg2v::Decoder::new();
                decoder.set_threads(true);
                return Ok((Self::Mpeg12(Box::new(decoder)), header.clone()));
            }
            Codec::Mpeg4(config) => {
                let decoder = oxideav_mpeg4video::decoder::Mpeg4VideoDecoder::new();
                return Ok((Self::Mpeg4(Box::new(decoder)), config.clone()));
            }
            Codec::H263 => Self::Mpeg4(Box::new(oxideav_mpeg4video::decoder::Mpeg4VideoDecoder::new())),
            Codec::Mjpeg => Self::Mjpeg,
            other => return Err(MediaError::Decode(super::unsupported(other))),
        };
        Ok((inner, Vec::new()))
    }

    /// Whether the pictures carry the time of the packet they came in (see
    /// [`Timing`](super::Timing)).
    pub(super) fn carries_time(&self) -> bool {
        matches!(
            self,
            Self::Av1(_) | Self::Vp8(_) | Self::Mpeg12(_) | Self::Mpeg4(_) | Self::Mjpeg
        )
    }

    /// Whether the decoder holds back exactly one reference picture for reordering (see
    /// [`Timing::Sequential`](super::Timing::Sequential)).
    pub(super) fn holds_one_anchor(&self) -> bool {
        matches!(self, Self::Mpeg12(_) | Self::Mpeg4(_))
    }

    /// Whether `data` carries at least one VCL slice NAL (so it can yield a picture).
    pub(super) fn has_picture_nal(&self, data: &[u8]) -> bool {
        match self {
            Self::H264 { length_size, .. } => {
                use rust_h264::nal::NalUnitType;
                let nals = if *length_size == 0 {
                    rust_h264::nal::parse_annex_b(data)
                } else {
                    rust_h264::nal::parse_avcc(data, *length_size)
                };
                nals.iter().any(|nal| {
                    matches!(
                        nal.nal_unit_type,
                        NalUnitType::Slice
                            | NalUnitType::SliceDataA
                            | NalUnitType::SliceDataB
                            | NalUnitType::SliceDataC
                            | NalUnitType::SliceIdr
                    )
                })
            }
            Self::Hevc { length_size, .. } => {
                let nals = if *length_size == 0 {
                    rust_h265::parse_annex_b(data)
                } else {
                    rust_h265::parse_hvcc(data, *length_size)
                };
                nals.iter().any(|nal| nal.nal_unit_type.is_vcl())
            }
            _ => true,
        }
    }

    /// Decode one packet; `None` stands for a picture that cannot be shown (a hidden frame,
    /// or a format the converter does not handle).
    pub(super) fn decode(&mut self, data: &[u8], pts: f64) -> Vec<Option<Picture>> {
        let micros = (pts * 1e6) as i64;
        match self {
            Self::H264 { decoder, length_size } => {
                let nals = if *length_size == 0 {
                    rust_h264::nal::parse_annex_b(data)
                } else {
                    rust_h264::nal::parse_avcc(data, *length_size)
                };
                let mut frames = Vec::new();
                for nal in nals {
                    match decoder.decode_nal(&nal) {
                        Ok(out) => frames.extend(out),
                        Err(error) => log::debug!("H.264 packet at {pts:.3}: {error:?}"),
                    }
                }
                frames.into_iter().map(from_h264).collect()
            }
            Self::Hevc { decoder, length_size } => {
                let nals = if *length_size == 0 {
                    rust_h265::parse_annex_b(data)
                } else {
                    rust_h265::parse_hvcc(data, *length_size)
                };
                for nal in nals {
                    if let Err(error) = decoder.decode_nal(&nal) {
                        log::debug!("HEVC packet at {pts:.3}: {error:?}");
                    }
                }
                std::iter::from_fn(|| decoder.next_output()).map(from_h265).collect()
            }
            Self::Av1(decoder) => match decoder.decode_pts(data, micros) {
                Ok(pictures) => pictures.into_iter().map(from_av1).collect(),
                Err(error) => {
                    log::debug!("AV1 packet at {pts:.3}: {error}");
                    Vec::new()
                }
            },
            Self::Vp8(decoder) => match decoder.decode(data, micros) {
                Ok(picture) => vec![picture.map(from_vp8)],
                Err(error) => {
                    log::debug!("VP8 packet at {pts:.3}: {error}");
                    vec![None]
                }
            },
            Self::Vp9(decoder) => {
                if let Err(error) = decoder.send_packet(data, 0) {
                    log::debug!("VP9 packet at {pts:.3}: {error}");
                }
                drain_vp9(decoder)
            }
            Self::Mpeg12(decoder) => match decoder.decode(data, micros) {
                Ok(pictures) => pictures.into_iter().map(from_mpeg12).collect(),
                Err(error) => {
                    log::debug!("MPEG video packet at {pts:.3}: {error}");
                    Vec::new()
                }
            },
            Self::Mpeg4(decoder) => match decoder.decode_with_pts(data, Some(micros)) {
                Ok(frames) => {
                    let size = display_size(decoder);
                    frames.iter().map(|frame| from_mpeg4(frame, size)).collect()
                }
                Err(error) => {
                    log::debug!("MPEG-4 packet at {pts:.3}: {error:?}");
                    Vec::new()
                }
            },
            Self::Mjpeg => vec![from_jpeg(data).map(|picture| timed(picture, micros))],
        }
    }

    /// The pictures still held for reordering, at the end of the stream.
    pub(super) fn flush(&mut self) -> Vec<Option<Picture>> {
        match self {
            Self::H264 { decoder, .. } => decoder.flush().into_iter().map(from_h264).collect(),
            Self::Hevc { decoder, .. } => std::iter::from_fn(|| decoder.flush()).map(from_h265).collect(),
            Self::Av1(decoder) => decoder.flush().into_iter().map(from_av1).collect(),
            Self::Vp9(decoder) => {
                let _ = decoder.flush();
                drain_vp9(decoder)
            }
            Self::Mpeg12(decoder) => decoder.flush().into_iter().map(from_mpeg12).collect(),
            Self::Mpeg4(decoder) => {
                let size = display_size(decoder);
                decoder.flush().iter().map(|frame| from_mpeg4(frame, size)).collect()
            }
            Self::Vp8(_) | Self::Mjpeg => Vec::new(),
        }
    }
}

#[path = "codecs_pictures.rs"]
mod pictures;
use pictures::*;

#[cfg(test)]
#[path = "codecs_tests.rs"]
mod tests;
