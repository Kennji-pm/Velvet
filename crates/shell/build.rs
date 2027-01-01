//! Gives the program its icon, its manifest and what Explorer says about it.
fn main() {
    println!("cargo:rerun-if-changed=res");
    let mut r = winresource::WindowsResource::new();
    r.set_icon("res/velvet.ico")
        .set_manifest_file("res/velvet.manifest")
        .set("ProductName", "Velvet")
        .set("FileDescription", "Velvet")
        .set("CompanyName", "Vastellic Interactive Studios")
        .set("OriginalFilename", "velvet.exe")
        .set("InternalName", "velvet")
        .set("Comments", "Author: _kennji")
        .set("LegalCopyright", "Copyright (C) 2026 Vastellic Interactive Studios. Author: _kennji. GPL-3.0");
    if let Err(e) = r.compile() {
        // The program works without it, for those who build without the resource compiler.
        println!("cargo:warning=no icon: {e}");
    }
}
