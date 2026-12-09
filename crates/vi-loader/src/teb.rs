//! TEB/PEB and per-module static TLS.

use std::ffi::c_void;
use std::sync::OnceLock;

use anyhow::{Result, bail};

use crate::{LoadedImage, World, hle};

const TEB_SIZE: usize = 0x2000;
const PEB_SIZE: usize = 0x1000;
const ARCH_SET_GS: libc::c_ulong = 0x1001;

static MAIN_BASE: OnceLock<usize> = OnceLock::new();
static TLS_TEMPLATES: OnceLock<std::sync::Mutex<Vec<(Vec<u8>, usize)>>> = OnceLock::new();
const TEB_STACK_BASE: usize = 0x08;
const TEB_STACK_LIMIT: usize = 0x10;
const TEB_SELF: usize = 0x30;
const TEB_CLIENT_PROCESS: usize = 0x40;
const TEB_CLIENT_THREAD: usize = 0x48;
const TEB_TLS_POINTER: usize = 0x58;
const TEB_PEB: usize = 0x60;
const TEB_LAST_ERROR: usize = 0x68;
const TEB_TLS_SLOTS: usize = 0x1480;

const PEB_BEING_DEBUGGED: usize = 0x02;
const PEB_IMAGE_BASE: usize = 0x10;
const PEB_PROCESS_HEAP: usize = 0x30;

fn anon(size: usize) -> Result<*mut u8> {
    // SAFETY: fresh anonymous mapping.
    let p = unsafe {
        libc::mmap(
            std::ptr::null_mut(),
            size,
            libc::PROT_READ | libc::PROT_WRITE,
            libc::MAP_PRIVATE | libc::MAP_ANONYMOUS,
            -1,
            0,
        )
    };
    if p == libc::MAP_FAILED {
        bail!("mmap {size:#x} failed: {}", std::io::Error::last_os_error());
    }
    Ok(p as *mut u8)
}

unsafe fn w64(p: *mut u8, off: usize, v: u64) {
    // SAFETY: caller guarantees the range.
    unsafe { std::ptr::write_unaligned(p.add(off) as *mut u64, v) };
}

unsafe fn w32(p: *mut u8, off: usize, v: u32) {
    // SAFETY: caller guarantees the range.
    unsafe { std::ptr::write_unaligned(p.add(off) as *mut u32, v) };
}

unsafe fn r64(p: *const u8, off: usize) -> u64 {
    // SAFETY: caller guarantees the range.
    unsafe { std::ptr::read_unaligned(p.add(off) as *const u64) }
}

unsafe fn r32(p: *const u8, off: usize) -> u32 {
    // SAFETY: caller guarantees the range.
    unsafe { std::ptr::read_unaligned(p.add(off) as *const u32) }
}

/// Build the TEB/PEB, install TLS for every image, and point GS at the TEB.
pub fn install(world: &World) -> Result<()> {
    let teb = anon(TEB_SIZE)?;
    let peb = anon(PEB_SIZE)?;
    let _tls_ptr_array = anon(64 * 8)?;

    let rsp: usize;
    // SAFETY: reads the stack pointer only.
    unsafe { core::arch::asm!("mov {}, rsp", out(reg) rsp) };

    let pid = std::process::id() as u64;
    // SAFETY: gettid has no preconditions.
    let tid = unsafe { libc::syscall(libc::SYS_gettid) as u64 };

    unsafe {
        w64(teb, TEB_STACK_BASE, (rsp + 0x10_0000) as u64);
        w64(teb, TEB_STACK_LIMIT, rsp.saturating_sub(0x70_0000) as u64);
        w64(teb, TEB_SELF, teb as u64);
        w64(teb, TEB_CLIENT_PROCESS, pid);
        w64(teb, TEB_CLIENT_THREAD, tid);
        // Windows points ThreadLocalStoragePointer at the inline TlsSlots.
        w64(
            teb,
            TEB_TLS_POINTER,
            (teb as usize + TEB_TLS_SLOTS) as u64,
        );
        w64(teb, TEB_PEB, peb as u64);
        w32(teb, TEB_LAST_ERROR, 0);

        w64(peb, PEB_IMAGE_BASE, world.exe.base as u64);
        w64(peb, PEB_PROCESS_HEAP, (peb as u64) + 0x800);
        *peb.add(PEB_BEING_DEBUGGED) = 0;
    }

    let _ = MAIN_BASE.set(world.exe.base);
    TLS_TEMPLATES.get_or_init(|| std::sync::Mutex::new(Vec::new()));
    let mut index = 0usize;
    // Windows assigns the EXE's TLS index first (0), then the DLLs'.
    for img in std::iter::once(&world.exe).chain(world.dlls.iter()) {
        if img.info.tls.is_some() {
            install_tls(img, teb, index)?;
            index += 1;
        }
    }

    // SAFETY: ARCH_SET_GS with a valid, process-lifetime TEB pointer.
    let rc = unsafe { libc::syscall(libc::SYS_arch_prctl, ARCH_SET_GS, teb as usize) };
    if rc != 0 {
        bail!(
            "arch_prctl(ARCH_SET_GS) failed: {}",
            std::io::Error::last_os_error()
        );
    }
    hle::set_teb(teb as usize);
    eprintln!(
        "vi-loader: TEB {:#x}, PEB {:#x}, GS installed, {index} TLS index(es)",
        teb as usize, peb as usize
    );
    Ok(())
}

