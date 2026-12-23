fn main() {
    println!("cargo::rerun-if-changed=assets/icon.ico");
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
