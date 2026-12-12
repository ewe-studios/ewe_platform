//! Interprocess communication on macOS uses Mach ports and the kqueue event queue.
//! Bootstrap services register and find the message bus.

use foundation_context::Ctx;
use foundation_core::type_uuid::TypeUuid;
use std::{
    ffi::CString,
    io, mem,
    ops::Range,
    os::unix::prelude::{AsRawFd, FromRawFd, OwnedFd},
    ptr, slice,
    sync::{
        mpsc,
        mpsc::{Receiver, Sender, TryRecvError},
        Arc, Once,
    },
    time::Duration,
};

use crate::ipc::{
    decode, util::Align4, version::version, version::Version, EndpointID, Error, Label, LabelOp,
    MemoryRegion, Message, MessageBox, Selector,
};

// MACH_PORT_TYPE_DEAD_NAME = 1 << (4 + 16)
const MACH_PORT_TYPE_DEAD_NAME: mach_sys::mach_port_type_t = 1 << (4 + 16);

mod mach_sys {
    #![allow(non_camel_case_types, non_upper_case_globals, dead_code)]

    pub type mach_port_t = u32;
    pub type mach_port_type_t = u32;
    pub type kern_return_t = i32;
    pub type vm_prot_t = i32;
    pub type vm_inherit_t = u32;
    pub type vm_address_t = usize;
    pub type vm_size_t = usize;
    pub type vm_offset_t = usize;
    pub type mach_msg_type_name_t = u32;
    pub type mach_msg_bits_t = u32;
    pub type mach_msg_size_t = u32;
    pub type mach_msg_id_t = i32;
    pub type mach_msg_timeout_t = u32;
    pub type mach_msg_option_t = i32;

    pub const KERN_SUCCESS: kern_return_t = 0;
    pub const MACH_PORT_RIGHT_RECEIVE: u32 = 1;
    pub const MACH_PORT_RIGHT_SEND: u32 = 0;
    pub const MACH_PORT_QLIMIT_MAX: u32 = 1024;
    pub const MACH_PORT_LIMITS_INFO: u32 = 1;
    pub const MACH_MSG_TYPE_PORT_SEND: u8 = 17;
    pub const MACH_MSG_TYPE_COPY_SEND: u8 = 19;
    pub const MACH_MSG_TYPE_MAKE_SEND: u8 = 20;
    pub const MACH_MSGH_BITS_COMPLEX: u32 = 0x8000_0000;
    pub const MACH_PORT_NULL: mach_port_t = 0;
    pub const MACH_MSG_PORT_DESCRIPTOR: u8 = 0;
    pub const MACH_SEND_MSG: i32 = 1;
    pub const MACH_RCV_MSG: i32 = 2;
    pub const MACH_RCV_LARGE: i32 = 4;
    pub const MACH_RCV_TIMEOUT: i32 = 0x100;
    pub const MACH_RCV_TOO_LARGE: kern_return_t = 0x1000_4004;
    pub const MACH_MSG_SUCCESS: kern_return_t = 0;
    pub const MACH_RCV_TIMED_OUT: kern_return_t = 0x1000_4003;
    pub const MACH_RCV_PORT_DIED: kern_return_t = 0x1000_4009;
    pub const MACH_SEND_NO_BUFFER: kern_return_t = 0x1000_000d;
    pub const BOOTSTRAP_SUCCESS: kern_return_t = 0;
    pub const BOOTSTRAP_UNKNOWN_SERVICE: kern_return_t = 1102;
    pub const BOOTSTRAP_NOT_PRIVILEGED: kern_return_t = 1100;
    pub const BOOTSTRAP_NAME_IN_USE: kern_return_t = 1101;
    pub const TASK_BOOTSTRAP_PORT: i32 = 4;
    pub const VM_FLAGS_ANYWHERE: i32 = 0x0001;
    pub const VM_PROT_READ: vm_prot_t = 0x01;
    pub const VM_PROT_WRITE: vm_prot_t = 0x02;
    pub const VM_PROT_DEFAULT: vm_prot_t = VM_PROT_READ | VM_PROT_WRITE;
    pub const MAP_MEM_NAMED_CREATE: vm_prot_t = 0x0002_0000;
    pub const VM_INHERIT_NONE: vm_inherit_t = 2;

    #[repr(C)]
    #[derive(Default)]
    pub struct mach_msg_header_t {
        pub bits: mach_msg_bits_t,
        pub size: mach_msg_size_t,
        pub remote_port: mach_port_t,
        pub local_port: mach_port_t,
        pub reserved: mach_msg_size_t,
        pub id: mach_msg_id_t,
    }

    #[repr(C)]
    #[derive(Default)]
    pub struct mach_msg_body_t {
        pub msgh_descriptor_count: mach_msg_size_t,
    }

