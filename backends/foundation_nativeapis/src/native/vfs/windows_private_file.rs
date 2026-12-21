//! Create and recognize native entries whose discretionary access belongs to the owner.

use std::fs::File;
use std::io;
use std::os::windows::ffi::OsStrExt as _;
use std::os::windows::fs::{MetadataExt as _, OpenOptionsExt as _};
use std::os::windows::io::{AsRawHandle as _, FromRawHandle as _};
use std::path::Path;
use std::ptr::{null_mut, NonNull};

use windows_sys::Win32::Foundation::{
    LocalFree, GENERIC_READ, GENERIC_WRITE, INVALID_HANDLE_VALUE,
};
use windows_sys::Win32::Security::Authorization::{
    ConvertStringSecurityDescriptorToSecurityDescriptorW, GetSecurityInfo, SDDL_REVISION_1,
    SE_FILE_OBJECT,
};
use windows_sys::Win32::Security::{
    AclSizeInformation, GetAce, GetAclInformation, GetSecurityDescriptorControl, IsWellKnownSid,
    WinCreatorOwnerRightsSid, ACCESS_ALLOWED_ACE, ACE_HEADER, ACL, ACL_SIZE_INFORMATION,
    CONTAINER_INHERIT_ACE, DACL_SECURITY_INFORMATION, OBJECT_INHERIT_ACE, PSECURITY_DESCRIPTOR,
    SECURITY_ATTRIBUTES, SE_DACL_PROTECTED, SID,
};
use windows_sys::Win32::Storage::FileSystem::{
    CreateDirectoryW, CreateFileW, CREATE_NEW, FILE_ATTRIBUTE_NORMAL, FILE_ATTRIBUTE_REPARSE_POINT,
    FILE_FLAG_BACKUP_SEMANTICS, FILE_FLAG_OPEN_REPARSE_POINT, FILE_SHARE_DELETE, FILE_SHARE_READ,
    FILE_SHARE_WRITE,
};

use windows_sys::Win32::System::SystemServices::ACCESS_ALLOWED_ACE_TYPE;

struct Descriptor(PSECURITY_DESCRIPTOR);

impl Drop for Descriptor {
    fn drop(&mut self) {
        // SAFETY: Both descriptor APIs return LocalAlloc storage.
        unsafe { LocalFree(self.0) };
    }
}

fn path_name(path: &Path) -> io::Result<Vec<u16>> {
    let mut name: Vec<u16> = path.as_os_str().encode_wide().collect();
    if name.contains(&0) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "file path contains a zero character",
        ));
    }
    name.push(0);
    Ok(name)
}

impl Descriptor {
    fn owner_only(rule: &str) -> io::Result<Self> {
        let rule: Vec<u16> = rule.encode_utf16().chain([0]).collect();
        let mut descriptor = Self(null_mut());
        // SAFETY: The rule is terminated and the pointer receives an owned descriptor.
        if unsafe {
            ConvertStringSecurityDescriptorToSecurityDescriptorW(
                rule.as_ptr(),
                SDDL_REVISION_1,
                &mut descriptor.0,
                null_mut(),
            )
        } == 0
        {
            return Err(io::Error::last_os_error());
        }
        Ok(descriptor)
    }

    fn attributes(&self) -> SECURITY_ATTRIBUTES {
        SECURITY_ATTRIBUTES {
            nLength: u32::try_from(std::mem::size_of::<SECURITY_ATTRIBUTES>())
                .expect("Windows structure fits in a DWORD"),
            lpSecurityDescriptor: self.0,
            bInheritHandle: 0,
        }
    }
}

pub(super) fn create(path: &Path) -> io::Result<File> {
    let name = path_name(path)?;
    let descriptor = Descriptor::owner_only("D:P(A;;FA;;;OW)")?;
    let attributes = descriptor.attributes();
    // SAFETY: The path is terminated and the descriptor outlives CreateFileW.
    let handle = unsafe {
        CreateFileW(
            name.as_ptr(),
            GENERIC_READ | GENERIC_WRITE,
            FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE,
            &attributes,
            CREATE_NEW,
            FILE_ATTRIBUTE_NORMAL,
            null_mut(),
        )
    };
    if handle == INVALID_HANDLE_VALUE {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: Successful CreateFileW returns a new, owned handle.
    let file = unsafe { File::from_raw_handle(handle) };
    let private = is_private(&file).and_then(|private| {
        if private {
            return Ok(());
        }
        Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            "the file system did not apply owner-only access",
        ))
    });
    if let Err(error) = private {
        drop(file);
        std::fs::remove_file(path)?;
        return Err(error);
    }
    Ok(file)
}

