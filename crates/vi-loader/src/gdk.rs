//! `xgameruntime.dll` — the console game runtime dispatcher.
//!
//! The title links a small stub that loads `xgameruntime`, looks up the
//! `*ApiImpl` functions with `GetProcAddress`, initialises, then asks
//! `QueryApiImpl` for COM-style objects per (provider, interface) GUID.
//! Areas we have not ported return `NOT_SUPPORTED` and are logged.

use std::ffi::{CStr, c_char, c_void};
use std::sync::{Mutex, OnceLock};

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

#[repr(C)]
struct AreaStub {
    vtable: *const usize,
}

extern "win64" fn area_query(_this: *mut u8, _iid: *const Guid, out: *mut *mut u8) -> i32 {
    if !out.is_null() {
        unsafe { *out = _this };
    }
    0
}
extern "win64" fn area_ref(_this: *mut u8) -> u32 {
    1
}
extern "win64" fn area_method(_this: *mut u8, _a: usize, _b: usize, _c: usize) -> i32 {
    0
}

fn area_vtable() -> *const usize {
    static V: OnceLock<Box<[usize; 32]>> = OnceLock::new();
    let v = V.get_or_init(|| {
        let mut a = [area_method as *const () as usize; 32];
        a[0] = area_query as *const () as usize;
        a[1] = area_ref as *const () as usize;
        a[2] = area_ref as *const () as usize;
        Box::new(a)
    });
    v.as_ptr()
}

extern "win64" fn area_out(
    _this: *mut u8,
    out: *mut *mut u8,
    _a: usize,
    _b: usize,
) -> i32 {
    if !out.is_null() {
        // SAFETY: caller provides an interface out-pointer.
        unsafe { *out = area_object() as *mut u8 };
    }
    0
}

fn save_vtable() -> *const usize {
    static V: OnceLock<Box<[usize; 32]>> = OnceLock::new();
    let v = V.get_or_init(|| {
        let mut a = [area_method as *const () as usize; 32];
        a[0] = area_query as *const () as usize;
        a[1] = area_ref as *const () as usize;
        a[2] = area_ref as *const () as usize;
        a[3] = area_out as *const () as usize;
        Box::new(a)
    });
    v.as_ptr()
}

fn save_object() -> *mut c_void {
    static O: OnceLock<usize> = OnceLock::new();
    let p = *O.get_or_init(|| {
        let b = Box::new(AreaStub {
            vtable: save_vtable(),
        });
        Box::into_raw(b) as usize
    });
    p as *mut c_void
}

fn area_object() -> *mut c_void {
    static O: OnceLock<usize> = OnceLock::new();
    let p = *O.get_or_init(|| {
        let b = Box::new(AreaStub {
            vtable: area_vtable(),
        });
        Box::into_raw(b) as usize
    });
    p as *mut c_void
}

const THREADING: Guid = Guid {
    data1: 0x073b_7dcb,
    data2: 0x1fcf,
    data3: 0x4030,
    data4: [0x94, 0xbe, 0xe3, 0xc9, 0xeb, 0x62, 0x34, 0x28],
};

const NETWORKING: Guid = Guid {
    data1: 0x37e5_6907,
    data2: 0x2f10,
    data3: 0x41e8,
    data4: [0xb7, 0x2f, 0x36, 0xed, 0xb1, 0x85, 0x33, 0x1a],
};

const USER: Guid = Guid {
    data1: 0x01ac_d177,
    data2: 0x91f9,
    data3: 0x4763,
    data4: [0xa3, 0x8e, 0xcc, 0xbb, 0x55, 0xce, 0x32, 0xe0],
};

const SAVE: Guid = Guid {
    data1: 0xf4fa_f4d4,
    data2: 0x2d04,
    data3: 0x4fce,
    data4: [0xb3, 0xe0, 0x47, 0x4a, 0x71, 0x3a, 0x3e, 0x84],
};

unsafe extern "win64" fn query_api_impl(
    provider: *const Guid,
    iid: *const Guid,
    out: *mut *mut c_void,
) -> HResult {
    let (Some(&provider), Some(&iid)) = (unsafe { provider.as_ref() }, unsafe { iid.as_ref() })
    else {
        return NOT_SUPPORTED;
    };
    let mut q = QUERIED.lock().unwrap_or_else(|e| e.into_inner());
    if !q.contains(&(provider, iid)) {
        q.push((provider, iid));
        let kind = if provider == THREADING {
            "XThreading stub"
        } else if provider == NETWORKING {
            "XNetworking stub"
        } else if provider == USER {
            "XUser stub"
        } else if provider == SAVE {
            "storage stub"
        } else {
            "NOT_SUPPORTED"
        };
        eprintln!("gdk: QueryApiImpl provider {provider} iid {iid} -> {kind}");
    }
    drop(q);
    if out.is_null() || (provider != THREADING && provider != NETWORKING && provider != SAVE) {
        return NOT_SUPPORTED;
    }
    // SAFETY: caller provides room for a pointer.
    unsafe {
        *out = if provider == SAVE {
            save_object()
        } else {
            area_object()
        }
    };
    S_OK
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
