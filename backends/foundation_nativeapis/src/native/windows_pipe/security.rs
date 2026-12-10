use std::{
    ffi::c_void,
    io,
    os::windows::io::{AsRawHandle as _, FromRawHandle as _, OwnedHandle, RawHandle},
    ptr::null_mut,
};

use windows_sys::Win32::{
    Foundation::{LocalFree, ERROR_INSUFFICIENT_BUFFER, ERROR_SUCCESS},
    Security::{
        Authorization::{
            ConvertSidToStringSidW, ConvertStringSecurityDescriptorToSecurityDescriptorW,
            GetSecurityInfo, SDDL_REVISION_1, SE_FILE_OBJECT,
        },
        GetTokenInformation, TokenUser, OWNER_SECURITY_INFORMATION, PSECURITY_DESCRIPTOR,
        SECURITY_ATTRIBUTES, TOKEN_QUERY, TOKEN_USER,
    },
    System::Threading::{GetCurrentProcess, OpenProcessToken},
};

struct LocalAllocation(*mut c_void);

impl Drop for LocalAllocation {
    fn drop(&mut self) {
        // SAFETY: This pointer was allocated by a Windows local allocation API.
        unsafe { LocalFree(self.0) };
    }
}

/// The current process account's security identifier (SID).
///
/// # Errors
/// Returns the Windows security error if the process token cannot be read.
pub fn current_account_sid() -> io::Result<String> {
    let mut token = null_mut();
    // SAFETY: The process pseudo-handle is valid and the output handle is writable.
    if unsafe { OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &raw mut token) } == 0 {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: OpenProcessToken created a handle owned by this caller.
    let token = unsafe { OwnedHandle::from_raw_handle(token) };
    let mut size = 0;
    // SAFETY: A zero-size call queries the required size without writing a payload.
    unsafe {
        GetTokenInformation(
            token.as_raw_handle(),
            TokenUser,
            null_mut(),
            0,
            &raw mut size,
        )
    };
    let cause = io::Error::last_os_error();
    if cause.raw_os_error() != Some(ERROR_INSUFFICIENT_BUFFER.cast_signed())
        || (size as usize) < size_of::<TOKEN_USER>()
    {
        return Err(cause);
    }
    // The token data contains aligned pointers and their storage follows the header.
    let words = (size as usize).div_ceil(size_of::<usize>());
    let mut buffer = vec![0usize; words];
    // SAFETY: The aligned output buffer is at least the size reported by Windows.
    let result = unsafe {
        GetTokenInformation(
            token.as_raw_handle(),
            TokenUser,
            buffer.as_mut_ptr().cast(),
            size,
            &raw mut size,
        )
    };
    if result == 0 {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: A successful TokenUser call initializes a TOKEN_USER header.
    sid_string(unsafe { (*buffer.as_ptr().cast::<TOKEN_USER>()).User.Sid })
}

pub(super) fn pipe_descriptor(account: &str) -> io::Result<PipeDescriptor> {
    let sddl: Vec<u16> = format!("O:{account}D:P(A;;GA;;;{account})")
        .encode_utf16()
        .chain([0])
        .collect();
    let mut descriptor = null_mut();
    // SAFETY: The input is terminated and the output pointer is writable.
    if unsafe {
        ConvertStringSecurityDescriptorToSecurityDescriptorW(
            sddl.as_ptr(),
            SDDL_REVISION_1,
            &raw mut descriptor,
            null_mut(),
        )
    } == 0
    {
        return Err(io::Error::last_os_error());
    }
    Ok(PipeDescriptor(LocalAllocation(descriptor)))
}

pub(super) struct PipeDescriptor(LocalAllocation);

impl PipeDescriptor {
    pub(super) fn attributes(&self) -> SECURITY_ATTRIBUTES {
        SECURITY_ATTRIBUTES {
            nLength: u32::try_from(size_of::<SECURITY_ATTRIBUTES>())
                .expect("security attributes fit"),
            lpSecurityDescriptor: self.0 .0,
            bInheritHandle: 0,
        }
    }
}

pub(super) fn verify_pipe_owner(handle: RawHandle, account: &str) -> io::Result<()> {
    let mut owner = null_mut();
    let mut descriptor: PSECURITY_DESCRIPTOR = null_mut();
    // SAFETY: The pipe handle is live. Windows returns both outputs in one owned allocation.
    let status = unsafe {
        GetSecurityInfo(
            handle,
            SE_FILE_OBJECT,
            OWNER_SECURITY_INFORMATION,
            &raw mut owner,
            null_mut(),
            null_mut(),
            null_mut(),
            &raw mut descriptor,
        )
    };
    if status != ERROR_SUCCESS {
        return Err(io::Error::from_raw_os_error(status.cast_signed()));
    }
    let _descriptor = LocalAllocation(descriptor);
    if owner.is_null() || sid_string(owner)? != account {
        return Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            "unexpected named pipe owner",
        ));
    }
    Ok(())
}

fn sid_string(sid: *mut c_void) -> io::Result<String> {
    let mut text = null_mut();
    // SAFETY: The input SID is live for this call and the output pointer is writable.
    if unsafe { ConvertSidToStringSidW(sid, &raw mut text) } == 0 {
        return Err(io::Error::last_os_error());
    }
    let _allocation = LocalAllocation(text.cast());
    let mut length = 0;
    // SAFETY: ConvertSidToStringSidW returns a terminated UTF-16 string.
    while unsafe { *text.add(length) } != 0 {
        length += 1;
    }
    // SAFETY: The allocation contains length UTF-16 code units before its terminator.
    let characters = unsafe { std::slice::from_raw_parts(text, length) };
    String::from_utf16(characters)
        .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))
}
