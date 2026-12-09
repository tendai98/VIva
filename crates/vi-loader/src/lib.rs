//! `vi-loader`: map an Xbox Series PE (and the DLLs it ships) on Linux, bind
//! imports to title exports or a small kernel HLE, and run the entry point.
//!
//! B1 scope: preferred-base mapping, no relocations, no threads yet.

mod dstorage;
mod files;
mod gdk;
mod hle;
mod map;
mod teb;
mod thunk;

use std::collections::HashSet;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use larp_pe::{ImageInfo, ImportSymbol};

pub use map::map_only;

/// One mapped image: the exe or a DLL it ships.
pub struct LoadedImage {
    /// Lower-case file name; empty for the exe.
    pub name: String,
    pub path: PathBuf,
    pub base: usize,
    pub info: ImageInfo,
    pub size: usize,
}

impl LoadedImage {
    /// Address of an export, if it has a non-forwarded one.
    pub fn export(&self, symbol: &ImportSymbol) -> Option<usize> {
        let e = match symbol {
            ImportSymbol::Name { name, .. } => self
                .info
                .exports
                .iter()
                .find(|e| e.name.as_deref() == Some(name.as_str())),
            ImportSymbol::Ordinal(o) => self.info.exports.iter().find(|e| e.ordinal == *o),
        }?;
        if e.forward.is_some() {
            return None;
        }
        e.rva.map(|rva| self.base + rva as usize)
    }
}

pub struct World {
    pub exe: LoadedImage,
    /// Dependencies-first order (a DLL after the DLLs it imports).
    pub dlls: Vec<LoadedImage>,
}

/// Map the exe, map the DLLs it ships (transitively), bind every import.
pub fn load(bytes: &[u8], exe_path: &Path) -> Result<World> {
    hle::set_exe_path(exe_path);
    let exe = map::map_only("", exe_path, bytes)?;
    hle::set_image_base(exe.base);

    let dir = exe_path.parent().unwrap_or_else(|| Path::new("."));
    let mut dlls = Vec::new();
    let mut seen = HashSet::new();
    load_deps(&exe.info, dir, &mut dlls, &mut seen)?;

    let world = World { exe, dlls };
    thunk::bind(&world)?;

    hle::register_image(world.exe.base, world.exe.size);
    for img in &world.dlls {
        hle::register_image(img.base, img.size);
    }

    for img in world.dlls.iter().chain(std::iter::once(&world.exe)) {
        map::protect(img)?;
    }
    Ok(world)
}

fn load_deps(
    info: &ImageInfo,
    dir: &Path,
    dlls: &mut Vec<LoadedImage>,
    seen: &mut HashSet<String>,
) -> Result<()> {
    for module in info.imports.iter().chain(&info.delay_imports) {
        let name = module.dll.to_ascii_lowercase();
        if seen.contains(&name) || dlls.iter().any(|d| d.name == name) {
            continue;
        }
        let Some(path) = find_file(dir, &name) else {
            continue; // HLE or stub handles it
        };
        let bytes = std::fs::read(&path).with_context(|| format!("reading {}", path.display()))?;
        let img = map::map_only(&name, &path, &bytes)
            .with_context(|| format!("mapping {}", path.display()))?;
        seen.insert(name.clone());
        load_deps(&img.info, dir, dlls, seen)?;
        seen.remove(&name);
        dlls.push(img);
    }
    Ok(())
}

fn find_file(dir: &Path, name: &str) -> Option<PathBuf> {
    let exact = dir.join(name);
    if exact.is_file() {
        return Some(exact);
    }
    std::fs::read_dir(dir).ok()?.flatten().find_map(|e| {
        let file = e.file_name();
        if file.to_string_lossy().eq_ignore_ascii_case(name) && e.path().is_file() {
            Some(e.path())
        } else {
            None
        }
    })
}

/// Install the TEB, run DLL and TLS initialisers, then the exe entry point.
pub fn run(world: &World) -> i32 {
    if let Err(e) = teb::install(world) {
        eprintln!("vi-loader: TEB setup failed: {e:#}");
        std::process::exit(13);
    }

    for img in &world.dlls {
        run_tls_callbacks(img);
        if img.info.entry_rva != 0 {
            let entry = img.base + img.info.entry_rva as usize;
            // SAFETY: DllMain is (HINSTANCE, DWORD, LPVOID) per the Windows ABI.
            let f: unsafe extern "win64" fn(usize, u32, usize) -> i32 =
                unsafe { std::mem::transmute(entry) };
            let rc = unsafe { f(img.base, 1, 0) };
            if rc == 0 {
                eprintln!("vi-loader: DllMain of {} returned FALSE", img.name);
            }
        }
    }

    run_tls_callbacks(&world.exe);

    let entry = world.exe.base + world.exe.info.entry_rva as usize;
    eprintln!(
        "vi-loader: entry {entry:#x} (rva {:#x})",
        world.exe.info.entry_rva
    );
    // SAFETY: mapped and bound; Windows x64 entry takes no arguments.
    let f: unsafe extern "win64" fn() -> i32 = unsafe { std::mem::transmute(entry) };
    unsafe { f() }
}

fn run_tls_callbacks(img: &LoadedImage) {
    if let Some(tls) = &img.info.tls {
        for &rva in &tls.callback_rvas {
            let addr = img.base + rva as usize;
            // SAFETY: callback RVAs come from the image's TLS directory.
            let cb: unsafe extern "win64" fn(usize, u32, usize) -> i32 =
                unsafe { std::mem::transmute(addr) };
            let rc = unsafe { cb(img.base, 1, 0) };
            eprintln!("vi-loader: tls {} {addr:#x} -> {rc}", img.name);
        }
    }
}
