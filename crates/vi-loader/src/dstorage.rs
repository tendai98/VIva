//! DirectStorage (`XCRDAPI.dll`) for Linux: factory, files, status arrays,
//! queues, and request execution over POSIX file I/O.
//!
//! This is a first slice: uncompressed and zlib reads work; BCPack requests
//! are reported as not implemented until `larp-formats` is wired in.

use std::ffi::c_void;
use std::sync::atomic::{AtomicI32, Ordering};
use std::sync::{Mutex, OnceLock};

use crate::gdk::{Guid, S_OK};

type HResult = i32;
type Out = *mut *mut c_void;

const E_NOINTERFACE: HResult = 0x8000_4002_u32 as i32;
const E_INVALIDARG: HResult = 0x8007_0057_u32 as i32;
const E_NOTIMPL: HResult = 0x8000_4001_u32 as i32;
const E_FAIL: HResult = 0x8000_4005_u32 as i32;
const E_PENDING: HResult = 0x8000_000A_u32 as i32;
const INVALID_DATA: HResult = 0x8007_000D_u32 as i32;

const FACTORY: Guid = Guid {
    data1: 0x6295_9d11,
    data2: 0xd45f,
    data3: 0x4884,
    data4: [0xa0, 0xa3, 0xf7, 0x86, 0x2e, 0xa2, 0x43, 0xae],
};
const IID_IUNKNOWN: Guid = Guid {
    data1: 0,
    data2: 0,
    data3: 0,
    data4: [0xc0, 0, 0, 0, 0, 0, 0, 0x46],
};

const ZLIB: u64 = 1;
const BCPACK: u64 = 0xf << 1;
const PAGE_DESTINATION: u64 = 1 << 21;
const MEMORY_SOURCE: u64 = 1 << 22;

const FILE_MAGIC: u64 = 0x5649_4649_4c45_0001;
const ARRAY_MAGIC: u64 = 0x5649_4152_5241_0001;

#[repr(C)]
pub struct Com {
    vtable: *const usize,
}

fn table(fns: &[usize]) -> *const usize {
    Box::leak(fns.to_vec().into_boxed_slice()).as_ptr()
}

fn vtable(kind: Kind) -> *const usize {
    static FACTORY_V: OnceLock<usize> = OnceLock::new();
    static FILE_V: OnceLock<usize> = OnceLock::new();
    static ARRAY_V: OnceLock<usize> = OnceLock::new();
    static QUEUE_V: OnceLock<usize> = OnceLock::new();
    let cell = match kind {
        Kind::Factory => &FACTORY_V,
        Kind::File => &FILE_V,
        Kind::Array => &ARRAY_V,
        Kind::Queue => &QUEUE_V,
    };
    *cell.get_or_init(|| {
        let f = match kind {
            Kind::Factory => vec![
                qi_self as usize,
                addref as usize,
                release as usize,
                missing as usize,
                open_file as usize,
                create_status as usize,
                missing as usize,
                missing as usize,
                set_staging as usize,
                missing as usize,
                create_queue as usize,
                missing as usize,
                missing as usize,
                missing as usize,
                missing as usize,
                missing as usize,
            ],
            Kind::File => vec![
                qi_self as usize,
                addref as usize,
                release as usize,
                file_close as usize,
                file_size as usize,
                missing as usize,
                missing as usize,
                missing as usize,
            ],
            Kind::Array => vec![
                qi_self as usize,
                addref as usize,
                release as usize,
                array_complete as usize,
                array_result as usize,
            ],
            Kind::Queue => vec![
                qi_self as usize,
                addref as usize,
                release as usize,
                enqueue_request as usize,
                enqueue_status as usize,
                missing as usize,
                submit as usize,
                missing as usize,
                queue_close as usize,
                missing as usize,
                missing as usize,
                missing as usize,
            ],
        };
        table(&f) as usize
    }) as *const usize
}

#[derive(Clone, Copy)]
enum Kind {
    Factory,
    File,
    Array,
    Queue,
}

#[repr(C)]
pub struct FactoryObj {
    com: Com,
    magic: u64,
}

#[repr(C)]
pub struct FileObj {
    com: Com,
    magic: u64,
    fd: i32,
    size: u64,
}

#[repr(C)]
pub struct ArrayObj {
    com: Com,
    magic: u64,
    entries: Vec<AtomicI32>,
}

