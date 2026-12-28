fn main() {
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let mut r = winresource::WindowsResource::new();
        r.set_icon("assets/icon.ico").set("ProductName", "Supernova Synths").set("FileDescription", "Supernova Synths");
        r.compile().expect("windows resources");
    }
    println!("cargo:rerun-if-changed=assets/icon.ico");
}
