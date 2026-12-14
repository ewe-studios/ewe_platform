use std::fs::{self, File};
use std::io::{self, Cursor, Read, Seek, SeekFrom, Write};
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

use ext4_view::Ext4;
use foundation_diskimage::{
    build, BuildError, BuildReport, BuildRequest, Cancellation, Capacity, Compression, Layer,
    Limits,
};
use tracing_test::traced_test;

use crate::archives::{Archive, ShortReads, GROUP, OWNER};

const MIB: u64 = 1024 * 1024;

struct ImageCase {
    directory: tempfile::TempDir,
}

impl ImageCase {
    fn new() -> Self {
        Self {
            directory: tempfile::tempdir().unwrap(),
        }
    }

    fn request(&self, layers: Vec<Layer>) -> BuildRequest {
        BuildRequest {
            layers,
            output: self.directory.path().join("image.ext4"),
            capacity: Capacity::Exact { bytes: MIB },
            limits: Limits::default(),
            cancellation: Cancellation::default(),
        }
    }

    fn build(&self, layers: Vec<Layer>) -> (BuildReport, Ext4) {
        let request = self.request(layers);
        let output = request.output.clone();
        let report = build_and_verify(request).unwrap();
        (report, Ext4::load_from_path(output).unwrap())
    }

    fn total_files(&self) -> usize {
        fs::read_dir(self.directory.path()).unwrap().count()
    }
}

fn build_and_verify(request: BuildRequest) -> Result<BuildReport, BuildError> {
    futures_lite::future::block_on(build(request, |path| {
        let image = Ext4::load_from_path(path).map_err(|error| error.to_string())?;
        let children = image.read_dir("/").map_err(|error| error.to_string())?;
        for child in children {
            child.map_err(|error| error.to_string())?;
        }
        Ok(())
    }))
}

fn layer(bytes: Vec<u8>) -> Layer {
    Layer::new(Cursor::new(bytes), Compression::Tar)
}

#[test]
#[traced_test]
fn merge_ordered_layers() {
    let mut lower = Archive::new();
    lower
        .file(b"interpreter", b"binary")
        .file(b"config", b"old")
        .file(b"cache", b"old");
    let lower = lower.finish();
    let mut upper = Archive::new();
    upper.file(b"config", b"new").file(b".wh.cache", b"");
    let case = ImageCase::new();

    let (_, merged) = case.build(vec![layer(lower.clone()), layer(upper.finish())]);
    assert_eq!(merged.read("/interpreter").unwrap(), b"binary");
    assert_eq!(merged.read("/config").unwrap(), b"new");
    assert!(!merged.exists("/cache").unwrap());
    assert!(!merged.exists("/.wh.cache").unwrap());

    let base_case = ImageCase::new();
    let (_, base) = base_case.build(vec![layer(lower)]);
    assert_eq!(base.read("/config").unwrap(), b"old");
    assert_eq!(base.read("/cache").unwrap(), b"old");
}

#[test]
#[traced_test]
fn apply_an_opaque_directory() {
    let mut lower = Archive::new();
    lower.file(b"dir/old", b"old");
    let lower = lower.finish();

    for names in [
        [b"dir/new".as_slice(), b"dir/.wh..wh.opq"],
        [b"dir/.wh..wh.opq".as_slice(), b"dir/new"],
    ] {
        let mut upper = Archive::new();
        for name in names {
            upper.file(name, b"");
        }
        let case = ImageCase::new();
        let (_, image) = case.build(vec![layer(lower.clone()), layer(upper.finish())]);
        assert!(image.exists("/dir/new").unwrap());
        assert!(!image.exists("/dir/old").unwrap());
        assert!(!image.exists("/dir/.wh..wh.opq").unwrap());
    }
}

