//! Win32 file APIs over POSIX, for the title's own data access.

use std::ffi::{CString, c_void};
use std::path::{Path, PathBuf};

use crate::gdk::S_OK;

type HResult = i32;

const INVALID_FILE_ATTRIBUTES: u32 = 0xFFFF_FFFF;
const INVALID_HANDLE_VALUE: usize = usize::MAX;
const FILE_ATTRIBUTE_READONLY: u32 = 0x1;
const FILE_ATTRIBUTE_DIRECTORY: u32 = 0x10;
const FILE_ATTRIBUTE_ARCHIVE: u32 = 0x20;
const FILE_ATTRIBUTE_NORMAL: u32 = 0x80;
const FILE_MAGIC: u64 = 0x5649_5749_4e46_0002;

#[repr(C)]
struct WinFile {
    magic: u64,
    fd: i32,
    _pad: u32,
}

pub fn symbol(name: &str) -> Option<usize> {
    let f: *const () = match name {
        "CloseHandle" => close_handle as *const (),
        "GetFileAttributesW" => get_file_attributes_w as *const (),
        "GetFileAttributesA" => get_file_attributes_a as *const (),
        "GetFileAttributesExW" => get_file_attributes_ex_w as *const (),
        "CreateFileW" => create_file_w as *const (),
        "CreateFileA" => create_file_a as *const (),
        "ReadFile" => read_file as *const (),
        "WriteFile" => write_file as *const (),
        "SetFilePointerEx" => set_file_pointer_ex as *const (),
        "GetFileSizeEx" => get_file_size_ex as *const (),
        "CreateDirectoryW" => create_directory_w as *const (),
        "DeleteFileW" => delete_file_w as *const (),
        "RemoveDirectoryW" => remove_directory_w as *const (),
        "MoveFileW" => move_file_w as *const (),
        "GetCurrentDirectoryW" => get_current_directory_w as *const (),
        "SetCurrentDirectoryW" => set_current_directory_w as *const (),
        "GetFullPathNameW" => get_full_path_name_w as *const (),
        "FlushFileBuffers" => flush_file_buffers as *const (),
        "GetFileTime" => get_file_time as *const (),
        "SetFileTime" => set_file_time as *const (),
        "GetDiskFreeSpaceExW" => get_disk_free_space_ex_w as *const (),
        "FindFirstFileW" => find_first_file_w as *const (),
        "FindNextFileW" => find_next_file_w as *const (),
        "FindClose" => find_close as *const (),
        "GetTempPathW" => get_temp_path_w as *const (),
        _ => return None,
    };
    Some(f as usize)
}

fn wide(p: *const u16) -> String {
    if p.is_null() {
        return String::new();
    }
    let mut v = Vec::new();
    let mut i = 0;
    while i < 32768 {
        let c = unsafe { *p.add(i) };
        if c == 0 {
            break;
        }
        v.push(c);
        i += 1;
    }
    String::from_utf16_lossy(&v)
}

fn narrow(p: *const u8) -> String {
    if p.is_null() {
        return String::new();
    }
    let mut v = Vec::new();
    let mut i = 0;
    while i < 32768 {
        let c = unsafe { *p.add(i) };
        if c == 0 {
            break;
        }
        v.push(c);
        i += 1;
    }
    String::from_utf8_lossy(&v).into_owned()
}

pub fn resolve_path(wide_path: &str) -> PathBuf {
    let mut s = wide_path.replace('\\', "/");
    if s.len() > 1 && s.as_bytes()[1] == b':' {
        s = s[2..].to_string();
    }
    let pb = PathBuf::from(&s);
    if pb.is_absolute() {
        return pb;
    }
    match crate::hle::exe_dir() {
        Some(dir) => dir.join(pb),
        None => pb,
    }
}

fn cstring(p: &Path) -> Option<CString> {
    CString::new(p.to_string_lossy().as_bytes()).ok()
}

fn attributes_of(meta: &std::fs::Metadata) -> u32 {
    if meta.is_dir() {
        FILE_ATTRIBUTE_DIRECTORY
    } else {
        let mut a = FILE_ATTRIBUTE_NORMAL;
        if meta.permissions().readonly() {
            a = FILE_ATTRIBUTE_READONLY;
        }
        a | FILE_ATTRIBUTE_ARCHIVE
    }
}

unsafe fn stat_path(p: &Path) -> Option<std::fs::Metadata> {
    std::fs::metadata(p).ok()
}

