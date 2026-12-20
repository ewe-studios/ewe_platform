/// Tracee memory helpers — read/write the traced process's memory via `process_vm_readv`/`process_vm_writev`.
///
/// These are significantly faster than `ptrace(PTRACE_PEEKDATA/POKEDATA)` for bulk transfers
/// because they don't require a context switch per word.
use std::io::IoSlice;

use nix::libc::{iovec, process_vm_readv, process_vm_writev};

use crate::shared::vfs::error::{VfsError, VfsResult};

/// Read a NUL-terminated string from the tracee's memory.
///
/// Reads in 64-byte chunks until a NUL byte is found. Returns the decoded string.
/// Fails after `max_len` bytes to prevent runaway reads.
///
/// # Errors
///
/// Returns an error if the string exceeds the limit or the memory read fails.
pub fn read_tracee_string(pid: nix::unistd::Pid, addr: u64, max_len: usize) -> VfsResult<String> {
    let mut buf = Vec::with_capacity(256);
    let mut pos = addr;
    let chunk_size = 64usize;

    loop {
        if buf.len() >= max_len {
            return Err(VfsError::Backend {
                message: format!("string at {addr:#x} exceeds max_len={max_len}"),
            }
            .into());
        }

        let remaining = max_len - buf.len();
        let to_read = remaining.min(chunk_size);
        let mut chunk = vec![0u8; to_read];
        let n = read_tracee_buf_raw(pid, pos, &mut chunk)?;
        chunk.truncate(n);

        // Check for NUL terminator
        if let Some(nul_pos) = chunk.iter().position(|&b| b == 0) {
            buf.extend_from_slice(&chunk[..nul_pos]);
            break;
        }

        // No readable byte and no NUL: the memory ends here. Report it; a loop
        // that advances by zero bytes would never finish.
        if chunk.is_empty() {
            return Err(VfsError::Backend {
                message: format!("tracee memory at {pos:#x} ended before a NUL byte"),
            }
            .into());
        }

        buf.extend_from_slice(&chunk);
        pos += chunk.len() as u64;
    }

    String::from_utf8(buf).map_err(|e| {
        VfsError::Backend {
            message: format!("invalid UTF-8 in tracee string: {e}"),
        }
        .into()
    })
}

/// Read a buffer from the tracee's memory.
///
/// # Errors
/// [`VfsError::Backend`] when the read fails or returns no data.
pub fn read_tracee_buf(pid: nix::unistd::Pid, addr: u64, len: usize) -> VfsResult<Vec<u8>> {
    let mut buf = vec![0u8; len];
    read_tracee_buf_raw(pid, addr, &mut buf)?;
    Ok(buf)
}

/// Internal: read into a pre-allocated buffer.
///
/// `process_vm_readv` can be interrupted by a signal. Retry on `EINTR`: a
/// transient signal must not turn a valid path read into a kernel fall-through.
fn read_tracee_buf_raw(pid: nix::unistd::Pid, addr: u64, buf: &mut [u8]) -> VfsResult<usize> {
    if buf.is_empty() {
        return Ok(0);
    }

    let remote_iov = iovec {
        iov_base: addr as *mut _,
        iov_len: buf.len(),
    };
    let local_iov = IoSlice::new(buf);
    let local_iov_c = iovec {
        iov_base: local_iov.as_ptr() as *mut _,
        iov_len: local_iov.len(),
    };

    loop {
        let ret = unsafe {
            process_vm_readv(
                pid.as_raw(),
                &raw const local_iov_c,
                1,
                &raw const remote_iov,
                1,
                0, // flags
            )
        };
        match ret {
            -1 if nix::errno::Errno::last() == nix::errno::Errno::EINTR => {}
            -1 => {
                let errno = nix::errno::Errno::last();
                // The `process_vm_readv` permission check can deny a fork child
                // on a non-root host (Yama and `PTRACE_MODE_ATTACH_REALCREDS`).
                // The ptrace relationship always permits `PTRACE_PEEKDATA`.
                if let Err(fallback) = peek_tracee(pid, addr, buf) {
                    return Err(VfsError::Backend {
                        message: format!(
                            "process_vm_readv failed at {addr:#x}: len={}: {errno}; \
                             the PTRACE_PEEKDATA fallback failed: {fallback}",
                            buf.len()
                        ),
                    }
                    .into());
                }
                return Ok(buf.len());
            }
            n if n < 0 => {
                return Err(VfsError::Backend {
                    message: format!("process_vm_readv returned negative: {n}"),
                }
                .into());
            }
            n => return Ok(n.cast_unsigned()),
        }
    }
}

