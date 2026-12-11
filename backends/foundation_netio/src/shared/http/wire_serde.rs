//! Portable representations of HTTP methods, targets, headers, and status codes.

use foundation_core::url::Uri;
use serde::{de::Error, Deserialize, Deserializer, Serialize, Serializer};

use super::{SimpleHeader, SimpleMethod, SimpleUrl, Status};

impl Serialize for SimpleMethod {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_str(self)
    }
}

impl<'de> Deserialize<'de> for SimpleMethod {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        http::Method::from_bytes(value.as_bytes()).map_err(D::Error::custom)?;
        Ok(Self::from(value.as_str()))
    }
}

impl Serialize for SimpleHeader {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_str(self)
    }
}

impl<'de> Deserialize<'de> for SimpleHeader {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        http::HeaderName::from_bytes(value.as_bytes()).map_err(D::Error::custom)?;
        Ok(Self::from(value))
    }
}

impl Serialize for SimpleUrl {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.url)
    }
}

impl<'de> Deserialize<'de> for SimpleUrl {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let target = String::deserialize(deserializer)?;
        Uri::parse(&target).map_err(D::Error::custom)?;
        Ok(Self::url_only(target))
    }
}

impl Serialize for Status {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let code = self.clone().into_usize();
        serializer.serialize_u16(status_code(code).map_err(serde::ser::Error::custom)?)
    }
}

impl<'de> Deserialize<'de> for Status {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let code = u16::deserialize(deserializer)?;
        let code = status_code(usize::from(code)).map_err(D::Error::custom)?;
        Ok(match Self::from(code.to_string()) {
            Self::Numbered(code, _) => Self::Numbered(code, String::new()),
            status => status,
        })
    }
}

fn status_code(code: usize) -> Result<u16, &'static str> {
    if (100..=599).contains(&code) {
        u16::try_from(code).map_err(|_| "invalid HTTP status code")
    } else {
        Err("invalid HTTP status code")
    }
}

/// Check a value before writing it in an HTTP header field.
#[must_use]
pub fn is_valid_header_value(value: &str) -> bool {
    http::HeaderValue::from_bytes(value.as_bytes()).is_ok()
}
