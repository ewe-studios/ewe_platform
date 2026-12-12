//! The release envelope for one prepared Cloudflare Worker upload.

use std::io::{self, BufReader, Read, Write};
use std::path::Path;

use flate2::bufread::MultiGzDecoder;
use sha2::{Digest, Sha256};

/// Name of the prepared multipart upload inside the gzip-compressed tar archive.
pub const UPLOAD_MEMBER: &str = "worker.multipart";

/// Write the release envelope for one prepared Wrangler upload.
///
/// The envelope is a gzip-compressed tar archive with one `worker.multipart`
/// member. The source must be a regular file within `maximum` bytes.
///
/// # Errors
/// Returns an error for an absent, linked, empty, oversized, or unreadable
/// upload, or when the envelope cannot be written.
pub fn write_worker_archive(source: &Path, target: &Path, maximum: u64) -> io::Result<()> {
    let metadata = std::fs::symlink_metadata(source)?;
    if !metadata.is_file() {
        return Err(invalid("the prepared Worker upload must be a regular file"));
    }
    if metadata.len() == 0 {
        return Err(invalid("the prepared Worker upload is empty"));
    }
    if metadata.len() > maximum {
        return Err(invalid("the prepared Worker upload exceeds its size limit"));
    }
    let encoder = flate2::write::GzEncoder::new(
        std::fs::File::create(target)?,
        flate2::Compression::default(),
    );
    let mut archive = tar::Builder::new(encoder);
    let mut header = tar::Header::new_gnu();
    header.set_entry_type(tar::EntryType::Regular);
    header.set_size(metadata.len());
    header.set_mode(0o644);
    header.set_cksum();
    archive.append_data(&mut header, UPLOAD_MEMBER, std::fs::File::open(source)?)?;
    archive.into_inner()?.finish()?;
    Ok(())
}

/// Copy a prepared Worker upload to caller-owned private staging storage.
/// The digest identifies the exact compressed archive in the project catalog.
/// The target becomes usable only when this call succeeds.
///
/// # Errors
/// Returns an error for an incorrect member, a truncated archive, or an exceeded size limit.
pub async fn extract_worker_upload<R, W>(
    source: R,
    target: W,
    maximum: u64,
    expected_sha256: String,
) -> io::Result<W>
where
    R: Read + Send + 'static,
    W: Write + Send + 'static,
{
    blocking::unblock(move || extract(source, target, maximum, &expected_sha256)).await
}

fn extract<R: Read, W: Write>(
    source: R,
    mut target: W,
    maximum: u64,
    expected_sha256: &str,
) -> io::Result<W> {
    let decoder = MultiGzDecoder::new(BufReader::new(DigestReader {
        source,
        hash: Sha256::new(),
    }));
    // A GNU tar record has twenty blocks. Allow the member header and two end blocks as well.
    let total_limit = maximum.saturating_add(23 * 512 + 1);
    let mut archive = tar::Archive::new(decoder.take(total_limit));
    let length;
    {
        let mut entries = archive.entries()?.raw(true);
        let mut member = entries
            .next()
            .transpose()?
            .ok_or_else(|| invalid("empty Worker archive"))?;
        if member.path_bytes().as_ref() != UPLOAD_MEMBER.as_bytes()
            || !member.header().entry_type().is_file()
            || member.size() == 0
            || member.size() > maximum
        {
            return Err(invalid(
                "expected one regular worker.multipart within the configured size limit",
            ));
        }
        length = member.size();
        if io::copy(&mut member, &mut target)? != length {
            return Err(invalid("incomplete Worker upload"));
        }
        if entries.next().transpose()?.is_some() {
            return Err(invalid("unexpected extra Worker archive member"));
        }
    }
    // Finish the gzip checksum. Only zero padding may follow the tar terminator.
    let mut tail = archive.into_inner();
    let mut buffer = [0_u8; 512];
    loop {
        let n = tail.read(&mut buffer)?;
        if n == 0 {
            break;
        }
        if buffer[..n].iter().any(|b| *b != 0) {
            return Err(invalid("unexpected data after Worker archive"));
        }
    }
    if tail.limit() == 0 {
        return Err(invalid("Worker archive exceeds its size limit"));
    }
    let minimum = length.div_ceil(512).saturating_add(3).saturating_mul(512);
    if total_limit - tail.limit() < minimum {
        return Err(invalid("Worker archive has an incomplete tar terminator"));
    }
    let source = tail.into_inner().into_inner().into_inner();
    if hex::encode(source.hash.finalize()) != expected_sha256 {
        return Err(invalid("Worker archive digest does not match the catalog"));
    }
    target.flush()?;
    Ok(target)
}

struct DigestReader<R> {
    source: R,
    hash: Sha256,
}

impl<R: Read> Read for DigestReader<R> {
    fn read(&mut self, output: &mut [u8]) -> io::Result<usize> {
        let count = self.source.read(output)?;
        self.hash.update(&output[..count]);
        Ok(count)
    }
}

fn invalid(message: &'static str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message)
}
