use std::{env, path::PathBuf};
fn main() {
    #[rustfmt::skip]
    let args = vec![
        "-x",
        "c", // Tell clang to only compile for C
        "-Wall","-Wextra",         // Enable all warnings, we will cherry pick disabling them
        "-nostdlibinc",    // Skip standard system files, but keep compiler builtins
        "-D__KERNEL__=1", // Set a constant to know if we all compiling for the kernel and not userland process. This ain't perfect, but prevents shooting ourselves in the foot
        "-D__BINDGEN__=1", // Simply know when we are binding to Rust
    ];
    let include_paths =
        get_include_path().iter().map(|i| format!("-I{}", i)).collect::<Vec<String>>();
    let bindings = bindgen::Builder::default()
        .header("wrapper.h")
        .parse_callbacks(Box::new(bindgen::CargoCallbacks::new()))
        .use_core()
        .rust_edition(bindgen::RustEdition::Edition2024)
        .rust_target(bindgen::RustTarget::nightly())
        .clang_args(args)
        .clang_args(include_paths)
        .derive_debug(true)
        .derive_hash(true)
        .generate()
        .expect("Unable to generate bindings");

    let out_path = PathBuf::from(
        env::var_os("OUT_DIR")
            .expect("OUT_DIR not set, are you running this outside of a build script?"),
    );
    bindings.write_to_file(out_path.join("bindings.rs")).expect("Couldn't write bindings!");
}

fn get_include_path() -> [String; 2] {
    let i = env::var_os("CARGO_MANIFEST_DIR")
        .map(PathBuf::from)
        .expect("Failed to retrieve `CARGO_MANIFEST_DIR`. Are you in a build script") // unlikely
        .join("../../include");
    assert!(i.is_dir(), "{i:?} either doesn't exist or is not a directory");
    let base = match i.to_str() {
        Some(x) => x.to_owned(),
        None => panic!(
            "Could not resolve Manifest Directory into UTF-8, which is required for bindgen. CARGO_MANIFEST_DIR={i:?}"
        ),
    };
    // We just unwrap here as the beginning part is the part we are worried about being
    // non-UTF8
    let uapi = i.join("uapi").to_str().unwrap().to_owned();
    [base, uapi]
}
