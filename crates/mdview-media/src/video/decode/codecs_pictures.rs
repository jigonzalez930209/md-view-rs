//! Converting each decoder's output into [`Picture`] planes.

use super::*;

/// The NAL length size and parameter set NAL units of an `hvcC` record.
pub(super) fn hvcc_nals(record: &[u8]) -> Option<(u8, Vec<&[u8]>)> {
    let length_size = (record.get(21)? & 3) + 1;
    let arrays = *record.get(22)?;
    let mut position = 23;
    let mut nals = Vec::new();
    for _ in 0..arrays {
        let count = u16::from_be_bytes([*record.get(position + 1)?, *record.get(position + 2)?]);
        position += 3;
        for _ in 0..count {
            let length = usize::from(u16::from_be_bytes([*record.get(position)?, *record.get(position + 1)?]));
            nals.push(record.get(position + 2..position + 2 + length)?);
            position += 2 + length;
        }
    }
    Some((length_size, nals))
}

/// Planes from tight 8-bit sample buffers.
pub(super) fn tight(width: u32, height: u32, chroma_shift: (u32, u32), planes: [Vec<u8>; 3]) -> Picture {
    let chroma_width = width.div_ceil(1 << chroma_shift.0) as usize;
    let [y, u, v] = planes;
    Picture {
        width,
        height,
        planes: [
            Plane {
                data: PlaneData::Bytes(y),
                stride: width as usize,
            },
            Plane {
                data: PlaneData::Bytes(u),
                stride: chroma_width,
            },
            Plane {
                data: PlaneData::Bytes(v),
                stride: chroma_width,
            },
        ],
        chroma_shift,
        bit_depth: 8,
        full_range: false,
        pts: 0.0,
    }
}

/// Microseconds, as the time-carrying decoders are given them, to seconds.
pub(super) fn seconds(micros: i64) -> f64 {
    micros as f64 / 1e6
}

pub(super) fn timed(mut picture: Picture, micros: i64) -> Picture {
    picture.pts = seconds(micros);
    picture
}

pub(super) fn from_h264(frame: rust_h264::decoder::Frame) -> Option<Picture> {
    let wide = frame.bytes_per_sample();
    let chroma_height = frame.chroma_height().max(1) as usize;
    let chroma_stride = frame.u.len() / chroma_height;
    let chroma_shift = match frame.chroma_format {
        rust_h264::decoder::ChromaFormat::Yuv422 => (1, 0),
        _ => (1, 1),
    };
    let mut picture = tight(frame.width, frame.height, chroma_shift, [frame.y, frame.u, frame.v]);
    picture.planes[0].stride = frame.width as usize * wide;
    picture.planes[1].stride = chroma_stride;
    picture.planes[2].stride = chroma_stride;
    picture.bit_depth = frame.bit_depth;
    Some(picture)
}

pub(super) fn from_h265(frame: rust_h265::Frame) -> Option<Picture> {
    let chroma_shift = match frame.chroma_format_idc {
        1 => (1, 1),
        2 => (1, 0),
        3 => (0, 0),
        _ => return None,
    };
    let (width, height, bit_depth) = (frame.width, frame.height, frame.bit_depth);
    let chroma_width = width.div_ceil(1 << chroma_shift.0) as usize;
    let to_plane = |data: rust_h265::PixelData, stride: usize| Plane {
        data: match data {
            rust_h265::PixelData::U8(samples) => PlaneData::Bytes(samples),
            rust_h265::PixelData::U16(samples) => PlaneData::Words(samples),
        },
        stride,
    };
    Some(Picture {
        width,
        height,
        planes: [
            to_plane(frame.y, width as usize),
            to_plane(frame.u, chroma_width),
            to_plane(frame.v, chroma_width),
        ],
        chroma_shift,
        bit_depth,
        full_range: false,
        pts: 0.0,
    })
}

pub(super) fn from_av1(picture: filmcraft_av1::Picture) -> Option<Picture> {
    let chroma_shift = (u32::from(picture.subsampling_x), u32::from(picture.subsampling_y));
    let wide = picture.bit_depth > 8;
    let plane = |index: usize| -> Plane {
        let width = picture.plane_width(index) as usize;
        let samples = &picture.planes[index];
        if index > 0 && picture.mono_chrome {
            // No chroma: mid-grey at the subsampled size.
            let height = picture.plane_height(index) as usize;
            let middle = 1u16 << (picture.bit_depth - 1);
            return Plane {
                data: if wide {
                    PlaneData::Words(vec![middle; width * height])
                } else {
                    PlaneData::Bytes(vec![middle as u8; width * height])
                },
                stride: width,
            };
        }
        Plane {
            data: if wide {
                PlaneData::Words(samples.to_vec())
            } else {
                PlaneData::Bytes(samples.iter().map(|&v| v as u8).collect())
            },
            stride: width,
        }
    };
    Some(Picture {
        width: picture.width,
        height: picture.height,
        planes: [plane(0), plane(1), plane(2)],
        chroma_shift,
        bit_depth: picture.bit_depth,
        full_range: picture.full_range,
        pts: seconds(picture.pts),
    })
}