/// Read `buf` with `PTRACE_PEEKDATA`, one word at a time.
fn peek_tracee(pid: nix::unistd::Pid, addr: u64, buf: &mut [u8]) -> VfsResult<()> {
    let word_size = std::mem::size_of::<libc::c_long>();
    let mut offset = 0;
    while offset < buf.len() {
        let word = peek_tracee_word(pid, addr + offset as u64)?;
        let take = (buf.len() - offset).min(word_size);
        buf[offset..offset + take].copy_from_slice(&word.to_ne_bytes()[..take]);
        offset += take;
    }
    Ok(())
}

/// Read one tracee word with `PTRACE_PEEKDATA`.
///
/// `PTRACE_PEEKDATA` returns -1 both for a word of all ones and for an error.
/// Clear `errno` before the call and read it only when the word is -1.
fn peek_tracee_word(pid: nix::unistd::Pid, addr: u64) -> VfsResult<libc::c_long> {
    nix::errno::Errno::clear();
    let word = unsafe {
        libc::ptrace(
            libc::PTRACE_PEEKDATA,
            pid.as_raw(),
            addr as *mut libc::c_void,
            std::ptr::null_mut::<libc::c_void>(),
        )
    };
    if word == -1 {
        let errno = nix::errno::Errno::last();
        if errno != nix::errno::Errno::UnknownErrno {
            return Err(VfsError::Backend {
                message: format!("PTRACE_PEEKDATA failed at {addr:#x}: {errno}"),
            }
            .into());
        }
    }
    Ok(word)
}

/// Write `data` with `PTRACE_POKEDATA`, one word at a time.
fn poke_tracee(pid: nix::unistd::Pid, addr: u64, data: &[u8]) -> VfsResult<()> {
    let word_size = std::mem::size_of::<libc::c_long>();
    let mut offset = 0;
    while offset < data.len() {
        let remaining = data.len() - offset;
        let value = if remaining >= word_size {
            let mut bytes = [0u8; std::mem::size_of::<libc::c_long>()];
            bytes.copy_from_slice(&data[offset..offset + word_size]);
            libc::c_long::from_ne_bytes(bytes)
        } else {
            // The last partial word keeps the bytes that it already holds.
            let mut bytes = peek_tracee_word(pid, addr + offset as u64)?.to_ne_bytes();
            bytes[..remaining].copy_from_slice(&data[offset..]);
            libc::c_long::from_ne_bytes(bytes)
        };
        poke_tracee_word(pid, addr + offset as u64, value)?;
        offset += remaining.min(word_size);
    }
    Ok(())
}

/// Write one tracee word with `PTRACE_POKEDATA`.
fn poke_tracee_word(pid: nix::unistd::Pid, addr: u64, word: libc::c_long) -> VfsResult<()> {
    let ret = unsafe {
        libc::ptrace(
            libc::PTRACE_POKEDATA,
            pid.as_raw(),
            addr as *mut libc::c_void,
            word as *mut libc::c_void,
        )
    };
    if ret == -1 {
        let errno = nix::errno::Errno::last();
        return Err(VfsError::Backend {
            message: format!("PTRACE_POKEDATA failed at {addr:#x}: {errno}"),
        }
        .into());
    }
    Ok(())
}

/// Write a buffer to the tracee's memory.
///
/// `process_vm_writev` can write a short count and can be interrupted. Write
/// the rest on the next call; a partial write must not corrupt a `stat` result
/// or a path.
///
/// # Errors
/// [`VfsError::Backend`] when the write fails or writes no data.
pub fn write_tracee_buf(pid: nix::unistd::Pid, addr: u64, data: &[u8]) -> VfsResult<()> {
    let mut written = 0usize;
    while written < data.len() {
        let remaining = &data[written..];
        let remote_iov = iovec {
            iov_base: (addr + written as u64) as *mut _,
            iov_len: remaining.len(),
        };
        let local_iov = IoSlice::new(remaining);
        let local_iov_c = iovec {
            iov_base: local_iov.as_ptr() as *mut _,
            iov_len: local_iov.len(),
        };

        let ret = unsafe {
            process_vm_writev(
                pid.as_raw(),
                &raw const local_iov_c,
                1,
                &raw const remote_iov,
                1,
                0,
            )
        };

        match ret {
            -1 if nix::errno::Errno::last() == nix::errno::Errno::EINTR => {}
            -1 => {
                let errno = nix::errno::Errno::last();
                // See `read_tracee_buf_raw`: the ptrace relationship permits
                // POKEDATA when process_vm_writev is denied for a fork child.
                poke_tracee(pid, addr + written as u64, &data[written..]).map_err(|fallback| {
                    VfsError::Backend {
                        message: format!(
                            "process_vm_writev failed at {addr:#x}: len={}: {errno}; \
                             the PTRACE_POKEDATA fallback failed: {fallback}",
                            data.len()
                        ),
                    }
                })?;
                return Ok(());
            }
            n if n <= 0 => {
                return Err(VfsError::Backend {
                    message: format!("process_vm_writev wrote no data: {n} of {}", data.len()),
                }
                .into());
            }
            n => written += n.cast_unsigned(),
        }
    }
    Ok(())
}

