use super::*;

#[test]
fn hvcc_records_give_their_parameter_sets() {
    let mut record = vec![0u8; 21];
    record.extend([0xFF, 2]); // four-byte lengths, two arrays
    record.extend([0x20, 0, 1, 0, 2, 0x40, 0x01]); // VPS array: one NAL of two bytes
    record.extend([0x21, 0, 1, 0, 1, 0x42]); // SPS array: one NAL of one byte
    let (length_size, nals) = hvcc_nals(&record).expect("parsed");
    assert_eq!(length_size, 4);
    assert_eq!(nals, vec![&[0x40, 0x01][..], &[0x42][..]]);
    assert!(hvcc_nals(&record[..25]).is_none(), "truncated");
}

#[test]
fn non_vcl_packets_report_no_picture_nal() {
    let (h264, _) = Inner::new(&Codec::H264(Vec::new())).expect("h264");
    assert!(!h264.has_picture_nal(&[0, 0, 0, 1, 0x09, 0xF0])); // AUD
    assert!(h264.has_picture_nal(&[0, 0, 0, 1, 0x65, 0x88])); // IDR slice

    let (hevc, _) = Inner::new(&Codec::Hevc(Vec::new())).expect("hevc");
    assert!(!hevc.has_picture_nal(&[0, 0, 0, 1, 0x4E, 0x01, 0x00])); // PREFIX_SEI (39 << 1)
    assert!(hevc.has_picture_nal(&[0, 0, 0, 1, 0x26, 0x01, 0x00])); // IDR_W_RADL (19 << 1)
}