pub(super) fn from_vp8(picture: filmcraft_vp8::Picture) -> Picture {
    let pts = picture.pts;
    timed(
        tight(picture.width, picture.height, (1, 1), [picture.y, picture.u, picture.v]),
        pts,
    )
}

pub(super) fn from_mpeg12(picture: filmcraft_mpeg2v::Picture) -> Option<Picture> {
    let chroma_shift = match picture.chroma {
        filmcraft_mpeg2v::ChromaFormat::Yuv420 => (1, 1),
        filmcraft_mpeg2v::ChromaFormat::Yuv422 => (1, 0),
        filmcraft_mpeg2v::ChromaFormat::Yuv444 => (0, 0),
    };
    let pts = picture.pts;
    Some(timed(
        tight(
            picture.width,
            picture.height,
            chroma_shift,
            [picture.y, picture.cb, picture.cr],
        ),
        pts,
    ))
}

/// The shown size of MPEG-4 pictures: the VOL's, or the coded one for H.263.
pub(super) fn display_size(decoder: &oxideav_mpeg4video::decoder::Mpeg4VideoDecoder) -> Option<(u32, u32)> {
    decoder.vol().map(|vol| (u32::from(vol.width), u32::from(vol.height)))
}

pub(super) fn from_mpeg4(
    frame: &oxideav_mpeg4video::framestore::DecodedFrame,
    size: Option<(u32, u32)>,
) -> Option<Picture> {
    let stride = frame.width();
    let (width, height) = size.unwrap_or((stride as u32, frame.height() as u32));
    let mut picture = tight(
        width.min(stride as u32),
        height.min(frame.height() as u32),
        (1, 1),
        [
            frame.luma_samples().to_vec(),
            frame.cb_samples().to_vec(),
            frame.cr_samples().to_vec(),
        ],
    );
    picture.planes[0].stride = stride;
    picture.planes[1].stride = stride / 2;
    picture.planes[2].stride = stride / 2;
    picture.pts = seconds(frame.pts().unwrap_or_default());
    Some(picture)
}

pub(super) fn from_jpeg(data: &[u8]) -> Option<Picture> {
    use zune_core::bytestream::ZCursor;
    use zune_core::colorspace::ColorSpace;
    use zune_core::options::DecoderOptions;
    let options = DecoderOptions::default().jpeg_set_out_colorspace(ColorSpace::YCbCr);
    let mut decoder = zune_jpeg::JpegDecoder::new_with_options(ZCursor::new(data), options);
    let pixels = decoder
        .decode()
        .map_err(|error| log::debug!("Motion JPEG frame: {error:?}"))
        .ok()?;
    let info = decoder.info()?;
    let (width, height) = (u32::from(info.width), u32::from(info.height));
    let count = (width * height) as usize;
    let channels = pixels.len() / count.max(1);
    let mut planes = [Vec::with_capacity(count), vec![128; count], vec![128; count]];
    if channels >= 3 {
        planes[1].clear();
        planes[2].clear();
        for pixel in pixels.chunks_exact(channels) {
            planes[0].push(pixel[0]);
            planes[1].push(pixel[1]);
            planes[2].push(pixel[2]);
        }
    } else {
        planes[0] = pixels.iter().step_by(channels.max(1)).copied().collect();
    }
    let mut picture = tight(width, height, (0, 0), planes);
    picture.full_range = true;
    Some(picture)
}

pub(super) fn drain_vp9(decoder: &mut oximedia_codec::vp9::Vp9Decoder) -> Vec<Option<Picture>> {
    use oximedia_core::PixelFormat;
    let mut pictures = Vec::new();
    while let Ok(Some(frame)) = decoder.receive_frame() {
        let (chroma_shift, bit_depth) = match frame.format {
            PixelFormat::Yuv420p => ((1, 1), 8),
            PixelFormat::Yuv422p => ((1, 0), 8),
            PixelFormat::Yuv444p => ((0, 0), 8),
            PixelFormat::Yuv420p10le => ((1, 1), 10),
            _ => {
                pictures.push(None);
                continue;
            }
        };
        let mut planes = frame.planes.into_iter().map(|plane| Plane {
            data: PlaneData::Bytes(plane.data),
            stride: plane.stride,
        });
        let (Some(y), Some(u), Some(v)) = (planes.next(), planes.next(), planes.next()) else {
            pictures.push(None);
            continue;
        };
        pictures.push(Some(Picture {
            width: frame.width,
            height: frame.height,
            planes: [y, u, v],
            chroma_shift,
            bit_depth,
            full_range: false,
            pts: 0.0,
        }));
    }
    pictures
}
