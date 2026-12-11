//! Select the representation for a rendered index.

use crate::http::{SimpleHeader, SimpleHeaders};
use foundation_netio::shared::http::split_header_values;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum IndexRepresentation {
    Html,
    Frame,
}

pub(crate) fn representation(headers: &SimpleHeaders) -> Option<IndexRepresentation> {
    let Some(values) = headers.get(&SimpleHeader::ACCEPT) else {
        return Some(IndexRepresentation::Html);
    };
    let html = quality(values, "text", "html", Some("utf-8"));
    let frame = quality(values, "application", "vnd.ewe.frame", None);
    match (html, frame) {
        (0, 0) => None,
        (html, frame) if frame > html => Some(IndexRepresentation::Frame),
        _ => Some(IndexRepresentation::Html),
    }
}

fn quality(values: &[String], kind: &str, subtype: &str, charset: Option<&str>) -> u16 {
    let mut best = None;
    for range in values
        .iter()
        .flat_map(|value| split_header_values(value, ','))
    {
        let Some((specificity, weight)) = match_range(range, kind, subtype, charset) else {
            continue;
        };
        best = match best {
            Some((previous, _)) if previous > specificity => best,
            Some((previous, previous_weight)) if previous == specificity => {
                // A duplicate range cannot remove an explicit exclusion.
                Some((
                    specificity,
                    if previous_weight == 0 || weight == 0 {
                        0
                    } else {
                        weight.max(previous_weight)
                    },
                ))
            }
            _ => Some((specificity, weight)),
        };
    }
    best.map_or(0, |(_, weight)| weight)
}

fn match_range(
    range: &str,
    kind: &str,
    subtype: &str,
    charset: Option<&str>,
) -> Option<((u8, bool), u16)> {
    let mut parts = split_header_values(range, ';');
    let (range_kind, range_subtype) = parts.next()?.trim().split_once('/')?;
    let specificity = if range_kind == "*" && range_subtype == "*" {
        0
    } else if range_kind.eq_ignore_ascii_case(kind) && range_subtype == "*" {
        1
    } else if range_kind.eq_ignore_ascii_case(kind) && range_subtype.eq_ignore_ascii_case(subtype) {
        2
    } else {
        return None;
    };
    let mut weight = None;
    let mut has_charset = false;
    for parameter in parts {
        let (name, value) = parameter.trim().split_once('=')?;
        if name.trim().eq_ignore_ascii_case("q") && weight.is_none() {
            weight = Some(parse_weight(value.trim())?);
        } else if name.trim().eq_ignore_ascii_case("charset") && !has_charset {
            let value = value.trim();
            let value = value
                .strip_prefix('"')
                .and_then(|value| value.strip_suffix('"'))
                .unwrap_or(value);
            if !charset.is_some_and(|charset| charset.eq_ignore_ascii_case(value)) {
                return None;
            }
            has_charset = true;
        } else {
            return None;
        }
    }
    Some(((specificity, has_charset), weight.unwrap_or(1000)))
}

fn parse_weight(value: &str) -> Option<u16> {
    let (whole, fraction) = value.split_once('.').unwrap_or((value, ""));
    if fraction.len() > 3 || !fraction.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    match whole {
        "1" if fraction.bytes().all(|byte| byte == b'0') => Some(1000),
        "0" => Some(
            fraction
                .bytes()
                .zip([100, 10, 1])
                .map(|(digit, factor)| u16::from(digit - b'0') * factor)
                .sum(),
        ),
        _ => None,
    }
}
