//! Adds the icon and manifest to the Windows program.
fn main() {
    println!("cargo:rerun-if-changed=../ui");
    println!("cargo:rerun-if-env-changed=ORBYTE_UPDATE_URL");
    println!("cargo:rerun-if-env-changed=ORBYTE_UPDATE_KEY");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    let mut r = winresource::WindowsResource::new();
    r.set_icon("orbyte.ico").set_manifest_file("orbyte.manifest").set("ProductName", "Orbyte").set("FileDescription", "Orbyte");
    if let Err(e) = r.compile() {
        println!("cargo:warning=No icon or manifest: {e}");
    }
}