fn offset_in(img: &LoadedImage, va: u64) -> Option<usize> {
    let va = va as usize;
    for b in [img.base, img.info.image_base as usize] {
        if let Some(o) = va.checked_sub(b) {
            if o < img.size {
                return Some(o);
            }
        }
    }
    None
}

fn install_tls(img: &LoadedImage, teb: *mut u8, index: usize) -> Result<()> {
    let Some(tls) = &img.info.tls else {
        return Ok(());
    };
    if index >= 64 {
        bail!("too many TLS modules");
    }
    let dir = img.base + tls.directory_rva as usize;
    // SAFETY: TLS directory inside the mapped image.
    let (start, end, index_addr, zero_fill) = unsafe {
        (
            r64(dir as *const u8, 0),
            r64(dir as *const u8, 8),
            r64(dir as *const u8, 16),
            r32(dir as *const u8, 32),
        )
    };
    if start == 0 || end <= start {
        return Ok(());
    }
    let len = (end - start) as usize;
    let total = len + zero_fill as usize;
    let block = anon(total.max(1).next_multiple_of(8))?;
    let Some(start_off) = offset_in(img, start) else {
        bail!("{}: TLS raw data VA {start:#x} outside image", img.name);
    };
    if start_off + len > img.size {
        bail!("{}: TLS raw data {len:#x} past image end", img.name);
    }
    // SAFETY: template inside the image; block ours.
    unsafe {
        std::ptr::copy_nonoverlapping((img.base + start_off) as *const u8, block, len);
        w64(teb, TEB_TLS_SLOTS + index * 8, block as u64);
    }
    let mut tpl = vec![0u8; len];
    // SAFETY: `block` holds `len` bytes copied above.
    unsafe { std::ptr::copy_nonoverlapping(block, tpl.as_mut_ptr(), len) };
    if let Some(t) = TLS_TEMPLATES.get() {
        t.lock().unwrap_or_else(|e| e.into_inner()).push((tpl, index));
    }
    if index_addr != 0 {
        if let Some(idx) = offset_in(img, index_addr) {
            // SAFETY: AddressOfIndex points into the image's .data.
            unsafe { w32((img.base + idx) as *mut u8, 0, index as u32) };
        }
    }
    eprintln!(
        "vi-loader: TLS {} index {index}: {len} B at {:#x}",
        img.name,
        block as usize
    );
    Ok(())
}

#[allow(dead_code)]
fn _assert_c_void(_: *mut c_void) {}

/// Build a TEB for a newly created thread (fresh static-TLS copies) and point
/// GS at it. Call from inside the new OS thread.
pub fn new_thread_teb() -> Result<*mut u8> {
    let teb = anon(TEB_SIZE)?;
    let peb = anon(PEB_SIZE)?;
    let rsp: usize;
    // SAFETY: reads the stack pointer only.
    unsafe { core::arch::asm!("mov {}, rsp", out(reg) rsp) };
    let pid = std::process::id() as u64;
    // SAFETY: gettid has no preconditions.
    let tid = unsafe { libc::syscall(libc::SYS_gettid) as u64 };

    unsafe {
        w64(teb, TEB_STACK_BASE, (rsp + 0x10_0000) as u64);
        w64(teb, TEB_STACK_LIMIT, rsp.saturating_sub(0x70_0000) as u64);
        w64(teb, TEB_SELF, teb as u64);
        w64(teb, TEB_CLIENT_PROCESS, pid);
        w64(teb, TEB_CLIENT_THREAD, tid);
        w64(
            teb,
            TEB_TLS_POINTER,
            (teb as usize + TEB_TLS_SLOTS) as u64,
        );
        w64(teb, TEB_PEB, peb as u64);
        w32(teb, TEB_LAST_ERROR, 0);
        w64(
            peb,
            PEB_IMAGE_BASE,
            MAIN_BASE.get().copied().unwrap_or(0) as u64,
        );
        w64(peb, PEB_PROCESS_HEAP, (peb as u64) + 0x800);
        *peb.add(PEB_BEING_DEBUGGED) = 0;
    }

    if let Some(t) = TLS_TEMPLATES.get() {
        let list = t.lock().unwrap_or_else(|e| e.into_inner());
        for (bytes, index) in list.iter() {
            let block = anon(bytes.len().max(1))?;
            // SAFETY: fresh block; template bytes are valid.
            unsafe {
                std::ptr::copy_nonoverlapping(bytes.as_ptr(), block, bytes.len());
                w64(teb, TEB_TLS_SLOTS + index * 8, block as u64);
            }
        }
    }

    // SAFETY: ARCH_SET_GS with a process-lifetime TEB.
    let rc = unsafe { libc::syscall(libc::SYS_arch_prctl, ARCH_SET_GS, teb as usize) };
    if rc != 0 {
        bail!(
            "arch_prctl(ARCH_SET_GS) failed in new thread: {}",
            std::io::Error::last_os_error()
        );
    }
    Ok(teb)
}