#[test]
#[traced_test]
fn preserve_file_identities() {
    let mut archive = Archive::new();
    archive
        .link(b"alias", b"Name")
        .file(b"Name", b"upper")
        .file(b"name", b"lower")
        .file(b"x\xff", b"byte name")
        .symlink(b"symbol", b"Name")
        .device(b"device");

    let case = ImageCase::new();
    let (_, image) = case.build(vec![layer(archive.finish())]);
    assert_eq!(image.read("/Name").unwrap(), b"upper");
    assert_eq!(image.read("/name").unwrap(), b"lower");
    assert_eq!(image.read(b"/x\xff").unwrap(), b"byte name");
    assert_eq!(image.read("/alias").unwrap(), b"upper");
    assert_eq!(image.read_link("/symbol").unwrap().as_ref(), b"Name");
    let metadata = image.metadata("/Name").unwrap();
    assert_eq!(
        (metadata.uid(), metadata.gid(), metadata.mode()),
        (OWNER, GROUP, 0o2751)
    );
    assert_eq!(metadata.modified().seconds(), 1_650_000_000);
    assert!(image.metadata("/device").unwrap().file_type().is_char_dev());

    let mut inspection = RawRoot::new(&case.request(Vec::new()).output);
    let inode = inspection.inode(b"Name");
    assert_eq!(inode, inspection.inode(b"alias"));
    let device = inspection.inode(b"device");
    let device_number = inspection.inode_word(device, 0x2c);
    let major = (device_number >> 8) & 0xfff;
    let minor = (device_number & 0xff) | ((device_number >> 12) & 0xfff00);
    assert_eq!((major, minor), (0xabc, 0x12345));
}

#[test]
#[traced_test]
fn reject_unsafe_paths() {
    let case = ImageCase::new();
    let protected = case.directory.path().join("protected");
    fs::write(&protected, b"host bytes").unwrap();
    let mut traversal = Archive::new();
    traversal.file(b"../protected", b"bad");
    let mut redirected = Archive::new();
    redirected
        .symlink(b"outside", b"..")
        .file(b"outside/protected", b"bad");

    for archive in [traversal, redirected] {
        let request = case.request(vec![layer(archive.finish())]);
        assert!(matches!(
            build_and_verify(request),
            Err(BuildError::Path { .. })
        ));
        assert_eq!(fs::read(&protected).unwrap(), b"host bytes");
        assert_eq!(case.total_files(), 1);
    }
}

#[test]
#[traced_test]
fn stream_large_files() {
    for size in [16 * 1024, 2 * MIB] {
        let case = ImageCase::new();
        let mut archive = Archive::new();
        archive.regular(b"large", size, io::repeat(42).take(size));
        let largest_request = Arc::new(AtomicUsize::new(0));
        let input = ShortReads {
            bytes: Cursor::new(archive.finish()),
            largest_request: Arc::clone(&largest_request),
        };
        let mut request = case.request(vec![Layer::new(input, Compression::Tar)]);
        request.capacity = Capacity::Exact { bytes: 3 * MIB };
        request.limits = request.limits.with_buffer_bytes(1024);
        let output = request.output.clone();
        let report = build_and_verify(request).unwrap();
        assert_eq!(report.payload_bytes, size);
        assert_eq!(report.buffer_bytes, 1024);
        assert_eq!(largest_request.load(Ordering::Relaxed), 1024);
        let image = Ext4::load_from_path(output).unwrap();
        let contents = image.read("/large").unwrap();
        assert_eq!(contents.len() as u64, size);
        assert!(contents.iter().all(|byte| *byte == 42));
    }
}

#[test]
#[traced_test]
fn enforce_expansion_limits() {
    let mut archive = Archive::new();
    archive.file(b"one", b"data").file(b"two", b"other");
    let archive = archive.finish();
    let case = ImageCase::new();

    for (limits, expected) in [
        (
            Limits::default().with_expanded_bytes(3),
            "expanded payload bytes",
        ),
        (Limits::default().with_entries(1), "archive entries"),
    ] {
        let mut request = case.request(vec![layer(archive.clone())]);
        request.limits = limits;
        let error = build_and_verify(request).unwrap_err();
        assert!(matches!(error, BuildError::Limit { resource, .. } if resource == expected));
        assert_eq!(case.total_files(), 0);
    }
}