/// The whole seconds of a timestamp since the Unix epoch.
///
/// A missing or pre-epoch time is zero, because `st_*time` has no value the
/// tracee can observe for it.
fn stat_seconds(time: Option<std::time::SystemTime>) -> i64 {
    match time.and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()) {
        Some(elapsed) => elapsed.as_secs().cast_signed(),
        None => 0,
    }
}

/// The nanosecond part of a timestamp. A missing or pre-epoch time is zero.
fn stat_nanoseconds(time: Option<std::time::SystemTime>) -> u32 {
    match time.and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()) {
        Some(elapsed) => elapsed.subsec_nanos(),
        None => 0,
    }
}

/// Write a `libc::stat` struct to the tracee's memory for `stat`/`fstat`/`lstat` syscalls.
///
/// # Errors
///
/// Returns an error if the memory write fails.
pub fn write_tracee_stat(
    pid: nix::unistd::Pid,
    addr: u64,
    meta: &crate::shared::vfs::types::VfsMetadata,
) -> VfsResult<()> {
    use crate::shared::vfs::types::VfsFileType;

    // Build stat manually using known x86_64 Linux layout.
    // This is simpler than fighting libc's platform-specific stat struct.
    // x86_64 Linux stat layout (from <bits/stat.h>):
    //   st_dev (8), st_ino (8), st_nlink (8), st_mode (4), st_uid (4),
    //   st_gid (4), __pad0 (4), st_rdev (8), st_size (8), st_blksize (8),
    //   st_blocks (8), st_atime (8), st_atime_nsec (8),
    //   st_mtime (8), st_mtime_nsec (8),
    //   st_ctime (8), st_ctime_nsec (8),
    //   __unused[3] (8*3) = total 144 bytes

    #[repr(C)]
    #[derive(Copy, Clone)]
    struct X86Stat {
        st_dev: u64,
        st_ino: u64,
        st_nlink: u64,
        st_mode: u32,
        st_uid: u32,
        st_gid: u32,
        _pad0: u32,
        st_rdev: u64,
        st_size: i64,
        st_blksize: i64,
        st_blocks: i64,
        st_atime: i64,
        st_atime_nsec: i64,
        st_mtime: i64,
        st_mtime_nsec: i64,
        st_ctime: i64,
        st_ctime_nsec: i64,
        _unused: [i64; 3],
    }

    let mode = match meta.file_type {
        VfsFileType::Regular => libc::S_IFREG,
        VfsFileType::Directory => libc::S_IFDIR,
        VfsFileType::Symlink => libc::S_IFLNK,
    } | meta.permissions;

    let size = meta.size.cast_signed();
    let blocks = meta.size.div_ceil(512);

    let stat = X86Stat {
        st_dev: 0,
        st_ino: meta.inode,
        st_nlink: 1,
        st_mode: mode,
        st_uid: meta.owner.0,
        st_gid: meta.owner.1,
        _pad0: 0,
        st_rdev: 0,
        st_size: size,
        st_blksize: 4096,
        st_blocks: blocks.cast_signed(),
        st_atime: stat_seconds(meta.accessed),
        st_atime_nsec: i64::from(stat_nanoseconds(meta.accessed)),
        st_mtime: stat_seconds(meta.modified),
        st_mtime_nsec: i64::from(stat_nanoseconds(meta.modified)),
        st_ctime: stat_seconds(meta.created),
        st_ctime_nsec: i64::from(stat_nanoseconds(meta.created)),
        _unused: [0; 3],
    };

    let stat_bytes: &[u8] = unsafe {
        std::slice::from_raw_parts(
            (&raw const stat).cast::<u8>(),
            std::mem::size_of::<X86Stat>(),
        )
    };
    write_tracee_buf(pid, addr, stat_bytes)
}

