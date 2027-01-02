//! Gives the program its icons, its manifest and what Explorer says about it.
fn main() {
    println!("cargo:rerun-if-changed=res");
    let mut r = winresource::WindowsResource::new();
    r.set_icon("res/TaskFlex.ico")
        .set_manifest_file("res/TaskFlex.manifest")
        .set("ProductName", "TaskFlex")
        .set("FileDescription", "TaskFlex")
        .set("CompanyName", "TaskFlex")
        .set("OriginalFilename", "TaskFlex.exe")
        .set("InternalName", "TaskFlex")
        .set("LegalCopyright", "© 2026 TaskFlex contributors (modifications) · GPL-3.0-only · see NOTICE.txt");
    if let Err(e) = r.compile() {
        // The program works without it, for those who build without the resource compiler.
        println!("cargo:warning=no icon: {e}");
    }
}
