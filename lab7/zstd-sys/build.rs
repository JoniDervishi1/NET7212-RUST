use std::{env, path::PathBuf};

fn main() {
    println!("cargo:rustc-link-lib=zstd");
    println!("cargo:rerun-if-changed=src/header.h");

    let bindings = bindgen::Builder::default()
        .header("src/header.h") // Includes <ilda-decoder.h>
        .parse_callbacks(Box::new(bindgen::CargoCallbacks::new()))
        .allowlist_type("ZSTD_.*") // Do not generate non-necessary types
        .allowlist_function("ZSTD_.*") // Same for non-necessary functions
        .generate_comments(false)
        .generate()
        .expect("Unable to generate bindings");

    let out_path = PathBuf::from(env::var("OUT_DIR").unwrap());
    bindings.write_to_file(out_path.join("bindings.rs"))
        .expect("Couldn't write bindings!");
}