    #[repr(C)]
    pub struct mach_msg_port_descriptor_t {
        pub name: mach_port_t,
        pub pad1: mach_msg_size_t,
        pub pad2: u16,
        pub disposition: u8,
        pub type_: u8,
    }

    #[repr(C)]
    pub struct mach_msg_trailer_t {
        pub msgh_trailer_type: u32,
        pub msgh_trailer_size: u32,
    }

    #[repr(C)]
    pub struct mach_port_limits_t {
        pub mpl_qlimit: u32,
    }

    extern "C" {
        pub static mut mach_task_self_: mach_port_t;
        pub static vm_page_mask: vm_size_t;

        pub fn mach_port_allocate(
            task: mach_port_t,
            right: u32,
            name: *mut mach_port_t,
        ) -> kern_return_t;
        pub fn mach_port_insert_right(
            task: mach_port_t,
            port: mach_port_t,
            name: mach_port_t,
            disposition: mach_msg_type_name_t,
        ) -> kern_return_t;
        pub fn mach_port_set_attributes(
            task: mach_port_t,
            port: mach_port_t,
            flavor: u32,
            info: *mut mach_port_limits_t,
            count: u32,
        ) -> kern_return_t;
        pub fn mach_port_mod_refs(
            task: mach_port_t,
            name: mach_port_t,
            right: u32,
            delta: i32,
        ) -> kern_return_t;
        pub fn mach_port_deallocate(task: mach_port_t, name: mach_port_t) -> kern_return_t;
        pub fn mach_port_type(
            task: mach_port_t,
            name: mach_port_t,
            type_: *mut mach_port_type_t,
        ) -> kern_return_t;
        pub fn mach_msg(
            msg: *mut mach_msg_header_t,
            option: mach_msg_option_t,
            send_size: mach_msg_size_t,
            rcv_size: mach_msg_size_t,
            rcv_name: mach_port_t,
            timeout: mach_msg_timeout_t,
            notify: mach_port_t,
        ) -> kern_return_t;
        pub fn mach_msg_send(msg: *mut mach_msg_header_t) -> kern_return_t;
        pub fn mach_msg_destroy(msg: *mut mach_msg_header_t);
        pub fn mach_make_memory_entry_64(
            task: mach_port_t,
            size: *mut u64,
            offset: u64,
            protection: vm_prot_t,
            object_handle: *mut mach_port_t,
            parent_handle: mach_port_t,
        ) -> kern_return_t;
        pub fn vm_map(
            task: mach_port_t,
            address: *mut vm_address_t,
            size: vm_size_t,
            mask: vm_address_t,
            flags: i32,
            object: mach_port_t,
            offset: vm_offset_t,
            copy: u32,
            cur_protection: vm_prot_t,
            max_protection: vm_prot_t,
            inheritance: vm_inherit_t,
        ) -> kern_return_t;
        pub fn vm_deallocate(
            task: mach_port_t,
            address: vm_address_t,
            size: vm_size_t,
        ) -> kern_return_t;
        pub fn bootstrap_look_up(
            bs: mach_port_t,
            service_name: *const i8,
            service_port: *mut mach_port_t,
        ) -> kern_return_t;
        pub fn bootstrap_register(
            bs: mach_port_t,
            service_name: *const i8,
            service_port: mach_port_t,
        ) -> kern_return_t;
        pub fn bootstrap_parent(bs: mach_port_t, parent: *mut mach_port_t) -> kern_return_t;
        pub fn task_get_special_port(
            task: mach_port_t,
            which: i32,
            port: *mut mach_port_t,
        ) -> kern_return_t;
    }

    #[inline]
    pub unsafe fn mach_task_self() -> mach_port_t {
        mach_task_self_
    }
}

/// Mach port wrapper.
#[derive(Debug, Eq, PartialEq, Hash)]
pub struct MachPort {
    port: mach_sys::mach_port_t,
    receive_right: bool,
}

impl MachPort {
    /// Duplicate this port by adding a send right reference.
    ///
    /// # Errors
    ///
    /// Returns the operating system error when the reference cannot be added.
    pub fn duplicate(&self) -> io::Result<Self> {
        unsafe {
            let r = mach_sys::mach_port_mod_refs(
                mach_sys::mach_task_self(),
                self.as_raw(),
                mach_sys::MACH_PORT_RIGHT_SEND,
                1,
            );
            if r != mach_sys::KERN_SUCCESS {
                return Err(io::Error::other("mach_port_mod_refs"));
            }
            Ok(Self::from_raw(self.as_raw()))
        }
    }

