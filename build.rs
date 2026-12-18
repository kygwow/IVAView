fn main() {
    #[cfg(windows)]
    {
        println!("cargo:rerun-if-changed=src/IVAView.ico");
        winresource::WindowsResource::new()
            .set_icon("src/IVAView.ico")
            .set("ProductName", "IVA View")
            .set("FileDescription", "IVA View")
            .compile()
            .expect("embed Windows icon");
    }
}