unsafe extern "win64" fn get_file_attributes_w(path: *const u16) -> u32 {
    if path.is_null() {
        return INVALID_FILE_ATTRIBUTES;
    }
    let p = resolve_path(&wide(path));
    match std::fs::metadata(&p) {
        Ok(m) => attributes_of(&m),
        Err(_) => INVALID_FILE_ATTRIBUTES,
    }
}
unsafe extern "win64" fn get_file_attributes_a(path: *const u8) -> u32 {
    if path.is_null() {
        return INVALID_FILE_ATTRIBUTES;
    }
    let p = resolve_path(&narrow(path));
    match std::fs::metadata(&p) {
        Ok(m) => attributes_of(&m),
        Err(_) => INVALID_FILE_ATTRIBUTES,
    }
}

#[repr(C)]
struct FileAttributeData {
    attributes: u32,
    creation_low: u32,
    creation_high: u32,
    access_low: u32,
    access_high: u32,
    write_low: u32,
    write_high: u32,
    size_high: u32,
    size_low: u32,
}

unsafe extern "win64" fn get_file_attributes_ex_w(
    path: *const u16,
    _level: u32,
    out: *mut FileAttributeData,
) -> i32 {
    if path.is_null() || out.is_null() {
        return 0;
    }
    let p = resolve_path(&wide(path));
    let Ok(m) = std::fs::metadata(&p) else {
        return 0;
    };
    let size = m.len();
    unsafe {
        (*out).attributes = attributes_of(&m);
        (*out).creation_low = 0;
        (*out).creation_high = 0;
        (*out).access_low = 0;
        (*out).access_high = 0;
        (*out).write_low = 0;
        (*out).write_high = 0;
        (*out).size_high = (size >> 32) as u32;
        (*out).size_low = size as u32;
    }
    1
}

unsafe extern "win64" fn create_file_w(
    path: *const u16,
    access: u32,
    _share: u32,
    _sa: *mut u8,
    disposition: u32,
    _flags: u32,
    _template: usize,
) -> usize {
    if path.is_null() {
        return INVALID_HANDLE_VALUE;
    }
    let p = resolve_path(&wide(path));
    let Some(c) = cstring(&p) else {
        return INVALID_HANDLE_VALUE;
    };
    let mut flags = if access & 0x8000_0000 != 0 {
        libc::O_RDONLY
    } else if access & 0x4000_0000 != 0 {
        libc::O_WRONLY
    } else {
        libc::O_RDWR
    };
    match disposition {
        1 => flags |= libc::O_CREAT | libc::O_EXCL,
        2 => flags |= libc::O_CREAT | libc::O_TRUNC,
        4 => flags |= libc::O_CREAT,
        5 => flags |= libc::O_TRUNC,
        _ => {}
    }
    let fd = unsafe { libc::open(c.as_ptr(), flags, 0o644) };
    if fd < 0 {
        return INVALID_HANDLE_VALUE;
    }
    let f = Box::new(WinFile {
        magic: FILE_MAGIC,
        fd,
        _pad: 0,
    });
    eprintln!("files: CreateFileW {p:?} -> fd {fd}");
    Box::into_raw(f) as usize
}

unsafe extern "win64" fn create_file_a(
    path: *const u8,
    access: u32,
    share: u32,
    sa: *mut u8,
    disposition: u32,
    flags: u32,
    template: usize,
) -> usize {
    if path.is_null() {
        return INVALID_HANDLE_VALUE;
    }
    let p = resolve_path(&narrow(path));
    let w: Vec<u16> = p.to_string_lossy().encode_utf16().chain(std::iter::once(0)).collect();
    unsafe { create_file_w(w.as_ptr(), access, share, sa, disposition, flags, template) }
}

unsafe fn as_file(h: usize) -> Option<&'static WinFile> {
    if h == 0 || h == INVALID_HANDLE_VALUE {
        return None;
    }
    let f = unsafe { &*(h as *const WinFile) };
    (f.magic == FILE_MAGIC).then_some(f)
}

unsafe extern "win64" fn close_handle(h: usize) -> i32 {
    if let Some(f) = unsafe { as_file(h) } {
        if f.fd >= 0 {
            unsafe { libc::close(f.fd) };
        }
        // SAFETY: we allocated this WinFile.
        unsafe { drop(Box::from_raw(h as *mut WinFile)) };
    }
    1
}

unsafe extern "win64" fn read_file(
    h: usize,
    buf: *mut c_void,
    to_read: u32,
    read: *mut u32,
    _overlapped: *mut u8,
) -> i32 {
    let Some(f) = (unsafe { as_file(h) }) else {
        return 0;
    };
    let n = unsafe { libc::read(f.fd, buf, to_read as usize) };
    if n < 0 {
        return 0;
    }
    if !read.is_null() {
        unsafe { *read = n as u32 };
    }
    1
}

unsafe extern "win64" fn write_file(
    h: usize,
    buf: *const c_void,
    to_write: u32,
    written: *mut u32,
    _overlapped: *mut u8,
) -> i32 {
    let Some(f) = (unsafe { as_file(h) }) else {
        return 0;
    };
    let n = unsafe { libc::write(f.fd, buf, to_write as usize) };
    if n < 0 {
        return 0;
    }
    if !written.is_null() {
        unsafe { *written = n as u32 };
    }
    1
}

