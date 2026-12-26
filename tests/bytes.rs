//! Packs read from memory.

use std::path::PathBuf;
use woopwoop::{Outcome, Pack, PackBuilder, Record};

fn pack_bytes() -> (PathBuf, Vec<u8>) {
    let path = std::env::temp_dir().join(format!("woopwoop-bytes-{}.pack", std::process::id()));
    let mut b = PackBuilder::new("test data");
    for (number, street, town, postcode, lat) in [
        ("4", "HIGH STREET", "WINDSOR", "3181", -37.855),
        ("9", "HIGH STREET", "KEW", "3101", -37.806),
        ("15", "MOUNT PLEASANT ROAD", "MALVERN", "3144", -37.864),
    ] {
        b.add(&Record {
            street: street.into(),
            number: number.into(),
            locality: town.into(),
            postcode: postcode.into(),
            region: "VIC".into(),
            lat,
            lon: 145.0,
        });
    }
    b.finish(&path).expect("build");
    let bytes = std::fs::read(&path).expect("read");
    (path, bytes)
}

#[test]
fn a_pack_in_memory_matches_one_on_disk() {
    let (path, bytes) = pack_bytes();
    let (disk, memory) = (
        Pack::open(&path).expect("open"),
        Pack::from_bytes(bytes.clone()).expect("from_bytes"),
    );
    std::fs::remove_file(&path).ok();
    assert_eq!(disk.len(), memory.len());
    assert_eq!(disk.source(), memory.source());
    assert!(matches!(
        memory.search("4 High St, Windsor"),
        Outcome::Found(_)
    ));
    for text in [
        "4 High St, Windsor VIC 3181",
        "9 High St",
        "15 Mt Plesant Rd, Malvern",
        "Kew",
        "PO Box 1, Kew",
        "1 Nowhere Rd, Sydney",
        "",
    ] {
        assert_eq!(disk.search(text), memory.search(text), "{text}");
    }

    // Damage is an error, wherever the bytes were cut and whatever the header claims.
    for len in 0..bytes.len() {
        assert!(Pack::from_bytes(bytes[..len].to_vec()).is_err(), "{len}");
    }
    for at in (12..12 + 11 * 16).step_by(8) {
        for huge in [u64::MAX, 1 << 32, bytes.len() as u64 + 1] {
            let mut bad = bytes.clone();
            bad[at..at + 8].copy_from_slice(&huge.to_le_bytes());
            assert!(Pack::from_bytes(bad).is_err(), "{at} {huge}");
        }
    }
}
