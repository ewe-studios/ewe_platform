use foundation_nativeapis::native::watcher::linux::read_inotify_record;
use std::io::ErrorKind;

#[test]
fn incomplete_header_and_name_leave_the_buffer_intact() {
    let mut data = [0_u8; 20];
    data[12..16].copy_from_slice(&u32::MAX.to_ne_bytes());
    for len in [0, 15, 16, 20] {
        let mut bytes = &data[..len];
        let Err(error) = read_inotify_record(&mut bytes) else {
            panic!("Accepted a partial event");
        };
        assert_eq!(error.kind(), ErrorKind::InvalidData);
        assert_eq!(bytes, &data[..len]);
    }
}

#[test]
fn unaligned_record_consumes_only_its_own_name() {
    let mut data = [0_u8; 22];
    data[1..5].copy_from_slice(&7_i32.to_ne_bytes());
    data[13..17].copy_from_slice(&4_u32.to_ne_bytes());
    data[17..21].copy_from_slice(b"abc\0");
    let mut bytes = &data[1..];
    let (event, name) = read_inotify_record(&mut bytes).unwrap();
    assert_eq!(event.wd, 7);
    assert_eq!(name, b"abc\0");
    assert_eq!(bytes, &data[21..]);
}