    /// Take ownership of a Mach port send right.
    ///
    /// # Safety
    /// The caller must own a send right for this port in the current task.
    #[must_use]
    pub unsafe fn from_raw(port: mach_sys::mach_port_t) -> Self {
        Self {
            port,
            receive_right: false,
        }
    }

    /// Transfer this wrapper’s Mach port rights to the caller.
    ///
    /// # Safety
    /// The caller must release or transfer every right owned by this wrapper.
    #[must_use]
    pub unsafe fn into_raw(self) -> mach_sys::mach_port_t {
        let raw = self.as_raw();
        mem::forget(self);
        raw
    }

    #[must_use]
    pub fn as_raw(&self) -> mach_sys::mach_port_t {
        self.port
    }
}

impl Drop for MachPort {
    fn drop(&mut self) {
        unsafe {
            if self.receive_right {
                mach_sys::mach_port_mod_refs(
                    mach_sys::mach_task_self(),
                    self.as_raw(),
                    mach_sys::MACH_PORT_RIGHT_RECEIVE,
                    -1,
                );
            }
            mach_sys::mach_port_deallocate(mach_sys::mach_task_self(), self.as_raw());
        }
    }
}

pub type Object = MachPort;

#[derive(Debug, PartialEq)]
pub struct Remote {
    port: MachPort,
}

impl Remote {
    #[must_use]
    pub fn new(fd: MachPort) -> Self {
        Self { port: fd }
    }

    #[must_use]
    pub fn lock(&self) -> RemoteLock<'_> {
        RemoteLock { port: &self.port }
    }

    #[must_use]
    pub fn is_dead(&self) -> bool {
        let mut ty = 0;
        unsafe {
            let r = mach_sys::mach_port_type(
                mach_sys::mach_task_self(),
                self.port.as_raw(),
                &raw mut ty,
            );
            if r != mach_sys::KERN_SUCCESS {
                return true;
            }
        }
        ty & MACH_PORT_TYPE_DEAD_NAME != 0
    }
}

pub struct RemoteLock<'a> {
    port: &'a MachPort,
}

impl RemoteLock<'_> {
    #[must_use]
    pub fn as_raw(&self) -> mach_sys::mach_port_t {
        self.port.as_raw()
    }
}

/// Bootstrap port cache.
static mut BOOTSTRAP_PORT_ROOT: mach_sys::mach_port_t = 0;
static INIT: Once = Once::new();

unsafe fn init() {
    INIT.call_once(|| {
        let mut up = 0;
        let mut r = mach_sys::task_get_special_port(
            mach_sys::mach_task_self(),
            mach_sys::TASK_BOOTSTRAP_PORT,
            ptr::addr_of_mut!(BOOTSTRAP_PORT_ROOT),
        );
        assert_eq!(r, mach_sys::BOOTSTRAP_SUCCESS);

        loop {
            r = mach_sys::bootstrap_parent(BOOTSTRAP_PORT_ROOT, &raw mut up);
            if r != mach_sys::BOOTSTRAP_SUCCESS {
                break;
            }
            if BOOTSTRAP_PORT_ROOT == up {
                break;
            }
            BOOTSTRAP_PORT_ROOT = up;
        }
    });
}

fn get_bootstrap_port_root() -> mach_sys::mach_port_t {
    unsafe {
        init();
        BOOTSTRAP_PORT_ROOT
    }
}

pub(crate) fn look_up(
    identifier: &str,
    label: Label,
    token: String,
    im: Arc<IoMultiplexing>,
    ctx: &Ctx,
) -> Result<(IoHub, Remote, EndpointID), Error> {
    let identifier = CString::new(identifier).unwrap();
    let mut remote: mach_sys::mach_port_t = 0;

    unsafe {
        let r = mach_sys::bootstrap_look_up(
            get_bootstrap_port_root(),
            identifier.as_ptr(),
            &raw mut remote,
        );

        match r {
            mach_sys::BOOTSTRAP_SUCCESS if remote > 0 => {
                let remote = Remote {
                    port: MachPort::from_raw(remote),
                };
                let local = MachPort::with_receive_right();

                let mut msg = Message::new(
                    Selector::unicast(LabelOp::True),
                    crate::ipc::ConnectMessage {
                        version: version(),
                        token,
                        label,
                    },
                );
                msg.objects
                    .push(local.duplicate().map_err(|_| Error::Unknown)?);
                let mut encoded_msg = msg.into_encoded();
                encoded_msg.send(&remote)?;

                let mut io_hub: IoHub = IoHub::for_endpoint(local, im);
                let encoded_msg = io_hub.recv(Some(Duration::from_secs(2)), Some(&remote), ctx)?;
                let ack = crate::ipc::ConnectMessageAck::decode(
                    encoded_msg.selector.uuid,
                    encoded_msg.payload(),
                )?;

                match ack {
                    crate::ipc::ConnectMessageAck::Ok(endpoint_id) => {
                        Ok((io_hub, remote, endpoint_id))
                    }
                    crate::ipc::ConnectMessageAck::ErrVersion(v) => {
                        Err(Error::VersionMismatch(v, None))
                    }
                    crate::ipc::ConnectMessageAck::ErrToken => Err(Error::TokenMismatch),
                }
            }
            mach_sys::BOOTSTRAP_UNKNOWN_SERVICE => Err(Error::IdentifierNotInUse),
            mach_sys::BOOTSTRAP_NOT_PRIVILEGED => Err(Error::PermissionDenied),
            _ => Err(Error::Unknown),
        }
    }
}

