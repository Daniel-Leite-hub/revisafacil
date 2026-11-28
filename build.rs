fn main() {
    println!("cargo:rerun-if-changed=assets/revisafacil.ico");
    println!("cargo:rerun-if-changed=assets/app.manifest");

    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let mut res = winresource::WindowsResource::new();
        res.set_icon_with_id("assets/revisafacil.ico", "1");
        res.set_manifest_file("assets/app.manifest");
        res.set("ProductName", "RevisaFácil");
        res.set(
            "FileDescription",
            "Revisor Gramatical e de Estilo Ultra-Leve para Windows",
        );
        res.set("LegalCopyright", "MIT License");
        res.compile()
            .expect("Falha ao compilar recursos Windows (.ico e app.manifest)");
    }
}
