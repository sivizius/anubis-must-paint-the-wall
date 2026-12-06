//! On Windows, builds the icon and the version information into the .exe, with
//! the resource compiler of the Windows SDK (`rc.exe`). Cross-compiled from
//! another system, the .exe has no icon, which is all it lacks.
//!
//! `icon.ico` is made from the web version's icon, in six sizes stored as PNG
//! (see `tools/windows-icon.py`).

fn main() {
    println!("cargo::rerun-if-changed=build.rs");
    println!("cargo::rerun-if-changed=icon.ico");
    #[cfg(windows)]
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let mut resource = winresource::WindowsResource::new();
        // Resource 1, which the window also shows (window.rs).
        resource
            .set_icon("icon.ico")
            .set("ProductName", "Anubis MUST Paint the Wall")
            .set("FileDescription", "Anubis MUST Paint the Wall")
            .set("LegalCopyright", "EUPL-1.2");
        if let Err(error) = resource.compile() {
            panic!("could not build the icon into the .exe: {error}");
        }
    }
}
