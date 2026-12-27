//! Windows loads a camera by looking up four functions in the file, so they have to be exported.
//! Microsoft's linker would rather have them marked as private, which Rust can't do. That only
//! matters to programs that link against this file, and none do, so its note (LNK4104) is off.
fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    if std::env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc") {
        println!("cargo:rustc-cdylib-link-arg=/IGNORE:4104");
    }
}