#[repr(C)]
pub struct QueueObj {
    com: Com,
    magic: u64,
    commands: Mutex<Vec<Command>>,
}

enum Command {
    Read(Request),
    Status { array: *mut ArrayObj, index: u32 },
}

const QUEUE_MAGIC: u64 = 0x5649_5155_4555_0001;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Request {
    options: u64,
    destination: *mut c_void,
    page_offset: u64,
    destination_size: u32,
    source: *const c_void,
    offset: u64,
    source_size: u32,
    intermediate_size: u32,
    tag: u64,
    name: *const u8,
}

impl Request {
    fn address_destination(&self) -> Option<(usize, usize)> {
        (self.options & PAGE_DESTINATION == 0)
            .then_some((self.destination as usize, self.destination_size as usize))
    }
}

// --- object helpers ---

extern "win64" fn qi_self(this: *mut c_void, iid: *const Guid, out: Out) -> HResult {
    if this.is_null() || out.is_null() || iid.is_null() {
        return E_INVALIDARG;
    }
    // SAFETY: GUID from the title.
    let iid = unsafe { &*iid };
    if *iid == IID_IUNKNOWN || *iid == FACTORY {
        // SAFETY: caller provides room for a pointer.
        unsafe { *out = this };
        S_OK
    } else {
        E_NOINTERFACE
    }
}
extern "win64" fn addref(_this: *mut c_void) -> u32 {
    1
}
extern "win64" fn release(_this: *mut c_void) -> u32 {
    1
}
extern "win64" fn missing(_this: *mut c_void, _a: usize, _b: usize, _c: usize) -> i32 {
    E_NOTIMPL
}

fn factory_object() -> *mut c_void {
    static OBJ: OnceLock<usize> = OnceLock::new();
    let p = *OBJ.get_or_init(|| {
        let b = Box::new(FactoryObj {
            com: Com {
                vtable: vtable(Kind::Factory),
            },
            magic: FILE_MAGIC,
        });
        Box::into_raw(b) as usize
    });
    p as *mut c_void
}

// --- entry point ---

pub extern "win64" fn get_factory(iid: *const Guid, out: Out) -> HResult {
    if iid.is_null() || out.is_null() {
        return E_INVALIDARG;
    }
    // SAFETY: GUID from the title.
    let iid = unsafe { &*iid };
    if *iid == FACTORY || *iid == IID_IUNKNOWN {
        let obj = factory_object();
        // SAFETY: caller provides room for a pointer.
        unsafe { *out = obj };
        eprintln!("dstorage: DStorageGetFactory -> factory");
        S_OK
    } else {
        eprintln!("dstorage: DStorageGetFactory unknown iid {iid}");
        E_NOINTERFACE
    }
}

extern "win64" fn set_staging(_this: *mut c_void, size: u32) -> HResult {
    eprintln!("dstorage: SetStagingBufferSize({size})");
    S_OK
}

// --- paths ---

fn wide_to_string(p: *const u16) -> String {
    if p.is_null() {
        return String::new();
    }
    let mut v = Vec::new();
    let mut i = 0;
    while i < 32768 {
        // SAFETY: NUL-terminated by contract.
        let c = unsafe { *p.add(i) };
        if c == 0 {
            break;
        }
        v.push(c);
        i += 1;
    }
    String::from_utf16_lossy(&v)
}

fn resolve_path(wide: &str) -> std::path::PathBuf {
    let mut s = wide.replace('\\', "/");
    // Strip a drive prefix (C:, G:, ...).
    if s.len() > 1 && s.as_bytes()[1] == b':' {
        s = s[2..].to_string();
    }
    let pb = std::path::PathBuf::from(&s);
    if pb.is_absolute() {
        return pb;
    }
    match crate::hle::exe_dir() {
        Some(dir) => dir.join(pb),
        None => pb,
    }
}

// --- factory methods ---