pub(crate) fn register(
    identifier: &str,
    im: Arc<IoMultiplexing>,
    ctx: &Ctx,
) -> Result<(IoHub, Sender<EncodedMessage>, EndpointID), Error> {
    let identifier = CString::new(identifier).unwrap();
    let endpoint_id = EndpointID::new(
        ctx.require_env()
            .map_err(|error| Error::Entropy(error.to_string()))?
            .entropy()
            .as_ref(),
    )?;
    let local = MachPort::with_receive_right();
    unsafe {
        let r = mach_sys::bootstrap_register(
            get_bootstrap_port_root(),
            identifier.as_ptr(),
            local.as_raw(),
        );

        match r {
            mach_sys::BOOTSTRAP_SUCCESS => {
                let (bus_sender, bus_receiver) = mpsc::channel();
                Ok((
                    IoHub::for_bus_controller(local, bus_receiver, im),
                    bus_sender,
                    endpoint_id,
                ))
            }
            mach_sys::BOOTSTRAP_NAME_IN_USE => Err(Error::IdentifierInUse),
            mach_sys::BOOTSTRAP_NOT_PRIVILEGED => Err(Error::PermissionDenied),
            _ => Err(Error::Unknown),
        }
    }
}

impl MachPort {
    fn with_receive_right() -> Self {
        let mut local = 0;
        unsafe {
            let mut r = mach_sys::mach_port_allocate(
                mach_sys::mach_task_self(),
                mach_sys::MACH_PORT_RIGHT_RECEIVE,
                &raw mut local,
            );
            assert_eq!(r, mach_sys::KERN_SUCCESS);

            r = mach_sys::mach_port_insert_right(
                mach_sys::mach_task_self(),
                local,
                local,
                u32::from(mach_sys::MACH_MSG_TYPE_MAKE_SEND),
            );
            assert_eq!(r, mach_sys::KERN_SUCCESS);

            let mut limits = mach_sys::mach_port_limits_t {
                mpl_qlimit: mach_sys::MACH_PORT_QLIMIT_MAX,
            };
            r = mach_sys::mach_port_set_attributes(
                mach_sys::mach_task_self(),
                local,
                mach_sys::MACH_PORT_LIMITS_INFO,
                &raw mut limits,
                1,
            );
            assert_eq!(r, mach_sys::KERN_SUCCESS);

            Self {
                port: local,
                receive_right: true,
            }
        }
    }
}

// Pipe state machine for mach port reading
#[derive(Debug, Copy, Clone, Eq, PartialEq)]
enum PipeStatus {
    Readable,
    Pending,
    Offline,
}

struct Pipe {
    port: MachPort,
    status: PipeStatus,
}

impl Pipe {
    fn new(port: MachPort) -> Self {
        Self {
            port,
            status: PipeStatus::Readable,
        }
    }

    fn read(&mut self) -> Option<Vec<u32>> {
        if self.status != PipeStatus::Readable {
            return None;
        }

        let trailer_size = mem::size_of::<mach_sys::mach_msg_trailer_t>();
        let mut mach_msg = vec![0; word_count(mem::size_of::<BaseMessage>() + trailer_size + 64)];
        let option = mach_sys::MACH_RCV_MSG | mach_sys::MACH_RCV_LARGE | mach_sys::MACH_RCV_TIMEOUT;
        loop {
            let header = mach_msg.as_mut_ptr().cast::<mach_sys::mach_msg_header_t>();
            let Ok(receive_size) = u32::try_from(mem::size_of_val(mach_msg.as_slice())) else {
                self.status = PipeStatus::Offline;
                return None;
            };
            // The word buffer is initialized, aligned, and large enough for the header.
            let status = unsafe {
                header.write(mach_sys::mach_msg_header_t::default());
                mach_sys::mach_msg(
                    header,
                    option,
                    0,
                    receive_size,
                    self.port.as_raw(),
                    0,
                    mach_sys::MACH_PORT_NULL,
                )
            };
            match status {
                mach_sys::MACH_RCV_TOO_LARGE => {
                    let size = unsafe { (*header).size } as usize + trailer_size;
                    mach_msg.resize(word_count(size), 0);
                }
                mach_sys::MACH_MSG_SUCCESS => return Some(mach_msg),
                mach_sys::MACH_RCV_TIMED_OUT => {
                    self.status = PipeStatus::Pending;
                    return None;
                }
                _ => {
                    self.status = PipeStatus::Offline;
                    return None;
                }
            }
        }
    }
}