pub(super) fn create_directory(path: &Path) -> io::Result<()> {
    let name = path_name(path)?;
    let descriptor = Descriptor::owner_only("D:P(A;OICI;FA;;;OW)")?;
    let attributes = descriptor.attributes();
    // SAFETY: The path is terminated and the descriptor outlives CreateDirectoryW.
    if unsafe { CreateDirectoryW(name.as_ptr(), &attributes) } == 0 {
        return Err(io::Error::last_os_error());
    }
    let verified = (|| {
        let directory = std::fs::OpenOptions::new()
            .read(true)
            .custom_flags(FILE_FLAG_BACKUP_SEMANTICS | FILE_FLAG_OPEN_REPARSE_POINT)
            .open(path)?;
        let metadata = directory.metadata()?;
        if !metadata.is_dir()
            || metadata.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0
            || !has_private_dacl(&directory, Some(CONTAINER_INHERIT_ACE | OBJECT_INHERIT_ACE))?
        {
            return Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                "the file system did not apply owner-only directory access",
            ));
        }
        Ok(())
    })();
    if let Err(error) = verified {
        std::fs::remove_dir(path)?;
        return Err(error);
    }
    Ok(())
}

pub(super) fn is_private(file: &File) -> io::Result<bool> {
    has_private_dacl(file, None)
}

fn has_private_dacl(file: &File, expected_flags: Option<u32>) -> io::Result<bool> {
    let mut descriptor = Descriptor(null_mut());
    let mut dacl: *mut ACL = null_mut();
    // SAFETY: The handle is live and the descriptor owns the returned ACL.
    let status = unsafe {
        GetSecurityInfo(
            file.as_raw_handle(),
            SE_FILE_OBJECT,
            DACL_SECURITY_INFORMATION,
            null_mut(),
            null_mut(),
            &mut dacl,
            null_mut(),
            &mut descriptor.0,
        )
    };
    if status != 0 {
        return Err(io::Error::from_raw_os_error(
            i32::try_from(status).unwrap_or(i32::MAX),
        ));
    }
    let Some(dacl) = NonNull::new(dacl) else {
        return Ok(false);
    };
    let mut info = ACL_SIZE_INFORMATION {
        AceCount: 0,
        AclBytesInUse: 0,
        AclBytesFree: 0,
    };
    let info_size = u32::try_from(std::mem::size_of::<ACL_SIZE_INFORMATION>())
        .expect("Windows structure fits in a DWORD");
    // SAFETY: The descriptor keeps the ACL alive and the output buffer has the specified size.
    if unsafe {
        GetAclInformation(
            dacl.as_ptr(),
            std::ptr::from_mut(&mut info).cast(),
            info_size,
            AclSizeInformation,
        )
    } == 0
    {
        return Err(io::Error::last_os_error());
    }
    if info.AceCount != 1 {
        return Ok(false);
    }
    let mut control = 0;
    let mut revision = 0;
    // SAFETY: The descriptor and both output fields are live.
    if unsafe { GetSecurityDescriptorControl(descriptor.0, &mut control, &mut revision) } == 0 {
        return Err(io::Error::last_os_error());
    }
    if control & SE_DACL_PROTECTED == 0 {
        return Ok(false);
    }
    let mut ace = null_mut();
    // SAFETY: The ACL contains one entry and the pointer receives that entry.
    if unsafe { GetAce(dacl.as_ptr(), 0, &mut ace) } == 0 {
        return Err(io::Error::last_os_error());
    }
    let Some(entry) = NonNull::new(ace.cast::<ACE_HEADER>()) else {
        return Ok(false);
    };
    let sid_offset = std::mem::offset_of!(ACCESS_ALLOWED_ACE, SidStart);
    let entry_size = sid_offset + std::mem::size_of::<SID>();
    let offset = entry.as_ptr().addr().checked_sub(dacl.as_ptr().addr());
    if !offset.is_some_and(|offset| {
        offset >= std::mem::size_of::<ACL>()
            && offset.saturating_add(entry_size) <= info.AclBytesInUse as usize
            && entry.as_ptr().cast::<ACCESS_ALLOWED_ACE>().is_aligned()
    }) {
        return Ok(false);
    }
    // SAFETY: The entry is non-null, aligned, and within the owned ACL.
    let header = unsafe { entry.as_ref() };
    // The Owner Rights identifier has exactly one 32-bit subauthority.
    if u32::from(header.AceType) != ACCESS_ALLOWED_ACE_TYPE
        || usize::from(header.AceSize) != entry_size
        || expected_flags.is_some_and(|flags| u32::from(header.AceFlags) != flags)
    {
        return Ok(false);
    }
    // SAFETY: The type and size checks establish that the entry contains the SID bytes.
    let sid = unsafe { entry.as_ptr().cast::<u8>().add(sid_offset).cast::<SID>() };
    // SAFETY: The checked ACE layout aligns the SID and includes its count field.
    if unsafe { std::ptr::addr_of!((*sid).SubAuthorityCount).read() } != 1 {
        return Ok(false);
    }
    // SAFETY: The entry contains the complete SID with one subauthority.
    Ok(unsafe { IsWellKnownSid(sid.cast(), WinCreatorOwnerRightsSid) } != 0)
}
