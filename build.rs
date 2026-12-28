//! Exe simgesi ve sürüm bilgisi.
fn main() {
    println!("cargo:rerun-if-changed=assets/rablet.ico");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") && std::path::Path::new("assets/rablet.ico").exists() {
        let mut r = winresource::WindowsResource::new();
        r.set_icon("assets/rablet.ico");
        r.set("ProductName", "Rablet");
        r.set("FileDescription", "Rablet");
        if let Err(e) = r.compile() {
            println!("cargo:warning=simge eklenemedi: {e}");
        }
    }
}