unsafe extern "win64" fn open_file(
    _this: *mut c_void,
    path: *const u16,
    _iid: *const Guid,
    out: Out,
) -> HResult {
    if path.is_null() || out.is_null() {
        return E_INVALIDARG;
    }
    let wide = wide_to_string(path);
    let resolved = resolve_path(&wide);
    let c = match std::ffi::CString::new(resolved.to_string_lossy().as_bytes()) {
        Ok(c) => c,
        Err(_) => return E_INVALIDARG,
    };
    // SAFETY: plain open(2).
    let fd = unsafe { libc::open(c.as_ptr(), libc::O_RDONLY) };
    if fd < 0 {
        let e = std::io::Error::last_os_error();
        eprintln!("dstorage: open {resolved:?} failed: {e}");
        return 0x8007_0000u32 as i32 | (e.raw_os_error().unwrap_or(2) as i32 & 0xffff);
    }
    let mut st: libc::stat = unsafe { std::mem::zeroed() };
    // SAFETY: valid stat buffer.
    let size = if unsafe { libc::fstat(fd, &mut st) } == 0 {
        st.st_size as u64
    } else {
        0
    };
    let obj = Box::new(FileObj {
        com: Com {
            vtable: vtable(Kind::File),
        },
        magic: FILE_MAGIC,
        fd,
        size,
    });
    eprintln!("dstorage: open {resolved:?} ({size} bytes) fd={fd}");
    // SAFETY: caller provides room for a pointer.
    unsafe { *out = Box::into_raw(obj) as *mut c_void };
    S_OK
}

unsafe extern "win64" fn create_status(
    _this: *mut c_void,
    capacity: u32,
    _name: *const u8,
    _iid: *const Guid,
    out: Out,
) -> HResult {
    if out.is_null() {
        return E_INVALIDARG;
    }
    let entries = (0..capacity).map(|_| AtomicI32::new(S_OK)).collect();
    let obj = Box::new(ArrayObj {
        com: Com {
            vtable: vtable(Kind::Array),
        },
        magic: ARRAY_MAGIC,
        entries,
    });
    // SAFETY: caller provides room for a pointer.
    unsafe { *out = Box::into_raw(obj) as *mut c_void };
    S_OK
}

#[repr(C)]
struct QueueDesc {
    source_type: u64,
    capacity: u16,
    priority: i8,
    name: *const u8,
    unknown: u64,
}

unsafe extern "win64" fn create_queue(
    _this: *mut c_void,
    desc: *const QueueDesc,
    _iid: *const Guid,
    out: Out,
) -> HResult {
    if desc.is_null() || out.is_null() {
        return E_INVALIDARG;
    }
    // SAFETY: description from the title.
    let d = unsafe { &*desc };
    eprintln!(
        "dstorage: CreateQueue(capacity={}, priority={}, unknown={})",
        d.capacity, d.priority, d.unknown
    );
    let obj = Box::new(QueueObj {
        com: Com {
            vtable: vtable(Kind::Queue),
        },
        magic: QUEUE_MAGIC,
        commands: Mutex::new(Vec::new()),
    });
    // SAFETY: caller provides room for a pointer.
    unsafe { *out = Box::into_raw(obj) as *mut c_void };
    S_OK
}

// --- file methods ---

unsafe extern "win64" fn file_close(this: *mut c_void) {
    if this.is_null() {
        return;
    }
    // SAFETY: our FileObj.
    let f = unsafe { &*(this as *const FileObj) };
    if f.magic == FILE_MAGIC && f.fd >= 0 {
        // SAFETY: fd we opened.
        unsafe { libc::close(f.fd) };
    }
}
unsafe extern "win64" fn file_size(this: *mut c_void, out: *mut u64) -> HResult {
    if this.is_null() || out.is_null() {
        return E_INVALIDARG;
    }
    // SAFETY: our FileObj.
    let f = unsafe { &*(this as *const FileObj) };
    // SAFETY: caller provides room for u64.
    unsafe { *out = f.size };
    S_OK
}

// --- status array methods ---

unsafe extern "win64" fn array_complete(this: *mut c_void, index: u32) -> i32 {
    if this.is_null() {
        return 0;
    }
    // SAFETY: our ArrayObj.
    let a = unsafe { &*(this as *const ArrayObj) };
    a.entries
        .get(index as usize)
        .map(|e| (e.load(Ordering::Acquire) != E_PENDING) as i32)
        .unwrap_or(0)
}
unsafe extern "win64" fn array_result(this: *mut c_void, index: u32) -> HResult {
    if this.is_null() {
        return E_INVALIDARG;
    }
    // SAFETY: our ArrayObj.
    let a = unsafe { &*(this as *const ArrayObj) };
    a.entries
        .get(index as usize)
        .map(|e| e.load(Ordering::Acquire))
        .unwrap_or(E_INVALIDARG)
}

