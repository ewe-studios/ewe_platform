use std::io::{BufRead, BufReader, Read};

/// Reads the request head and decodes the complete HTTP body.
pub fn read_request(stream: &mut std::net::TcpStream) -> Vec<u8> {
    let mut reader = BufReader::new(stream);
    let mut head = Vec::new();
    let mut line = String::new();
    let mut length = 0;
    let mut chunked = false;
    loop {
        line.clear();
        assert_ne!(
            reader.read_line(&mut line).expect("the request head reads"),
            0
        );
        head.extend_from_slice(line.as_bytes());
        if line == "\r\n" {
            break;
        }
        let lower = line.to_ascii_lowercase();
        if let Some(value) = lower.strip_prefix("content-length:") {
            length = value.trim().parse().expect("the content length");
        }
        if let Some(value) = lower.strip_prefix("transfer-encoding:") {
            chunked = value.trim() == "chunked";
        }
    }
    if chunked {
        loop {
            line.clear();
            assert_ne!(
                reader.read_line(&mut line).expect("the chunk size reads"),
                0
            );
            let size = usize::from_str_radix(line.trim(), 16).expect("the chunk size");
            if size == 0 {
                assert_eq!(
                    reader
                        .read_line(&mut String::new())
                        .expect("the trailer ends"),
                    2
                );
                break;
            }
            read_body(&mut reader, &mut head, size);
            let mut separator = [0; 2];
            reader.read_exact(&mut separator).expect("the chunk ends");
            assert_eq!(&separator, b"\r\n");
        }
    } else {
        read_body(&mut reader, &mut head, length);
    }
    head
}

fn read_body(reader: &mut impl Read, data: &mut Vec<u8>, size: usize) {
    let start = data.len();
    data.resize(start + size, 0);
    reader
        .read_exact(&mut data[start..])
        .expect("the request body reads");
}
