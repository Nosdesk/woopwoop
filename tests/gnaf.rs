//! Reading a G-NAF release.

use std::path::Path;
use woopwoop::gnaf;

/// Writes a G-NAF release of two states, with one address each.
fn release(dir: &Path) {
    std::fs::create_dir_all(dir).expect("folder");
    for (state, town, postcode, lat) in [
        ("VIC", "WINDSOR", "3181", "-37.855"),
        ("NSW", "ALBURY", "2640", "-36.080"),
    ] {
        let write = |table: &str, text: String| {
            std::fs::write(dir.join(format!("{state}_{table}_psv.psv")), text).expect("write");
        };
        write(
            "LOCALITY",
            format!("LOCALITY_PID|LOCALITY_NAME\nL|{town}\n"),
        );
        write(
            "STREET_LOCALITY",
            "STREET_LOCALITY_PID|STREET_NAME|STREET_TYPE_CODE|STREET_SUFFIX_CODE\nS|HIGH|STREET|\n"
                .into(),
        );
        write(
            "ADDRESS_DEFAULT_GEOCODE",
            format!("ADDRESS_DETAIL_PID|LATITUDE|LONGITUDE\nA|{lat}|145.0\n"),
        );
        write(
            "ADDRESS_DETAIL",
            format!(
                "ADDRESS_DETAIL_PID|DATE_RETIRED|ALIAS_PRINCIPAL|NUMBER_FIRST|NUMBER_FIRST_SUFFIX|STREET_LOCALITY_PID|LOCALITY_PID|POSTCODE\nA||P|4||S|L|{postcode}\n"
            ),
        );
    }
}

fn regions(dir: &Path, states: &[&str]) -> Vec<String> {
    let mut seen = Vec::new();
    let read = gnaf::read_states(dir, states, |r| seen.push(r.region.clone())).expect("read");
    assert_eq!(read, seen.len());
    seen
}

#[test]
fn only_the_states_named_are_read() {
    let dir = std::env::temp_dir().join(format!("woopwoop-states-{}", std::process::id()));
    release(&dir);
    assert_eq!(regions(&dir, &["VIC"]), ["VIC"]);
    assert_eq!(regions(&dir, &["VIC", "NSW", "VIC"]), ["NSW", "VIC"]);
    for bad in ["VCI", "vic", ""] {
        assert!(gnaf::read_states(&dir, &["VIC", bad], |_| {}).is_err());
    }
    assert!(gnaf::read_states(&dir, &[], |_| {}).is_err());
    std::fs::remove_dir_all(&dir).ok();
}