// --- queue methods ---

unsafe extern "win64" fn enqueue_request(this: *mut c_void, request: *const Request) {
    if this.is_null() || request.is_null() {
        return;
    }
    // SAFETY: our QueueObj and request from the title.
    let q = unsafe { &*(this as *const QueueObj) };
    let req = unsafe { *request };
    q.commands
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .push(Command::Read(req));
}

unsafe extern "win64" fn enqueue_status(this: *mut c_void, array: *mut c_void, index: u32) {
    if this.is_null() || array.is_null() {
        return;
    }
    // SAFETY: objects we created.
    let q = unsafe { &*(this as *const QueueObj) };
    let a = array as *mut ArrayObj;
    if let Some(e) = unsafe { &*a }.entries.get(index as usize) {
        e.store(E_PENDING, Ordering::Release);
    }
    q.commands
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .push(Command::Status { array: a, index });
}

unsafe extern "win64" fn submit(this: *mut c_void) {
    if this.is_null() {
        return;
    }
    // SAFETY: our QueueObj.
    let q = unsafe { &*(this as *const QueueObj) };
    let mut cmds = q.commands.lock().unwrap_or_else(|e| e.into_inner());
    let mut first_error = S_OK;
    for cmd in cmds.drain(..) {
        match cmd {
            Command::Read(req) => {
                let r = unsafe { execute(&req) };
                if r != S_OK && first_error == S_OK {
                    first_error = r;
                }
            }
            Command::Status { array, index } => {
                let entry = unsafe { &*array }.entries.get(index as usize);
                if let Some(e) = entry {
                    e.store(first_error, Ordering::Release);
                }
                first_error = S_OK;
            }
        }
    }
}

unsafe extern "win64" fn queue_close(this: *mut c_void) {
    if !this.is_null() {
        // SAFETY: our QueueObj; drop pending commands.
        let q = unsafe { &*(this as *const QueueObj) };
        q.commands.lock().unwrap_or_else(|e| e.into_inner()).clear();
    }
}

unsafe fn execute(req: &Request) -> HResult {
    let Some((dst, dst_len)) = req.address_destination() else {
        return E_INVALIDARG;
    };
    if dst == 0 || dst_len == 0 {
        return E_INVALIDARG;
    }
    // Source bytes.
    let mut src_buf: Vec<u8> = Vec::new();
    let src: *const u8;
    let src_len: usize;
    if req.options & MEMORY_SOURCE != 0 {
        src = req.source as *const u8;
        src_len = req.source_size as usize;
    } else {
        let f = req.source as *const FileObj;
        if f.is_null() {
            return E_INVALIDARG;
        }
        let f = unsafe { &*f };
        if f.magic != FILE_MAGIC {
            return E_INVALIDARG;
        }
        src_len = req.source_size as usize;
        src_buf.resize(src_len, 0);
        let mut done = 0;
        while done < src_len {
            let n = unsafe {
                libc::pread(
                    f.fd,
                    src_buf.as_mut_ptr().add(done) as *mut c_void,
                    src_len - done,
                    (req.offset as i64) + done as i64,
                )
            };
            if n <= 0 {
                return 0x8007_0026u32 as i32; // ERROR_HANDLE_EOF
            }
            done += n as usize;
        }
        src = src_buf.as_ptr();
    }

    if req.options & BCPACK != 0 {
        eprintln!(
            "dstorage: BCPack request (opts={:#x}, src={}, dst={}) unimplemented",
            req.options, src_len, dst_len
        );
        return E_NOTIMPL;
    }

    if req.options & ZLIB != 0 {
        let n = unsafe { vi_inflate(dst as *mut u8, dst_len, src, src_len) };
        if n < 0 {
            return INVALID_DATA;
        }
        return S_OK;
    }

    let n = src_len.min(dst_len);
    unsafe { std::ptr::copy_nonoverlapping(src, dst as *mut u8, n) };
    S_OK
}

unsafe extern "C" {
    fn vi_inflate(dst: *mut u8, dst_cap: usize, src: *const u8, src_len: usize) -> isize;
}

#[allow(dead_code)]
fn _unused() -> HResult {
    E_FAIL
}
