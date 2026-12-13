//! Host name resolution for statically linked GNU Linux programs.

use std::io::{BufRead, BufReader};
use std::net::{IpAddr, SocketAddr};
use std::process::{Command, ExitStatus, Stdio};

use crate::shared::http::DnsError;

/// Run the host resolver on the calling thread.
/// The host tool loads Name Service Switch (NSS) modules with its own C library.
pub(crate) fn resolve_blocking(host: &str, port: u16) -> Result<Vec<SocketAddr>, DnsError> {
    let literal = host
        .strip_prefix('[')
        .and_then(|address| address.strip_suffix(']'))
        .unwrap_or(host);
    if let Ok(address) = parse_address(literal, port) {
        return Ok(vec![address]);
    }

    let (mut status, mut addresses) = lookup(literal, port, &["--no-addrconfig"])?;
    // Older hosts return the argument error code for this option.
    if status.code() == Some(64) {
        (status, addresses) = lookup(literal, port, &[])?;
    }
    if status.code() == Some(2) {
        return Err(DnsError::NoAddressesFound(host.to_owned()));
    }
    if !status.success() {
        return Err(DnsError::ResolutionFailed(format!(
            "{host}: getent exited with {status}"
        )));
    }

    let addresses = addresses?;
    if addresses.is_empty() {
        return Err(DnsError::NoAddressesFound(host.to_owned()));
    }
    Ok(addresses)
}

fn lookup(
    host: &str,
    port: u16,
    options: &[&str],
) -> Result<(ExitStatus, Result<Vec<SocketAddr>, DnsError>), DnsError> {
    let mut child = Command::new("/usr/bin/getent")
        .env_clear()
        .args(options)
        .args(["--", "ahosts", host])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|error| DnsError::IoError(format!("cannot run the host getent tool: {error}")))?;
    let addresses = child.stdout.take().map_or_else(
        || {
            Err(DnsError::IoError(
                "cannot read the getent output pipe".into(),
            ))
        },
        |output| read_addresses(BufReader::new(output), host, port),
    );
    // Reap the process even if a read or parse error closed its output pipe.
    let status = child.wait().map_err(|error| {
        DnsError::IoError(format!("cannot wait for the host getent tool: {error}"))
    })?;
    Ok((status, addresses))
}

fn read_addresses(
    records: impl BufRead,
    host: &str,
    port: u16,
) -> Result<Vec<SocketAddr>, DnsError> {
    let mut addresses = Vec::new();
    for line in records.lines() {
        let line = line.map_err(|error| {
            DnsError::IoError(format!(
                "{host}: cannot read the host getent output: {error}"
            ))
        })?;
        let mut fields = line.split_whitespace();
        let (Some(address), Some(kind)) = (fields.next(), fields.next()) else {
            return Err(DnsError::ResolutionFailed(format!(
                "{host}: invalid getent address record"
            )));
        };
        if kind == "STREAM" {
            let address = parse_address(address, port).map_err(|error| {
                DnsError::ResolutionFailed(format!("{host}: invalid getent address: {error}"))
            })?;
            if !addresses.contains(&address) {
                addresses.push(address);
            }
        }
    }
    Ok(addresses)
}

fn parse_address(address: &str, port: u16) -> Result<SocketAddr, std::net::AddrParseError> {
    if address.contains(':') {
        return format!("[{address}]:{port}").parse();
    }
    address
        .parse::<IpAddr>()
        .map(|ip| SocketAddr::new(ip, port))
}