unsafe extern "win64" fn set_file_pointer_ex(
    h: usize,
    distance: i64,
    new_pos: *mut i64,
    method: u32,
) -> i32 {
    let Some(f) = (unsafe { as_file(h) }) else {
        return 0;
    };
    let whence = match method {
        1 => libc::SEEK_CUR,
        2 => libc::SEEK_END,
        _ => libc::SEEK_SET,
    };
    let v = unsafe { libc::lseek(f.fd, distance, whence) };
    if v < 0 {
        return 0;
    }
    if !new_pos.is_null() {
        unsafe { *new_pos = v };
    }
    1
}

unsafe extern "win64" fn get_file_size_ex(h: usize, out: *mut i64) -> i32 {
    let Some(f) = (unsafe { as_file(h) }) else {
        return 0;
    };
    let mut st: libc::stat = unsafe { std::mem::zeroed() };
    if unsafe { libc::fstat(f.fd, &mut st) } != 0 {
        return 0;
    }
    if !out.is_null() {
        unsafe { *out = st.st_size };
    }
    1
}

unsafe extern "win64" fn create_directory_w(path: *const u16, _sa: *mut u8) -> i32 {
    if path.is_null() {
        return 0;
    }
    let p = resolve_path(&wide(path));
    match std::fs::create_dir_all(&p) {
        Ok(()) => 1,
        Err(_) => std::fs::metadata(&p).is_ok() as i32,
    }
}

unsafe extern "win64" fn delete_file_w(path: *const u16) -> i32 {
    if path.is_null() {
        return 0;
    }
    std::fs::remove_file(resolve_path(&wide(path))).is_ok() as i32
}
unsafe extern "win64" fn remove_directory_w(path: *const u16) -> i32 {
    if path.is_null() {
        return 0;
    }
    std::fs::remove_dir(resolve_path(&wide(path))).is_ok() as i32
}
unsafe extern "win64" fn move_file_w(from: *const u16, to: *const u16) -> i32 {
    if from.is_null() || to.is_null() {
        return 0;
    }
    std::fs::rename(resolve_path(&wide(from)), resolve_path(&wide(to))).is_ok() as i32
}

unsafe extern "win64" fn get_current_directory_w(len: u32, buf: *mut u16) -> u32 {
    let dir = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("/"));
    let s: Vec<u16> = dir.to_string_lossy().encode_utf16().chain(std::iter::once(0)).collect();
    if buf.is_null() || len == 0 {
        return s.len() as u32;
    }
    let n = s.len().min(len as usize);
    unsafe { std::ptr::copy_nonoverlapping(s.as_ptr(), buf, n) };
    n as u32
}
unsafe extern "win64" fn set_current_directory_w(path: *const u16) -> i32 {
    if path.is_null() {
        return 0;
    }
    std::env::set_current_dir(resolve_path(&wide(path))).is_ok() as i32
}
unsafe extern "win64" fn get_full_path_name_w(
    path: *const u16,
    len: u32,
    buf: *mut u16,
    _last: *mut *mut u16,
) -> u32 {
    if path.is_null() {
        return 0;
    }
    let p = resolve_path(&wide(path));
    let s: Vec<u16> = p.to_string_lossy().encode_utf16().chain(std::iter::once(0)).collect();
    if !buf.is_null() && len > 0 {
        let n = s.len().min(len as usize);
        unsafe { std::ptr::copy_nonoverlapping(s.as_ptr(), buf, n) };
    }
    s.len() as u32
}

unsafe extern "win64" fn flush_file_buffers(_h: usize) -> i32 {
    1
}
unsafe extern "win64" fn get_file_time(
    _h: usize,
    c: *mut u64,
    a: *mut u64,
    w: *mut u64,
) -> i32 {
    for p in [c, a, w] {
        if !p.is_null() {
            unsafe { *p = 0 };
        }
    }
    1
}
unsafe extern "win64" fn set_file_time(
    _h: usize,
    _c: *const u64,
    _a: *const u64,
    _w: *const u64,
) -> i32 {
    1
}

unsafe extern "win64" fn get_disk_free_space_ex_w(
    _path: *const u16,
    free: *mut u64,
    total: *mut u64,
    avail: *mut u64,
) -> i32 {
    for p in [free, total, avail] {
        if !p.is_null() {
            unsafe { *p = 512u64 << 30 };
        }
    }
    1
}

// --- FindFirstFileW / FindNextFileW ---