fn word_count(bytes: usize) -> usize {
    bytes.div_ceil(mem::size_of::<u32>())
}

#[repr(C)]
#[derive(Default)]
struct BaseMessage {
    header: mach_sys::mach_msg_header_t,
    body: mach_sys::mach_msg_body_t,
}

pub(crate) struct EncodedMessage {
    pub selector: Selector,
    payload_range: Range<usize>,
    mach_msg: Vec<u32>,
    pub objects: Vec<MachPort>,
    pub memory_regions: Vec<MemoryRegion>,
}

impl EncodedMessage {
    pub(crate) fn payload(&self) -> &[u8] {
        // The message owns initialized words. The range points into those bytes.
        let bytes = unsafe {
            slice::from_raw_parts(
                self.mach_msg.as_ptr().cast::<u8>(),
                mem::size_of_val(self.mach_msg.as_slice()),
            )
        };
        &bytes[self.payload_range.clone()]
    }

    pub fn extract_remote(&mut self) -> Option<Remote> {
        debug_assert_eq!(
            self.selector.uuid,
            <crate::ipc::ConnectMessage as TypeUuid>::UUID
        );
        let reply = self.objects.pop()?;
        Some(Remote { port: reply })
    }

    pub fn send(&mut self, remote: &Remote) -> Result<(), Error> {
        unsafe {
            let header_ptr = self
                .mach_msg
                .as_mut_ptr()
                .cast::<mach_sys::mach_msg_header_t>();
            let header = &mut *header_ptr;
            // The kernel rewrites the receive header. Set the outgoing send rights.
            header.bits = mach_msgh_bits_set(
                mach_sys::MACH_MSG_TYPE_COPY_SEND,
                0,
                0,
                header.bits & mach_sys::MACH_MSGH_BITS_COMPLEX,
            );
            header.remote_port = remote.port.as_raw();
            header.local_port = mach_sys::MACH_PORT_NULL;
            header.reserved = 0;

            for r in &self.memory_regions {
                let _ = r.ref_count_inner(1);
            }

            loop {
                let r = mach_sys::mach_msg_send(header_ptr);
                if r == mach_sys::MACH_MSG_SUCCESS {
                    break Ok(());
                } else if r == mach_sys::MACH_SEND_NO_BUFFER {
                    std::thread::sleep(Duration::from_millis(200));
                } else {
                    for r in &self.memory_regions {
                        let _ = r.ref_count_inner(-1);
                    }
                    break if remote.is_dead() {
                        Err(Error::Disconnect)
                    } else {
                        Err(Error::Unknown)
                    };
                }
            }
        }
    }

