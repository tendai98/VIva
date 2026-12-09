//! Mapping an image at its preferred base, or anywhere + relocations.

use std::ffi::c_void;
use std::path::Path;

use anyhow::{Context, Result, bail};
use larp_pe::ImageInfo;

use crate::LoadedImage;

const PAGE: usize = 0x1000;
const MAP_FIXED_NOREPLACE: i32 = 0x10_0000;
const MEM_EXECUTE: u32 = 0x2000_0000;
const MEM_WRITE: u32 = 0x8000_0000;

/// Map `bytes`, preferring the image's base and relocating if it is taken.
pub fn map_only(name: &str, path: &Path, bytes: &[u8]) -> Result<LoadedImage> {
    let info = ImageInfo::parse(bytes).context("parsing PE")?;
    if info.machine != 0x8664 {
        bail!("{name}: not x86-64 (machine {:#x})", info.machine);
    }
    let size = info.size_of_image as usize;
    if size == 0 {
        bail!("{name}: image size 0");
    }
    eprintln!(
        "{name}: mapping preferred {:#x} size {:#x}",
        info.image_base, size
    );

    let flags = libc::MAP_PRIVATE | libc::MAP_ANONYMOUS | libc::MAP_NORESERVE;
    // Try the preferred base first so no relocations are needed.
    // SAFETY: anonymous mapping; MAP_FIXED_NOREPLACE refuses to clobber.
    let mut p = unsafe {
        libc::mmap(
            info.image_base as *mut c_void,
            size,
            libc::PROT_READ | libc::PROT_WRITE,
            flags | MAP_FIXED_NOREPLACE,
            -1,
            0,
        )
    };
    let mut relocated = false;
    if p == libc::MAP_FAILED {
        // SAFETY: kernel chooses the address.
        p = unsafe {
            libc::mmap(
                std::ptr::null_mut(),
                size,
                libc::PROT_READ | libc::PROT_WRITE,
                flags,
                -1,
                0,
            )
        };
        relocated = true;
    }
    if p == libc::MAP_FAILED {
        bail!("{name}: mmap {size:#x} failed: {}", std::io::Error::last_os_error());
    }
    let base = p as usize;
    let dst = base as *mut u8;
    eprintln!("{name}: base {base:#x} (relocated={relocated})");

    let hdr = bytes.len().min(PAGE).min(size);
    // SAFETY: destination is inside the mapping.
    unsafe { std::ptr::copy_nonoverlapping(bytes.as_ptr(), dst, hdr) };

    for s in &info.sections {
        let rva = s.rva as usize;
        if rva >= size {
            continue;
        }
        let fsz = s.file_size as usize;
        let vsz = s.virtual_size as usize;
        let n = fsz.min(vsz).min(size - rva);
        if n == 0 {
            continue;
        }
        let off = s.file_offset as usize;
        if off.checked_add(n).is_none_or(|end| end > bytes.len()) {
            bail!("{name}: section {} extends past EOF", s.name);
        }
        // SAFETY: source range checked; destination inside the mapping.
        unsafe {
            std::ptr::copy_nonoverlapping(bytes.as_ptr().add(off), dst.add(rva), n);
        }
    }

    if relocated {
        let delta = base as i64 - info.image_base as i64;
        apply_relocations(name, &info, base, delta)?;
        eprintln!("{name}: relocated by {delta:+#x} to {base:#x}");
    }

    Ok(LoadedImage {
        name: name.to_owned(),
        path: path.to_owned(),
        base,
        info,
        size,
    })
}

fn apply_relocations(name: &str, info: &ImageInfo, base: usize, delta: i64) -> Result<()> {
    let Some(sec) = info.sections.iter().find(|s| s.name == ".reloc") else {
        bail!("{name}: relocated but has no .reloc section");
    };
    let img_size = info.size_of_image as usize;
    let max = img_size.saturating_sub(sec.rva as usize);
    let len = (sec.file_size.min(sec.virtual_size) as usize).min(max);
    let start = base + sec.rva as usize;
    eprintln!(
        "{name}: .reloc rva {:#x} len {:#x} at {start:#x}",
        sec.rva, len
    );
    let mut off = 0usize;
    let mut applied = 0usize;

    // SAFETY: the .reloc contents were copied into the mapping; every access
    // is bounded by `len`/`img_size`.
    unsafe {
        while off + 8 <= len {
            let page = read_u32(start + off);
            let block = read_u32(start + off + 4) as usize;
            if block < 8 || off + block > len {
                break;
            }
            let mut e = off + 8;
            while e + 2 <= off + block {
                let ent = read_u16(start + e);
                let ty = ent >> 12;
                let ofs = (ent & 0x0FFF) as usize;
                let rel = page as usize + ofs;
                let need = if ty == 10 { 8 } else { 4 };
                if rel + need > img_size {
                    eprintln!("{name}: skip out-of-image reloc type {ty} at {rel:#x}");
                    e += 2;
                    continue;
                }
                let at = base + rel;
                match ty {
                    0 => {}
                    3 => {
                        let v = read_u32(at);
                        write_u32(at, (v as i64 + delta) as u32);
                        applied += 1;
                    }
                    10 => {
                        let v = read_u64(at);
                        write_u64(at, (v as i64 + delta) as u64);
                        applied += 1;
                    }
                    _ => {}
                }
                e += 2;
            }
            off += block;
        }
    }
    eprintln!("{name}: applied {applied} relocations");
    Ok(())
}

unsafe fn read_u16(p: usize) -> u16 {
    // SAFETY: caller guarantees the address is readable.
    unsafe { std::ptr::read_unaligned(p as *const u16) }
}
unsafe fn read_u32(p: usize) -> u32 {
    // SAFETY: caller guarantees the address is readable.
    unsafe { std::ptr::read_unaligned(p as *const u32) }
}
unsafe fn read_u64(p: usize) -> u64 {
    // SAFETY: caller guarantees the address is readable.
    unsafe { std::ptr::read_unaligned(p as *const u64) }
}
unsafe fn write_u32(p: usize, v: u32) {
    // SAFETY: caller guarantees the address is writable.
    unsafe { std::ptr::write_unaligned(p as *mut u32, v) };
}
unsafe fn write_u64(p: usize, v: u64) {
    // SAFETY: caller guarantees the address is writable.
    unsafe { std::ptr::write_unaligned(p as *mut u64, v) };
}

/// Apply section protections after all imports are bound.
pub fn protect(img: &LoadedImage) -> Result<()> {
    for s in &img.info.sections {
        let len = s.virtual_size as usize;
        if len == 0 {
            continue;
        }
        let start = img.base + s.rva as usize;
        let a = start & !(PAGE - 1);
        let end = (start + len + PAGE - 1) & !(PAGE - 1);
        let prot = if s.characteristics & MEM_EXECUTE != 0 {
            libc::PROT_READ | libc::PROT_EXEC
        } else if s.characteristics & MEM_WRITE != 0 {
            libc::PROT_READ | libc::PROT_WRITE
        } else {
            libc::PROT_READ
        };
        // SAFETY: page-aligned range inside the mapping.
        let rc = unsafe { libc::mprotect(a as *mut c_void, end - a, prot) };
        if rc != 0 {
            bail!(
                "{}: mprotect {} at {a:#x} len {:#x} failed: {}",
                img.name,
                s.name,
                end - a,
                std::io::Error::last_os_error()
            );
        }
    }
    Ok(())
}