#[repr(C)]
struct FindData {
    attributes: u32,
    _creation: [u32; 2],
    _access: [u32; 2],
    _write: [u32; 2],
    size_high: u32,
    size_low: u32,
    _reserved0: u32,
    _reserved1: u32,
    name: [u16; 260],
    alt: [u16; 14],
}

struct FindState {
    entries: Vec<(String, u32, u64)>,
    index: usize,
}

const FIND_MAGIC: u64 = 0x5649_464e_4400_0001;

#[repr(C)]
struct FindHandle {
    magic: u64,
    state: FindState,
}

fn wildcard_match(pattern: &str, name: &str) -> bool {
    let p: Vec<char> = pattern.chars().collect();
    let n: Vec<char> = name.chars().collect();
    let (mut pi, mut ni) = (0usize, 0usize);
    let (mut star, mut mark) = (None::<usize>, 0usize);
    while ni < n.len() {
        if pi < p.len() && (p[pi] == '?' || p[pi] == n[ni]) {
            pi += 1;
            ni += 1;
        } else if pi < p.len() && p[pi] == '*' {
            star = Some(pi);
            mark = ni;
            pi += 1;
        } else if let Some(s) = star {
            pi = s + 1;
            mark += 1;
            ni = mark;
        } else {
            return false;
        }
    }
    while pi < p.len() && p[pi] == '*' {
        pi += 1;
    }
    pi == p.len()
}

unsafe fn fill_find(out: *mut FindData, name: &str, attr: u32, size: u64) {
    if out.is_null() {
        return;
    }
    unsafe {
        std::ptr::write_bytes(out, 0, std::mem::size_of::<FindData>());
        (*out).attributes = attr;
        (*out).size_high = (size >> 32) as u32;
        (*out).size_low = size as u32;
        let w: Vec<u16> = name.encode_utf16().collect();
        let n = w.len().min(259);
        std::ptr::copy_nonoverlapping(w.as_ptr(), (*out).name.as_mut_ptr(), n);
        (*out).name[n] = 0;
    }
}

unsafe extern "win64" fn find_first_file_w(pattern: *const u16, out: *mut FindData) -> usize {
    if pattern.is_null() {
        return INVALID_HANDLE_VALUE;
    }
    let full = resolve_path(&wide(pattern));
    let dir = full.parent().unwrap_or_else(|| Path::new("."));
    let pat = full
        .file_name()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_else(|| "*".into());
    let mut entries = Vec::new();
    if let Ok(rd) = std::fs::read_dir(dir) {
        for e in rd.flatten() {
            let name = e.file_name().to_string_lossy().into_owned();
            if wildcard_match(&pat, &name) {
                let (attr, size) = match e.metadata() {
                    Ok(m) => (if m.is_dir() { FILE_ATTRIBUTE_DIRECTORY } else { FILE_ATTRIBUTE_NORMAL }, m.len()),
                    Err(_) => (FILE_ATTRIBUTE_NORMAL, 0),
                };
                entries.push((name, attr, size));
            }
        }
    }
    if entries.is_empty() {
        return INVALID_HANDLE_VALUE;
    }
    entries.sort_by(|a, b| a.0.cmp(&b.0));
    let first = entries[0].clone();
    unsafe { fill_find(out, &first.0, first.1, first.2) };
    let h = Box::new(FindHandle {
        magic: FIND_MAGIC,
        state: FindState { entries, index: 1 },
    });
    Box::into_raw(h) as usize
}

unsafe extern "win64" fn find_next_file_w(h: usize, out: *mut FindData) -> i32 {
    if h == 0 || h == INVALID_HANDLE_VALUE {
        return 0;
    }
    let fh = unsafe { &mut *(h as *mut FindHandle) };
    if fh.magic != FIND_MAGIC || fh.state.index >= fh.state.entries.len() {
        return 0;
    }
    let e = fh.state.entries[fh.state.index].clone();
    fh.state.index += 1;
    unsafe { fill_find(out, &e.0, e.1, e.2) };
    1
}

unsafe extern "win64" fn find_close(h: usize) -> i32 {
    if h == 0 || h == INVALID_HANDLE_VALUE {
        return 0;
    }
    let fh = unsafe { &*(h as *const FindHandle) };
    if fh.magic == FIND_MAGIC {
        unsafe { drop(Box::from_raw(h as *mut FindHandle)) };
    }
    1
}

unsafe extern "win64" fn get_temp_path_w(len: u32, buf: *mut u16) -> u32 {
    let s: Vec<u16> = "/tmp/".encode_utf16().chain(std::iter::once(0)).collect();
    if buf.is_null() || len == 0 {
        return s.len() as u32;
    }
    let n = s.len().min(len as usize);
    unsafe { std::ptr::copy_nonoverlapping(s.as_ptr(), buf, n) };
    n as u32
}

#[allow(dead_code)]
fn _u() -> HResult {
    S_OK
}