#[test]
#[traced_test]
fn size_a_guest_disk() {
    let mut archive = Archive::new();
    archive.regular(b"large", MIB, io::repeat(37).take(MIB));
    let mut gzip = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::fast());
    gzip.write_all(&archive.finish()).unwrap();

    let case = ImageCase::new();
    let mut request = case.request(vec![Layer::new(
        Cursor::new(gzip.finish().unwrap()),
        Compression::Gzip,
    )]);
    request.capacity = Capacity::Automatic {
        reserve_bytes: MIB / 2,
    };
    let output = request.output.clone();
    let report = build_and_verify(request).unwrap();
    assert!(report.free_bytes >= MIB / 2);
    assert_eq!(report.capacity_bytes, fs::metadata(&output).unwrap().len());
    let mut disk = File::open(&output).unwrap();
    assert_eq!(
        u64::from(word(&mut disk, 1024 + 12)) * 4096,
        report.free_bytes
    );
    let image = Ext4::load_from_path(output).unwrap();
    assert_eq!(image.metadata("/large").unwrap().len(), MIB);
}

#[test]
#[traced_test]
fn respect_explicit_capacity() {
    let mut archive = Archive::new();
    archive.regular(b"payload", MIB, io::repeat(42).take(MIB));
    let archive = archive.finish();
    let case = ImageCase::new();

    let insufficient = case.request(vec![layer(archive.clone())]);
    assert!(matches!(
        build_and_verify(insufficient),
        Err(BuildError::Space)
    ));
    assert_eq!(case.total_files(), 0);

    let mut sufficient = case.request(vec![layer(archive)]);
    sufficient.capacity = Capacity::Exact { bytes: 2 * MIB };
    let report = build_and_verify(sufficient).unwrap();
    assert_eq!(report.capacity_bytes, 2 * MIB);
    assert_eq!(case.total_files(), 1);
}

#[test]
#[traced_test]
fn discard_incomplete_output() {
    let case = ImageCase::new();
    let mut old = Archive::new();
    old.file(b"old", b"original");
    let (expected, original) = case.build(vec![layer(old.finish())]);
    assert_eq!(original.read("/old").unwrap(), b"original");

    let mut archive = Archive::new();
    archive.file(b"new", b"replacement");
    let archive = archive.finish();
    let verification = case.request(vec![layer(archive.clone())]);
    let result =
        futures_lite::future::block_on(build(verification, |_| Err("rejected disk".into())));
    assert!(matches!(result, Err(BuildError::Verification { .. })));

    let cancelled = case.request(vec![layer(archive.clone())]);
    cancelled.cancellation.cancel();
    assert!(matches!(
        build_and_verify(cancelled),
        Err(BuildError::Cancelled)
    ));

    let truncated = case.request(vec![layer(archive[..520].to_vec())]);
    assert!(
        matches!(build_and_verify(truncated), Err(BuildError::Io(ref error)) if error.kind() == io::ErrorKind::UnexpectedEof)
    );

    let mut blocked = case.request(vec![layer(archive)]);
    blocked.output = blocked.output.join("child");
    assert!(matches!(build_and_verify(blocked), Err(BuildError::Io(_))));
    assert_eq!(case.total_files(), 1);

    let published = case.request(Vec::new()).output;
    let bytes = fs::read(&published).unwrap();
    use sha2::{Digest as _, Sha256};
    assert_eq!(Sha256::digest(bytes).as_slice(), expected.sha256);
    let disk = Ext4::load_from_path(published).unwrap();
    assert_eq!(disk.read("/old").unwrap(), b"original");
    assert!(!disk.exists("/new").unwrap());
}

