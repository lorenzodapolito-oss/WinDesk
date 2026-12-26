// O manifesto libera janelas filhas transparentes (o mouse do fundo 3D) e a escala certa em cada monitor.
fn main() {
    let dir = std::env::var("CARGO_MANIFEST_DIR").unwrap();
    println!("cargo:rerun-if-changed=app.manifest");
    // /MANIFEST is an MSVC linker flag: the GNU linker (mingw) does not know it, so there the exe has no embedded manifest.
    if std::env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc") {
        println!("cargo:rustc-link-arg-bins=/MANIFEST:EMBED");
        println!("cargo:rustc-link-arg-bins=/MANIFESTINPUT:{dir}\\app.manifest");
    }
}
