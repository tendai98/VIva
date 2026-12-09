//! `xgameruntime.dll` — the console game runtime dispatcher.
//!
//! The title links a small stub that loads `xgameruntime`, looks up the
//! `*ApiImpl` functions with `GetProcAddress`, initialises, then asks
//! `QueryApiImpl` for COM-style objects per (provider, interface) GUID.
//! Areas we have not ported return `NOT_SUPPORTED` and are logged.

use std::ffi::{CStr, c_char, c_void};
use std::sync::Mutex;

pub type HResult = i32;
pub const S_OK: HResult = 0;
/// `HRESULT_FROM_WIN32(ERROR_NOT_SUPPORTED)`.
pub const NOT_SUPPORTED: HResult = 0x8007_0032_u32 as i32;

#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Guid {
    pub data1: u32,
    pub data2: u16,
    pub data3: u16,
    pub data4: [u8; 8],
}

impl std::fmt::Display for Guid {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let d = self.data4;
        write!(
            f,
            "{:08x}-{:04x}-{:04x}-{:02x}{:02x}-{:02x}{:02x}{:02x}{:02x}{:02x}{:02x}",
            self.data1, self.data2, self.data3, d[0], d[1], d[2], d[3], d[4], d[5], d[6], d[7]
        )
    }
}

pub fn symbol(name: &str) -> Option<usize> {
    let f: *const () = match name {
        "XGameRuntimeInitialize" => xgame_runtime_initialize as *const (),
        "XGameRuntimeUninitialize" => xgame_runtime_uninitialize as *const (),
        "InitializeApiImpl" => initialize_api_impl as *const (),
        "InitializeApiImplEx" => initialize_api_impl_ex as *const (),
        "InitializeApiImplEx2" => initialize_api_impl_ex2 as *const (),
        "UninitializeApiImpl" => uninitialize_api_impl as *const (),
        "QueryApiImpl" => query_api_impl as *const (),
        "XErrorReport" => xerror_report as *const (),
        _ => return None,
    };
    Some(f as usize)
}

extern "win64" fn xgame_runtime_initialize() -> HResult {
    eprintln!("gdk: XGameRuntimeInitialize");
    S_OK
}
extern "win64" fn xgame_runtime_uninitialize() {
    eprintln!("gdk: XGameRuntimeUninitialize");
}

extern "win64" fn initialize_api_impl(version: u64, build: u64) -> HResult {
    eprintln!("gdk: InitializeApiImpl(version={version:#x}, build={build:#x})");
    S_OK
}
extern "win64" fn initialize_api_impl_ex(version: u64, build: u64, flags: u64) -> HResult {
    eprintln!("gdk: InitializeApiImplEx(version={version:#x}, build={build:#x}, flags={flags:#x})");
    S_OK
}
extern "win64" fn initialize_api_impl_ex2(
    version: u64,
    build: u64,
    flags: u64,
    options: *const c_void,
) -> HResult {
    eprintln!(
        "gdk: InitializeApiImplEx2(version={version:#x}, build={build:#x}, flags={flags:#x}, options={options:p})"
    );
    S_OK
}
extern "win64" fn uninitialize_api_impl() {
    eprintln!("gdk: UninitializeApiImpl");
}

static QUERIED: Mutex<Vec<(Guid, Guid)>> = Mutex::new(Vec::new());

unsafe extern "win64" fn query_api_impl(
    provider: *const Guid,
    iid: *const Guid,
    out: *mut *mut c_void,
) -> HResult {
    if !out.is_null() {
        // SAFETY: title passes room for a pointer.
        unsafe { *out = std::ptr::null_mut() };
    }
    let (Some(&provider), Some(&iid)) = (unsafe { provider.as_ref() }, unsafe { iid.as_ref() })
    else {
        return NOT_SUPPORTED;
    };
    let mut q = QUERIED.lock().unwrap_or_else(|e| e.into_inner());
    if !q.contains(&(provider, iid)) {
        q.push((provider, iid));
        eprintln!("gdk: QueryApiImpl provider {provider} iid {iid} -> NOT_SUPPORTED");
    }
    NOT_SUPPORTED
}

unsafe extern "win64" fn xerror_report(hr: HResult, message: *const c_char) {
    let text = if message.is_null() {
        String::new()
    } else {
        // SAFETY: non-null message is NUL-terminated.
        unsafe { CStr::from_ptr(message) }
            .to_string_lossy()
            .into_owned()
    };
    eprintln!("gdk: XErrorReport({hr:#010x}): {text}");
}