#[test]
#[traced_test]
fn verify_native_images() {
    let mut archive = Archive::new();
    archive
        .file(b"etc/release", b"Linux")
        .symlink(b"current", b"etc/release");
    let source = archive.finish();

    let first = ImageCase::new();
    let second = ImageCase::new();
    let (first_report, first_image) = first.build(vec![layer(source.clone())]);
    let (second_report, second_image) = second.build(vec![layer(source)]);
    assert_eq!(first_report.sha256, second_report.sha256);
    for disk in [first_image, second_image] {
        assert_eq!(disk.read("/current").unwrap(), b"Linux");
        assert_eq!(disk.metadata("/etc/release").unwrap().uid(), OWNER);
    }
}

// These fixtures put all index nodes in one block group and the root directory
// in one extent. Read fields that the independent reader does not expose.
struct RawRoot {
    disk: File,
    table: u64,
    root_block: u64,
}

impl RawRoot {
    fn new(path: &Path) -> Self {
        let mut disk = File::open(path).unwrap();
        let table = u64::from(word(&mut disk, 4096 + 8)) * 4096;
        let root_block = u64::from(word(&mut disk, table + 256 + 0x3c)) * 4096;
        Self {
            disk,
            table,
            root_block,
        }
    }

    fn inode(&mut self, wanted: &[u8]) -> u32 {
        self.disk.seek(SeekFrom::Start(self.root_block)).unwrap();
        let mut block = [0; 4096];
        self.disk.read_exact(&mut block).unwrap();
        let mut offset = 0;
        while offset < block.len() {
            let name_length = usize::from(block[offset + 6]);
            if &block[offset + 8..offset + 8 + name_length] == wanted {
                return u32::from_le_bytes(block[offset..offset + 4].try_into().unwrap());
            }
            let length = u16::from_le_bytes(block[offset + 4..offset + 6].try_into().unwrap());
            assert!(length >= 8);
            offset += usize::from(length);
        }
        panic!("missing inode for {wanted:?}");
    }

    fn xattrs(&mut self, inode: u32) -> std::collections::BTreeMap<(u8, Vec<u8>), Vec<u8>> {
        let block = self.inode_word(inode, 0x68);
        assert_ne!(block, 0);
        self.disk
            .seek(SeekFrom::Start(u64::from(block) * 4096))
            .unwrap();
        let mut bytes = [0; 4096];
        self.disk.read_exact(&mut bytes).unwrap();
        assert_eq!(
            u32::from_le_bytes(bytes[..4].try_into().unwrap()),
            0xea02_0000
        );
        let mut entries = std::collections::BTreeMap::new();
        let mut cursor = 32;
        while bytes[cursor..cursor + 4] != [0; 4] {
            let len = usize::from(bytes[cursor]);
            let index = bytes[cursor + 1];
            let offset = usize::from(u16::from_le_bytes(
                bytes[cursor + 2..cursor + 4].try_into().unwrap(),
            ));
            let size = usize::try_from(u32::from_le_bytes(
                bytes[cursor + 8..cursor + 12].try_into().unwrap(),
            ))
            .unwrap();
            let name = bytes[cursor + 16..cursor + 16 + len].to_vec();
            entries.insert((index, name), bytes[offset..offset + size].to_vec());
            cursor += (16 + len).next_multiple_of(4);
        }
        entries
    }

    fn inode_word(&mut self, inode: u32, field: u64) -> u32 {
        word(
            &mut self.disk,
            self.table + u64::from(inode - 1) * 256 + field,
        )
    }
}

fn word(file: &mut File, offset: u64) -> u32 {
    let mut bytes = [0; 4];
    file.seek(SeekFrom::Start(offset)).unwrap();
    file.read_exact(&mut bytes).unwrap();
    u32::from_le_bytes(bytes)
}

#[test]
#[traced_test]
fn preserves_pre_epoch_fractional_timestamp() {
    let mut archive = Archive::new();
    archive.pax(&[("mtime", b"-1.5")]).file(b"dated", b"data");

    let case = ImageCase::new();
    let (_, image) = case.build(vec![layer(archive.finish())]);
    let modified = image.metadata("/dated").unwrap().modified();
    assert_eq!(modified.seconds(), -2);
    assert_eq!(modified.nanoseconds(), 500_000_000);
}

