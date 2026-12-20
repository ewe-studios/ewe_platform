use foundation_nativeapis::native::vfs::fuse::file_offset;

#[test]
fn file_offsets_reject_negative_positions_without_wrapping() {
    assert!(file_offset(-1).is_err());
    assert!(file_offset(i64::MIN).is_err());
    assert_eq!(file_offset(0), Ok(0));
    assert_eq!(file_offset(i64::MAX), Ok(u64::MAX / 2));
}
