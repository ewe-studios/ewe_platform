//! Encode bounded messages for the common Kotlin device adapter.

use super::DeviceError;
use std::io::{Read, Write};

pub(super) const OPEN: u8 = 1;
pub(super) const SHELL: u8 = 2;
pub(super) const NEXT: u8 = 3;
pub(super) const END_SHELL: u8 = 4;
pub(super) const UPLOAD: u8 = 5;
pub(super) const DOWNLOAD: u8 = 6;
pub(super) const INSTALL: u8 = 7;
pub(super) const LAUNCH: u8 = 8;

pub(super) fn encode(operation: u8, fields: &[&str], limit: usize) -> Result<Vec<u8>, DeviceError> {
    let mut request = vec![operation];
    for field in fields {
        let size = u32::try_from(field.len()).map_err(|_| DeviceError::Limit)?;
        if request.len().saturating_add(4).saturating_add(field.len()) > limit {
            return Err(DeviceError::Limit);
        }
        request.extend(size.to_be_bytes());
        request.extend(field.as_bytes());
    }
    Ok(request)
}

pub(super) fn response(mut bytes: Vec<u8>) -> Result<Vec<u8>, DeviceError> {
    let status = bytes.first().copied().ok_or(DeviceError::MalformedReply)?;
    bytes.remove(0);
    match status {
        0 => Ok(bytes),
        1 => Err(DeviceError::Connection(detail(bytes)?)),
        2 => Err(DeviceError::Remote(detail(bytes)?)),
        3 => Err(DeviceError::Busy),
        4 => Err(DeviceError::Closed),
        5 => Err(DeviceError::Limit),
        _ => Err(DeviceError::MalformedReply),
    }
}

fn detail(bytes: Vec<u8>) -> Result<String, DeviceError> {
    String::from_utf8(bytes).map_err(|_| DeviceError::MalformedReply)
}

pub(super) fn write_frame(output: &mut impl Write, bytes: &[u8]) -> Result<(), DeviceError> {
    let size = u32::try_from(bytes.len()).map_err(|_| DeviceError::Limit)?;
    output.write_all(&size.to_be_bytes())?;
    output.write_all(bytes)?;
    output.flush()?;
    Ok(())
}

pub(super) fn read_frame(input: &mut impl Read, limit: usize) -> Result<Vec<u8>, DeviceError> {
    let mut header = [0; 4];
    input.read_exact(&mut header)?;
    let size = u32::from_be_bytes(header) as usize;
    if size == 0 || size > limit {
        return Err(DeviceError::MalformedReply);
    }
    let mut bytes = vec![0; size];
    input.read_exact(&mut bytes)?;
    Ok(bytes)
}