const CAPABILITY: &[u8] = &[1, 0, 0, 2, 0, 4, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
const ACL: &[u8] = &[
    2, 0, 0, 0, 1, 0, 7, 0, 255, 255, 255, 255, 4, 0, 5, 0, 255, 255, 255, 255, 32, 0, 1, 0, 255,
    255, 255, 255,
];
const EXT4_ACL: &[u8] = &[1, 0, 0, 0, 1, 0, 7, 0, 4, 0, 5, 0, 32, 0, 1, 0];
const BINARY_ATTRIBUTE: &[u8] = b"\x00raw\nvalue=\xff\0";

#[test]
#[traced_test]
fn preserves_sparse_inode_and_binary_attributes() {
    let mut archive = Archive::new();
    archive.pax(&[
        ("GNU.sparse.major", b"1"),
        ("GNU.sparse.minor", b"0"),
        ("GNU.sparse.realsize", b"16384"),
        ("GNU.sparse.name", b"sparse"),
        ("mtime", b"1650000000.987654321"),
        ("SCHILY.xattr.security.capability", CAPABILITY),
        ("SCHILY.xattr.user.binary", BINARY_ATTRIBUTE),
        ("SCHILY.xattr.system.posix_acl_access", ACL),
    ]);
    let mut packed = b"3\n1\n2\n10\n2\n8193\n4\n".to_vec();
    packed.resize(512, 0);
    packed.extend_from_slice(b"abcdefgh");
    archive.file(b"stored", &packed).link(b"alias", b"sparse");

    let case = ImageCase::new();
    let largest_request = Arc::new(AtomicUsize::new(0));
    let source = ShortReads {
        bytes: Cursor::new(archive.finish()),
        largest_request: Arc::clone(&largest_request),
    };
    let mut request = case.request(vec![Layer::new(source, Compression::Tar)]);
    request.limits = request.limits.with_buffer_bytes(31);
    let report = build_and_verify(request).unwrap();
    assert!(largest_request.load(Ordering::Relaxed) <= 31);
    let image = Ext4::load_from_path(case.request(Vec::new()).output).unwrap();
    assert_eq!(report.payload_bytes, 8);
    let mut expected = vec![0; 16384];
    expected[1..3].copy_from_slice(b"ab");
    expected[10..12].copy_from_slice(b"cd");
    expected[8193..8197].copy_from_slice(b"efgh");
    assert_eq!(image.read("/sparse").unwrap(), expected);
    assert_eq!(image.read("/alias").unwrap(), expected);
    let time = image.metadata("/alias").unwrap().modified();
    assert_eq!(time.seconds(), 1_650_000_000);
    assert_eq!(time.nanoseconds(), 987_654_321);

    let path = case.request(Vec::new()).output;
    let mut inspection = RawRoot::new(&path);
    let inode = inspection.inode(b"sparse");
    assert_eq!(inspection.inode(b"alias"), inode);
    // Two data blocks and one attribute block, in units of 512 bytes.
    assert_eq!(inspection.inode_word(inode, 0x1c), 24);
    let attrs = inspection.xattrs(inode);
    assert_eq!(attrs[&(1, b"binary".to_vec())], BINARY_ATTRIBUTE);
    assert_eq!(attrs[&(6, b"capability".to_vec())], CAPABILITY);
    assert_eq!(attrs[&(2, Vec::new())], EXT4_ACL);
    check_with_e2fsprogs(&path, case.directory.path());
}

#[test]
#[traced_test]
fn preserves_legacy_sparse_maps() {
    let mut gnu = Archive::new();
    gnu.old_sparse(16_384, &[(4097, b"old")]);
    let mut pax_v0 = Archive::new();
    pax_v0
        .pax(&[
            ("GNU.sparse.size", b"16384"),
            ("GNU.sparse.numblocks", b"1"),
            ("GNU.sparse.offset", b"4097"),
            ("GNU.sparse.numbytes", b"3"),
        ])
        .file(b"sparse", b"old");
    let mut pax_v1 = Archive::new();
    pax_v1
        .pax(&[
            ("GNU.sparse.size", b"16384"),
            ("GNU.sparse.numblocks", b"1"),
            ("GNU.sparse.map", b"4097,3"),
        ])
        .file(b"sparse", b"old");
    for source in [gnu, pax_v0, pax_v1] {
        let case = ImageCase::new();
        let (report, image) = case.build(vec![layer(source.finish())]);
        assert_eq!(report.payload_bytes, 3);
        let mut expected = vec![0; 16_384];
        expected[4097..4100].copy_from_slice(b"old");
        assert_eq!(image.read("/sparse").unwrap(), expected);
        let mut disk = RawRoot::new(&case.request(Vec::new()).output);
        let inode = disk.inode(b"sparse");
        assert_eq!(disk.inode_word(inode, 0x1c), 8);
    }
}

#[test]
#[traced_test]
fn invalid_metadata_never_replaces_the_image() {
    let case = ImageCase::new();
    let output = case.request(Vec::new()).output;
    fs::write(&output, b"previous").unwrap();

    let mut conflicting = Archive::new();
    conflicting
        .pax(&[
            ("SCHILY.xattr.user.key", b"one"),
            ("SCHILY.xattr.user.key", b"two"),
        ])
        .file(b"app", b"");
    let mut overlap = Archive::new();
    overlap
        .pax(&[
            ("GNU.sparse.size", b"4096"),
            ("GNU.sparse.numblocks", b"2"),
            ("GNU.sparse.map", b"1,3,2,1"),
        ])
        .file(b"app", b"data");
    let mut invalid_capability = Archive::new();
    invalid_capability
        .pax(&[("SCHILY.xattr.security.capability", b"short")])
        .file(b"app", b"");
    for source in [conflicting, overlap, invalid_capability] {
        let error = build_and_verify(case.request(vec![layer(source.finish())])).unwrap_err();
        assert!(matches!(error, BuildError::Unsupported { .. }), "{error}");
        assert_eq!(fs::read(&output).unwrap(), b"previous");
        assert_eq!(case.total_files(), 1);
    }

    let mut sparse = Archive::new();
    sparse
        .pax(&[
            ("GNU.sparse.size", b"4096"),
            ("GNU.sparse.numblocks", b"1"),
            ("GNU.sparse.map", b"1000,2"),
        ])
        .file(b"app", b"hi");
    let body = sparse.finish();
    for limits in [
        Limits::default().with_expanded_bytes(2000),
        Limits::default().with_archive_metadata_entry_bytes(8),
        Limits::default().with_archive_metadata_bytes(8),
    ] {
        let mut request = case.request(vec![layer(body.clone())]);
        request.limits = limits;
        assert!(matches!(
            build_and_verify(request),
            Err(BuildError::Limit { .. })
        ));
        assert_eq!(fs::read(&output).unwrap(), b"previous");
        assert_eq!(case.total_files(), 1);
    }
}

fn check_with_e2fsprogs(image: &Path, scratch: &Path) {
    use std::process::Command;

    let Some(tools) = std::env::var_os("EWE_TEST_E2FSPROGS_DIR") else {
        return;
    };
    let tools = Path::new(&tools);
    let fsck = Command::new(tools.join("e2fsck"))
        .arg("-fn")
        .arg(image)
        .output()
        .unwrap();
    assert!(fsck.status.success(), "{fsck:?}");
    for (name, expected) in [
        ("security.capability", CAPABILITY),
        ("user.binary", BINARY_ATTRIBUTE),
    ] {
        let output = scratch.join("attribute");
        let result = Command::new(tools.join("debugfs"))
            .args([
                "-R",
                &format!("ea_get -f {} /alias {name}", output.display()),
            ])
            .arg(image)
            .output()
            .unwrap();
        assert!(result.status.success(), "{result:?}");
        assert_eq!(fs::read(output).unwrap(), expected);
    }
}
