use std::fmt::Write;
use woopwoop::{Candidate, Declined, Outcome, Precision};

/// A search result as JSON: `{"found":[...]}` with the best first, or
/// `{"declined":"not_found"}`, `"unreadable"` or `"postal_address"`.
pub fn to_json(outcome: &Outcome) -> String {
    match outcome {
        Outcome::Found(candidates) => {
            let list: Vec<String> = candidates.iter().map(candidate).collect();
            format!("{{\"found\":[{}]}}", list.join(","))
        }
        Outcome::Declined(why) => {
            let why = match why {
                Declined::PostalAddress => "postal_address",
                Declined::NotFound => "not_found",
                Declined::Unreadable => "unreadable",
            };
            format!("{{\"declined\":\"{why}\"}}")
        }
    }
}

fn candidate(c: &Candidate) -> String {
    let precision = match c.precision {
        Precision::House => "house",
        Precision::Street => "street",
        Precision::Locality => "locality",
    };
    format!(
        "{{\"lat\":{},\"lon\":{},\"precision\":\"{precision}\",\"label\":{},\"locality\":{},\
         \"postcode\":{},\"region\":{},\"place_confirmed\":{},\"source\":{}}}",
        number(c.lat),
        number(c.lon),
        string(&c.label),
        string(&c.locality),
        string(&c.postcode),
        string(&c.region),
        c.place_confirmed,
        string(&c.source),
    )
}

/// JSON has no NaN or infinity, which a damaged pack could hold.
fn number(v: f64) -> String {
    if v.is_finite() {
        v.to_string()
    } else {
        "null".into()
    }
}

fn string(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            c if c < ' ' => {
                let _ = write!(out, "\\u{:04x}", c as u32);
            }
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn text_is_escaped() {
        assert_eq!(
            string("a \"b\" \\ c\n\té"),
            r#""a \"b\" \\ c\u000a\u0009é""#
        );
    }

    #[test]
    fn every_decline_has_a_name() {
        for (why, name) in [
            (Declined::PostalAddress, "postal_address"),
            (Declined::NotFound, "not_found"),
            (Declined::Unreadable, "unreadable"),
        ] {
            let json = to_json(&Outcome::Declined(why));
            assert_eq!(json, format!("{{\"declined\":\"{name}\"}}"));
        }
    }
}