/// The `STATX_BASIC_STATS` mask of the Linux `statx(2)` contract.
const STATX_BASIC_STATS: u32 = 0x07ff;

/// Write a `struct statx` to the tracee's memory for `statx(2)`.
///
/// The layout follows the Linux UAPI `struct statx`: 256 bytes with the basic
/// stats fields at their fixed offsets. `requested_mask` is the caller's mask;
/// the returned `stx_mask` names the fields this call filled.
///
/// # Errors
/// [`VfsError::Backend`] when the write to the tracee fails.
pub fn write_tracee_statx(
    pid: nix::unistd::Pid,
    addr: u64,
    meta: &crate::shared::vfs::types::VfsMetadata,
    requested_mask: u32,
) -> VfsResult<()> {
    use crate::shared::vfs::types::VfsFileType;

    let mode = match meta.file_type {
        VfsFileType::Regular => libc::S_IFREG,
        VfsFileType::Directory => libc::S_IFDIR,
        VfsFileType::Symlink => libc::S_IFLNK,
    } | meta.permissions;
    // The statx format stores the low 16 mode bits.
    let [lo, hi, _, _] = mode.to_le_bytes();
    let mode = u16::from_le_bytes([lo, hi]);
    let requested = requested_mask & STATX_BASIC_STATS;
    let mask = if requested == 0 {
        STATX_BASIC_STATS
    } else {
        requested
    };

    let mut bytes = [0u8; 256];
    put_u32(&mut bytes, 0, mask); // stx_mask
    put_u32(&mut bytes, 4, 4096); // stx_blksize
    put_u32(&mut bytes, 16, 1); // stx_nlink
    put_u32(&mut bytes, 20, meta.owner.0); // stx_uid
    put_u32(&mut bytes, 24, meta.owner.1); // stx_gid
    put_u16(&mut bytes, 28, mode); // stx_mode
    put_u64(&mut bytes, 32, meta.inode); // stx_ino
    put_u64(&mut bytes, 40, meta.size); // stx_size
    put_u64(&mut bytes, 48, meta.size.div_ceil(512)); // stx_blocks
    put_timestamp(&mut bytes, 64, meta.accessed); // stx_atime
    put_timestamp(&mut bytes, 80, meta.created); // stx_btime
    put_timestamp(&mut bytes, 96, meta.created); // stx_ctime
    put_timestamp(&mut bytes, 112, meta.modified); // stx_mtime
    write_tracee_buf(pid, addr, &bytes)
}

fn put_u16(bytes: &mut [u8; 256], offset: usize, value: u16) {
    bytes[offset..offset + 2].copy_from_slice(&value.to_ne_bytes());
}

fn put_u32(bytes: &mut [u8; 256], offset: usize, value: u32) {
    bytes[offset..offset + 4].copy_from_slice(&value.to_ne_bytes());
}

fn put_u64(bytes: &mut [u8; 256], offset: usize, value: u64) {
    bytes[offset..offset + 8].copy_from_slice(&value.to_ne_bytes());
}

fn put_i64(bytes: &mut [u8; 256], offset: usize, value: i64) {
    bytes[offset..offset + 8].copy_from_slice(&value.to_ne_bytes());
}

/// Write a `struct statx_timestamp`: seconds, nanoseconds, reserved.
fn put_timestamp(bytes: &mut [u8; 256], offset: usize, time: Option<std::time::SystemTime>) {
    put_i64(bytes, offset, stat_seconds(time));
    put_u32(bytes, offset + 8, stat_nanoseconds(time));
    put_u32(bytes, offset + 12, 0);
}

/// Write a NUL-terminated string to the tracee's memory.
///
/// # Errors
///
/// Returns an error if the memory write fails.
pub fn write_tracee_string(pid: nix::unistd::Pid, addr: u64, s: &str) -> VfsResult<()> {
    let bytes = s.as_bytes();
    let mut buf = Vec::with_capacity(bytes.len() + 1);
    buf.extend_from_slice(bytes);
    buf.push(0); // NUL terminator
    write_tracee_buf(pid, addr, &buf)
}
