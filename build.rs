fn main() {
    // Build scripts run on the host, which can differ from the viewer target.
    #[cfg(windows)]
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        println!("cargo:rerun-if-changed=src/IVAView.ico");
        winresource::WindowsResource::new()
            .set_icon("src/IVAView.ico")
            .set("ProductName", "IVA View")
            .set("FileDescription", "IVA View")
            .compile()
            .expect("embed Windows icon");
    }
}
