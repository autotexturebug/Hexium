fn main() {
    println!("cargo:rerun-if-changed=assets/hexium.ico");
    println!("cargo:rerun-if-changed=assets/app.manifest");
    if std::env::var("CARGO_CFG_TARGET_OS").map(|value| value == "windows").unwrap_or(false) {
        let mut resource = winres::WindowsResource::new();
        resource.set_icon("assets/hexium.ico");
        resource.set_manifest_file("assets/app.manifest");
        resource.set("FileDescription", "Hexium Launcher");
        resource.set("ProductName", "Hexium");
        resource.set("ProductVersion", "2.1.70");
        resource.set("FileVersion", "2.1.70.0");
        resource.set("OriginalFilename", "HexiumLauncher.exe");
        resource.compile().expect("failed to embed Hexium icon");
    }
}