    fn new(mut mach_msg: Vec<u32>) -> Result<Self, Error> {
        let invalid_message = || io::Error::new(io::ErrorKind::InvalidData, "invalid Mach message");
        let base_size = mem::size_of::<BaseMessage>();
        let valid_len = mem::size_of_val(mach_msg.as_slice());
        if valid_len < base_size {
            return Err(invalid_message().into());
        }

        // The kernel fills the aligned word buffer. All Mach header fields are integers.
        let base = unsafe { &*mach_msg.as_ptr().cast::<BaseMessage>() };
        let msg_size = base.header.size as usize;
        let has_descriptors = base.header.bits & mach_sys::MACH_MSGH_BITS_COMPLEX != 0;
        let count = base.body.msgh_descriptor_count as usize;
        let descriptor_size = mem::size_of::<mach_sys::mach_msg_port_descriptor_t>();
        let data_start = base_size + count * descriptor_size;
        if msg_size > valid_len {
            return Err(invalid_message().into());
        }
        if data_start > msg_size || (!has_descriptors && count != 0) {
            // Return the rights of a kernel-delivered message we cannot decode.
            unsafe { mach_sys::mach_msg_destroy(mach_msg.as_mut_ptr().cast()) };
            return Err(invalid_message().into());
        }

        let descriptors = unsafe {
            slice::from_raw_parts_mut(
                mach_msg
                    .as_mut_ptr()
                    .add(word_count(base_size))
                    .cast::<mach_sys::mach_msg_port_descriptor_t>(),
                count,
            )
        };
        if descriptors.iter().any(|descriptor| {
            descriptor.type_ != mach_sys::MACH_MSG_PORT_DESCRIPTOR
                || descriptor.disposition != mach_sys::MACH_MSG_TYPE_PORT_SEND
        }) {
            unsafe { mach_sys::mach_msg_destroy(mach_msg.as_mut_ptr().cast()) };
            return Err(invalid_message().into());
        }
        let mut objects = Vec::with_capacity(count);
        for descriptor in descriptors {
            objects.push(unsafe { MachPort::from_raw(descriptor.name) });
            // Forwarding the message must keep the wrapper's send right owned.
            descriptor.disposition = mach_sys::MACH_MSG_TYPE_COPY_SEND;
        }

        // The message buffer includes the header and the entire payload.
        let data = unsafe {
            slice::from_raw_parts(
                mach_msg.as_ptr().cast::<u8>().add(data_start),
                msg_size - data_start,
            )
        };
        let [magic, major, minor, patch]: [u8; 4] = read_word(data, 0)?;
        let remote_version = Version::from_parts(major, minor, patch);
        if magic != 0xFF {
            return Err(Error::VersionMismatch(Version::new(), None));
        }
        if !version().compatible(remote_version) {
            return Err(Error::VersionMismatch(remote_version, None));
        }

        let selector_size = u32::from_ne_bytes(read_word(data, 4)?) as usize;
        let selector_bytes = data.get(8..8 + selector_size).ok_or_else(invalid_message)?;
        let selector: Selector = decode(selector_bytes)?;

        let first_region = objects
            .len()
            .checked_sub(usize::from(selector.memory_region_count))
            .ok_or_else(invalid_message)?;
        let memory_regions = objects
            .drain(first_region..)
            .map(|obj| {
                let r = MemoryRegion::from_object(obj);
                let _ = r.ref_count_inner(-1);
                r
            })
            .collect();

        let payload_offset = 8 + selector_size.align4();
        let payload_size = u32::from_ne_bytes(read_word(data, payload_offset)?) as usize;
        let payload_start = payload_offset + 4;
        data.get(payload_start..payload_start + payload_size)
            .ok_or_else(invalid_message)?;
        let payload_start = data_start + payload_start;
        Ok(Self {
            selector,
            payload_range: payload_start..payload_start + payload_size,
            mach_msg,
            objects,
            memory_regions,
        })
    }
}

fn read_word(data: &[u8], offset: usize) -> io::Result<[u8; 4]> {
    data.get(offset..offset + 4)
        .and_then(|bytes| bytes.try_into().ok())
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "incomplete Mach message word"))
}

fn wire_len(size: usize) -> u32 {
    u32::try_from(size).expect("Mach message size must fit in 32 bits")
}

#[inline]
fn mach_msgh_bits_set(remote: u8, local: u8, _voucher: u8, other: u32) -> u32 {
    (u32::from(remote) & 0x1f) | ((u32::from(local) & 0x1f) << 8) | other
}

impl<T: MessageBox> Message<T> {
    fn encode_inner(&self) -> (Range<usize>, Vec<u32>) {
        let selector_data =
            bincode::serde::encode_to_vec(&self.selector, bincode::config::standard())
                .expect("selector encode");
        let payload_data = self.payload.encode().expect("payload encode");

        let object_count = self.objects.len() + self.memory_regions.len();
        let descriptor_size = mem::size_of::<mach_sys::mach_msg_port_descriptor_t>();
        let data_start = mem::size_of::<BaseMessage>() + object_count * descriptor_size;
        let payload_offset = data_start + 8 + selector_data.len().align4();
        let payload_start = payload_offset + 4;
        let total = payload_start + payload_data.len().align4();
        let size = wire_len(total);
        let mut buf = vec![0_u32; word_count(total)];
        let base = BaseMessage {
            header: mach_sys::mach_msg_header_t {
                bits: mach_msgh_bits_set(
                    mach_sys::MACH_MSG_TYPE_COPY_SEND,
                    0,
                    0,
                    if object_count == 0 {
                        0
                    } else {
                        mach_sys::MACH_MSGH_BITS_COMPLEX
                    },
                ),
                size,
                ..Default::default()
            },
            body: mach_sys::mach_msg_body_t {
                msgh_descriptor_count: wire_len(object_count),
            },
        };

        // The buffer is aligned for the Mach header and the following port descriptors.
        unsafe {
            let base_ptr = buf.as_mut_ptr().cast::<BaseMessage>();
            base_ptr.write(base);
            let desc_ptr = base_ptr
                .add(1)
                .cast::<mach_sys::mach_msg_port_descriptor_t>();
            let objects = self
                .objects
                .iter()
                .chain(self.memory_regions.iter().map(MemoryRegion::object));
            for (index, object) in objects.enumerate() {
                desc_ptr
                    .add(index)
                    .write(mach_sys::mach_msg_port_descriptor_t {
                        name: object.as_raw(),
                        pad1: 0,
                        pad2: 0,
                        disposition: mach_sys::MACH_MSG_TYPE_COPY_SEND,
                        type_: mach_sys::MACH_MSG_PORT_DESCRIPTOR,
                    });
            }
        }

        // The buffer is initialized. Byte slices preserve the wire format and its padding.
        let bytes = unsafe { slice::from_raw_parts_mut(buf.as_mut_ptr().cast::<u8>(), total) };
        let v = version();
        bytes[data_start..data_start + 4].copy_from_slice(&[0xFF, v.major(), v.minor(), v.patch()]);
        bytes[data_start + 4..data_start + 8]
            .copy_from_slice(&wire_len(selector_data.len()).to_ne_bytes());
        bytes[data_start + 8..data_start + 8 + selector_data.len()].copy_from_slice(&selector_data);
        bytes[payload_offset..payload_start]
            .copy_from_slice(&wire_len(payload_data.len()).to_ne_bytes());
        let payload = payload_start..payload_start + payload_data.len();
        bytes[payload.clone()].copy_from_slice(&payload_data);
        (payload, buf)
    }

