fn main() {
    cc::Build::new()
        .file("src/shim.c")
        .flag_if_supported("-Wno-unused-parameter")
        .compile("vi_shim");
    println!("cargo:rerun-if-changed=src/shim.c");
    println!("cargo:rustc-link-lib=z");
}
