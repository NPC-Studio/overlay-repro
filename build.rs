use std::{env, path::PathBuf};

fn main() {
    let vendor = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").unwrap()).join("vendor");

    println!("cargo::rustc-link-lib=dylib=SDL3");
    println!("cargo::rustc-link-search=native={}", vendor.display());

    // get dylib local or get dlyb executable path
    println!("cargo::rustc-link-arg=-Wl,-rpath,{}", vendor.display());
    println!("cargo::rustc-link-arg=-Wl,-rpath,@executable_path");
}
