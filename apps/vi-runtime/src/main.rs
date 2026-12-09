//! `vi-runtime`: map an Xbox Series PE (and its shipped DLLs) on Linux and
//! run it far enough to report the first missing import.

use std::path::Path;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let exe = match args.get(1) {
        Some(p) => p,
        None => {
            eprintln!("usage: vi-runtime <game_scarlett_master.exe>");
            std::process::exit(2);
        }
    };

    let path = Path::new(exe);
    eprintln!("vi-runtime: reading {}", path.display());
    let bytes = match std::fs::read(path) {
        Ok(b) => b,
        Err(e) => {
            eprintln!("vi-runtime: read failed: {e}");
            std::process::exit(10);
        }
    };

    let world = match vi_loader::load(&bytes, path) {
        Ok(w) => w,
        Err(e) => {
            eprintln!("vi-runtime: load failed: {e:#}");
            std::process::exit(13);
        }
    };
    eprintln!(
        "vi-runtime: exe at {:#x} (size {:#x}), entry {:#x}, {} shipped DLL(s)",
        world.exe.base,
        world.exe.size,
        world.exe.base + world.exe.info.entry_rva as usize,
        world.dlls.len()
    );

    let rc = vi_loader::run(&world);
    eprintln!("vi-runtime: entry returned {rc}");
    std::process::exit(rc);
}
