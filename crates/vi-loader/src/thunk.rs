//! Binding imports to title exports, the kernel HLE, or a reporting stub.

use std::sync::atomic::{AtomicU64, Ordering};

use anyhow::{Result, bail};
use larp_pe::ImportSymbol;

use crate::{LoadedImage, World, hle};

const STUB_SIZE: usize = 32;
const PAGE: usize = 0x1000;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Policy {
    #[default]
    Trap,
    ReturnZero,
}

#[derive(Debug)]
pub struct ImportSite {
    pub dll: String,
    pub symbol: String,
    pub policy: Policy,
    pub calls: AtomicU64,
}

extern "C" fn handler(site: &'static ImportSite) -> u64 {
    let previous = site.calls.fetch_add(1, Ordering::Relaxed);
    match site.policy {
        Policy::Trap => {
            eprintln!(
                "vi-loader: UNIMPLEMENTED {}!{} ({} calls) -> exit 12",
                site.dll,
                site.symbol,
                previous + 1
            );
            std::process::exit(12);
        }
        Policy::ReturnZero => {
            if previous == 0 {
                eprintln!(
                    "vi-loader: unimplemented {}!{} called, returning 0",
                    site.dll, site.symbol
                );
            }
            0
        }
    }
}

struct StubAlloc {
    cur: *mut u8,
    used: usize,
}

impl StubAlloc {
    fn new() -> Result<Self> {
        // SAFETY: fresh anonymous executable mapping.
        let p = unsafe {
            libc::mmap(
                std::ptr::null_mut(),
                PAGE,
                libc::PROT_READ | libc::PROT_WRITE | libc::PROT_EXEC,
                libc::MAP_PRIVATE | libc::MAP_ANONYMOUS,
                -1,
                0,
            )
        };
        if p == libc::MAP_FAILED {
            bail!("mmap stub page failed: {}", std::io::Error::last_os_error());
        }
        Ok(Self {
            cur: p as *mut u8,
            used: 0,
        })
    }

    fn stub(&mut self, site: u64) -> Result<u64> {
        if self.used + STUB_SIZE > PAGE {
            *self = Self::new()?;
        }
        let p = unsafe { self.cur.add(self.used) };
        self.used += STUB_SIZE;

        let mut code = Vec::with_capacity(22);
        code.extend_from_slice(&[0x48, 0xBF]); // mov rdi, imm64
        code.extend_from_slice(&site.to_le_bytes());
        code.extend_from_slice(&[0x48, 0xB8]); // mov rax, imm64
        code.extend_from_slice(&(handler as *const () as usize as u64).to_le_bytes());
        code.extend_from_slice(&[0xFF, 0xE0]); // jmp rax
        // SAFETY: `p` is STUB_SIZE unused bytes in an executable mapping.
        unsafe {
            std::ptr::copy_nonoverlapping(code.as_ptr(), p, code.len());
            std::sync::atomic::fence(Ordering::SeqCst);
        }
        Ok(p as u64)
    }
}

#[derive(Default, Debug)]
pub struct BindCounts {
    pub title: usize,
    pub hle: usize,
    pub stubs: usize,
}

/// Bind every import of every image.
pub fn bind(world: &World) -> Result<()> {
    let mut alloc = StubAlloc::new()?;
    let mut counts = BindCounts::default();

    for img in world.dlls.iter().chain(std::iter::once(&world.exe)) {
        bind_image(img, world, &mut alloc, &mut counts)?;
    }

    eprintln!(
        "vi-loader: bound {} imports (title {}, hle {}, stubs {})",
        counts.title + counts.hle + counts.stubs,
        counts.title,
        counts.hle,
        counts.stubs
    );
    Ok(())
}

/// Variadic formatting/scanning: return 0 rather than abort bring-up.
fn is_benign(s: &str) -> bool {
    const PREFIXES: [&str; 15] = [
        "printf",
        "fprintf",
        "sprintf",
        "snprintf",
        "vprintf",
        "vfprintf",
        "vsprintf",
        "vsnprintf",
        "swprintf",
        "fwprintf",
        "wprintf",
        "__stdio_common_v",
        "scanf",
        "fscanf",
        "sscanf",
    ];
    PREFIXES.iter().any(|p| s.starts_with(p))
}

fn bind_image(
    img: &LoadedImage,
    world: &World,
    alloc: &mut StubAlloc,
    counts: &mut BindCounts,
) -> Result<()> {
    let size = img.info.size_of_image as usize;
    for module in &img.info.imports {
        let dll = module.dll.to_ascii_lowercase();
        let title = world.dlls.iter().find(|d| d.name == dll);
        for entry in &module.entries {
            let value = if let Some(addr) = title.and_then(|t| t.export(&entry.symbol)) {
                counts.title += 1;
                addr as u64
            } else if let Some(addr) = hle::symbol(&module.dll, &entry.symbol) {
                counts.hle += 1;
                addr as u64
            } else {
                counts.stubs += 1;
                let name = entry.symbol.to_string();
                let policy = if is_benign(&name) {
                    Policy::ReturnZero
                } else {
                    Policy::Trap
                };
                let site = Box::leak(Box::new(ImportSite {
                    dll: module.dll.clone(),
                    symbol: name,
                    policy,
                    calls: AtomicU64::new(0),
                }));
                alloc.stub(site as *const ImportSite as u64)?
            };
            let slot = entry.iat_slot_rva as usize;
            if slot + 8 > size {
                bail!(
                    "{}: IAT slot for {}!{} outside image",
                    img.name,
                    module.dll,
                    entry.symbol
                );
            }
            // SAFETY: 8-byte IAT slot inside the writable mapping.
            unsafe { std::ptr::write_unaligned((img.base + slot) as *mut u64, value) };
        }
    }
    let _ = ImportSymbol::Ordinal(0);
    Ok(())
}
