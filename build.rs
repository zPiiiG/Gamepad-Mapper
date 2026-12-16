// Incorpora l'icona nell'eseguibile Windows (quella che vedi in Esplora file).
fn main() {
    println!("cargo:rerun-if-changed=assets/icon.ico");
    #[cfg(windows)]
    {
        if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
            let mut res = winresource::WindowsResource::new();
            res.set_icon("assets/icon.ico");
            res.set("ProductName", "Gamepad Mapper");
            res.set("FileDescription", "Gamepad Mapper");
            if let Err(e) = res.compile() {
                println!("cargo:warning=Icona dell'exe non incorporata: {e}");
            }
        }
    }
}