    pub(crate) fn into_encoded(mut self) -> EncodedMessage {
        self.selector.memory_region_count = u16::try_from(self.memory_regions.len())
            .expect("a Mach message carries at most 65535 memory regions");
        let (payload_range, mach_msg) = self.encode_inner();
        EncodedMessage {
            selector: self.selector,
            payload_range,
            mach_msg,
            objects: self.objects,
            memory_regions: self.memory_regions,
        }
    }
}

pub(crate) struct IoHub {
    local: Option<Pipe>,
    bus_receiver: Option<Receiver<EncodedMessage>>,
    im: Arc<IoMultiplexing>,
    in_buffer: Vec<libc::kevent>,
}

// The only non-Send member is `in_buffer`, a private scratch buffer for
// `kevent()` results. The kernel fills it through `&mut self`; it is never
// shared. Mach ports, the mpsc receiver and the kqueue fd are all thread-safe.
unsafe impl Send for IoHub {}

impl IoHub {
    fn for_bus_controller(
        local: MachPort,
        bus_receiver: Receiver<EncodedMessage>,
        im: Arc<IoMultiplexing>,
    ) -> Self {
        im.register_mach_port(&local);
        Self {
            local: Some(Pipe::new(local)),
            bus_receiver: Some(bus_receiver),
            im,
            in_buffer: Vec::with_capacity(2),
        }
    }

    fn for_endpoint(local: MachPort, im: Arc<IoMultiplexing>) -> Self {
        im.register_mach_port(&local);
        Self {
            local: Some(Pipe::new(local)),
            bus_receiver: None,
            im,
            in_buffer: Vec::with_capacity(2),
        }
    }

    pub fn recv(
        &mut self,
        timeout: Option<Duration>,
        remote: Option<&Remote>,
        ctx: &Ctx,
    ) -> Result<EncodedMessage, Error> {
        let end = timeout.map(|timeout| ctx.clock().now() + timeout);
        loop {
            if let Some(bus_receiver) = &self.bus_receiver {
                match bus_receiver.try_recv() {
                    Ok(message) => break Ok(message),
                    Err(TryRecvError::Empty) => {}
                    Err(TryRecvError::Disconnected) => {
                        self.bus_receiver = None;
                    }
                }
            }

            if let Some(local) = &mut self.local {
                match local.read() {
                    Some(mach_msg) => break EncodedMessage::new(mach_msg),
                    None => match local.status {
                        PipeStatus::Pending => {
                            if let Some(remote) = remote {
                                if remote.is_dead() {
                                    self.local = None;
                                }
                            }
                        }
                        PipeStatus::Offline => self.local = None,
                        PipeStatus::Readable => unreachable!(),
                    },
                }
            }

            if self.bus_receiver.is_none() && self.local.is_none() {
                break Err(Error::Disconnect);
            }

            self.im
                .wait(&mut self.in_buffer, Some(Duration::from_millis(200)));

            if self.in_buffer.is_empty() {
                if let Some(end) = end {
                    if ctx.clock().now() > end {
                        break Err(Error::Timeout);
                    }
                }
                continue;
            }

            if let Some(local) = &mut self.local {
                if self
                    .in_buffer
                    .drain(..)
                    .any(|i| i.ident == local.port.as_raw() as usize)
                {
                    local.status = PipeStatus::Readable;
                }
            }
        }
    }

    pub fn io_multiplexing(&self) -> Arc<IoMultiplexing> {
        self.im.clone()
    }
}

