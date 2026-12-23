fn main() {
    println!("cargo::rerun-if-changed=assets/icon.ico");
    if std::env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc") {
        // Açılışta yüklenen DLL'ler yalnızca System32'den alınır (LOAD_LIBRARY_SEARCH_SYSTEM32).
        println!("cargo::rustc-link-arg-bins=/DEPENDENTLOADFLAG:0x800");
    }
    let mut resource = winresource::WindowsResource::new();
    resource
        .set_icon("assets/icon.ico")
        .set("ProductName", "Ses Değiştirici")
        .set("FileDescription", "Ses Değiştirici")
        .set("LegalCopyright", "MIT");
    if let Err(error) = resource.compile() {
        println!("cargo::error=simge ve sürüm bilgisi exe'ye eklenemedi: {error}");
    }
}