pub(crate) struct IoMultiplexing {
    fd: OwnedFd,
    pub(crate) waker: usize,
}

impl IoMultiplexing {
    pub fn new() -> Self {
        unsafe {
            let fd = libc::kqueue();
            assert_ne!(fd, -1);
            let fd = OwnedFd::from_raw_fd(fd);

            let event = libc::kevent {
                ident: 2887,
                filter: libc::EVFILT_USER,
                flags: libc::EV_ADD | libc::EV_CLEAR,
                fflags: 0,
                data: 0,
                udata: ptr::null_mut(),
            };
            let r = libc::kevent(
                fd.as_raw_fd(),
                &raw const event,
                1,
                ptr::null_mut(),
                0,
                ptr::null(),
            );
            assert_ne!(r, -1);

            Self {
                fd,
                waker: event.ident,
            }
        }
    }

    fn register_mach_port(&self, mach_port: &MachPort) {
        unsafe {
            let event = libc::kevent {
                ident: mach_port.as_raw() as _,
                filter: libc::EVFILT_MACHPORT,
                flags: libc::EV_ADD | libc::EV_RECEIPT,
                fflags: 0,
                data: 0,
                udata: ptr::null_mut(),
            };
            libc::kevent(
                self.fd.as_raw_fd(),
                &raw const event,
                1,
                ptr::null_mut(),
                0,
                ptr::null(),
            );
        }
    }

    fn wait(&self, receiver: &mut Vec<libc::kevent>, timeout: Option<Duration>) {
        let mut tmout = libc::timespec {
            tv_sec: 0,
            tv_nsec: 0,
        };
        if let Some(timeout) = timeout {
            tmout.tv_sec = i64::try_from(timeout.as_secs()).unwrap_or(i64::MAX);
            tmout.tv_nsec = i64::from(timeout.subsec_nanos());
        }
        unsafe {
            let n = libc::kevent(
                self.fd.as_raw_fd(),
                ptr::null(),
                0,
                receiver.as_mut_ptr(),
                i32::try_from(receiver.capacity()).unwrap_or(i32::MAX),
                if timeout.is_some() {
                    &raw const tmout
                } else {
                    ptr::null()
                },
            );
            if let Ok(count) = usize::try_from(n) {
                receiver.set_len(count);
            } else {
                receiver.clear();
            }
        }
    }

    pub fn wake(&self) {
        unsafe {
            let event = libc::kevent {
                ident: self.waker,
                filter: libc::EVFILT_USER,
                flags: 0,
                fflags: libc::NOTE_TRIGGER,
                data: 0,
                udata: ptr::null_mut(),
            };
            libc::kevent(
                self.fd.as_raw_fd(),
                &raw const event,
                1,
                ptr::null_mut(),
                0,
                ptr::null(),
            );
        }
    }
}

// MemoryRegion: macOS uses mach_make_memory_entry_64 + vm_map
impl MemoryRegion {
    pub(crate) fn obj_new(size: usize) -> Option<Object> {
        let mut port = 0;
        let mut alloc_size = size as u64;
        unsafe {
            let r = mach_sys::mach_make_memory_entry_64(
                mach_sys::mach_task_self(),
                &raw mut alloc_size,
                0,
                mach_sys::MAP_MEM_NAMED_CREATE | mach_sys::VM_PROT_DEFAULT,
                &raw mut port,
                mach_sys::MACH_PORT_NULL,
            );
            if r != mach_sys::KERN_SUCCESS || alloc_size < size as u64 {
                return None;
            }
            Some(Object::from_raw(port))
        }
    }
}

impl crate::ipc::platform::MappedRegion {
    pub(crate) fn map(
        obj: &Object,
        aligned_offset: usize,
        aligned_size: usize,
    ) -> Result<*mut u8, Error> {
        let mut address = 0;
        let r = unsafe {
            mach_sys::vm_map(
                mach_sys::mach_task_self(),
                &raw mut address,
                aligned_size,
                0,
                mach_sys::VM_FLAGS_ANYWHERE,
                obj.as_raw(),
                aligned_offset,
                0,
                mach_sys::VM_PROT_DEFAULT,
                mach_sys::VM_PROT_DEFAULT,
                mach_sys::VM_INHERIT_NONE,
            )
        };
        if r == mach_sys::KERN_SUCCESS {
            Ok(address as *mut u8)
        } else {
            Err(Error::MemoryRegionMapping)
        }
    }

    pub(crate) fn unmap(addr: *mut u8, len: usize) {
        unsafe {
            mach_sys::vm_deallocate(mach_sys::mach_task_self(), addr as _, len);
        }
    }
}

pub(crate) fn page_mask() -> usize {
    unsafe { mach_sys::vm_page_mask }
}
